//! A pseudo-terminal for `pi auth login`, which needs a terminal to ask its
//! questions: a Unix pty here, a Windows ConPTY there. The app shows what the
//! child prints and writes the answers back.
//!
//! The terminal is 40 rows by 200 columns, wide enough that pi's lines do not
//! wrap.

use std::ffi::OsString;
use std::fs::File;
use std::path::Path;

const ROWS: u16 = 40;
const COLUMNS: u16 = 200;

/// What the child has done since the last look.
pub enum Status {
    Running,
    Exited(Option<i32>),
}

pub struct Pty {
    /// What the user types, written to the child.
    pub input: File,
    /// What the child prints (a second handle to the same terminal).
    pub reader: File,
    pub child: Child,
    /// The ConPTY console on Windows; it must outlive the child. Unit elsewhere.
    pub keep_alive: KeepAlive,
}

#[cfg(unix)]
pub type KeepAlive = ();
#[cfg(target_os = "windows")]
pub type KeepAlive = windows_impl::Console;

pub fn spawn(program: &Path, args: &[OsString], env: &[(&str, OsString)]) -> std::io::Result<Pty> {
    #[cfg(unix)]
    {
        unix::spawn(program, args, env)
    }
    #[cfg(target_os = "windows")]
    {
        windows_impl::spawn(program, args, env)
    }
}

/// The child process of a pty, on either platform.
pub enum Child {
    #[cfg(unix)]
    Unix(std::process::Child),
    #[cfg(target_os = "windows")]
    Windows(windows_impl::Child),
}

impl Child {
    pub fn try_wait(&mut self) -> Status {
        match self {
            #[cfg(unix)]
            Child::Unix(child) => match child.try_wait() {
                Ok(Some(status)) => Status::Exited(status.code()),
                Ok(None) => Status::Running,
                Err(_) => Status::Exited(None),
            },
            #[cfg(target_os = "windows")]
            Child::Windows(child) => child.try_wait(),
        }
    }

    pub fn kill(&mut self) {
        match self {
            #[cfg(unix)]
            Child::Unix(child) => {
                child.kill().ok();
            }
            #[cfg(target_os = "windows")]
            Child::Windows(child) => child.kill(),
        }
    }
}

#[cfg(unix)]
mod unix {
    use std::ffi::OsString;
    use std::fs::File;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::process::CommandExt as _;
    use std::path::Path;
    use std::process::{Command, Stdio};

    use super::{COLUMNS, Child, Pty, ROWS};

    pub fn spawn(
        program: &Path,
        args: &[OsString],
        env: &[(&str, OsString)],
    ) -> std::io::Result<Pty> {
        let (master, slave) = open_pty()?;
        let mut command = Command::new(program);
        command.args(args);
        for (key, value) in env {
            command.env(*key, value);
        }
        command
            .stdin(Stdio::from(slave.try_clone()?))
            .stdout(Stdio::from(slave.try_clone()?))
            .stderr(Stdio::from(slave));
        // SAFETY: only async-signal-safe calls between fork and exec.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = command.spawn()?;
        // The parent's copies of the slave are closed now (dropped with
        // `command`), so reading the master ends when the child exits.
        drop(command);
        let reader = File::from(master);
        let input = reader.try_clone()?;
        Ok(Pty {
            input,
            reader,
            child: Child::Unix(child),
            keep_alive: (),
        })
    }

    /// A pseudo-terminal of `COLUMNS` by `ROWS`.
    fn open_pty() -> std::io::Result<(OwnedFd, OwnedFd)> {
        let mut master = -1;
        let mut slave = -1;
        let size = libc::winsize {
            ws_row: ROWS,
            ws_col: COLUMNS,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        // SAFETY: openpty writes two descriptors we then own.
        let result = unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &size as *const libc::winsize as *mut libc::winsize,
            )
        };
        if result != 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: both descriptors are open and owned by nobody else.
        let (master, slave) =
            unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) };
        // The master must not leak into the child.
        // SAFETY: setting FD_CLOEXEC on a descriptor we own.
        unsafe { libc::fcntl(master.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) };
        Ok((master, slave))
    }
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use std::ffi::{OsStr, OsString};
    use std::fs::File;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt as _;
    use std::os::windows::io::{FromRawHandle, RawHandle};
    use std::path::Path;

    use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows::Win32::System::Console::{COORD, ClosePseudoConsole, CreatePseudoConsole, HPCON};
    use windows::Win32::System::Pipes::CreatePipe;
    use windows::Win32::System::Threading::{
        CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DeleteProcThreadAttributeList,
        EXTENDED_STARTUPINFO_PRESENT, GetProcessId, InitializeProcThreadAttributeList,
        LPPROC_THREAD_ATTRIBUTE_LIST, PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, PROCESS_INFORMATION,
        STARTF_USESTDHANDLES, STARTUPINFOEXW, UpdateProcThreadAttribute,
    };
    use windows::core::{PCWSTR, PWSTR};

    use super::{COLUMNS, Pty, ROWS, Status};

    struct OwnedHandle(HANDLE);

    impl OwnedHandle {
        fn raw(&self) -> HANDLE {
            self.0
        }

        fn into_raw(mut self) -> HANDLE {
            let raw = self.0;
            self.0 = INVALID_HANDLE_VALUE;
            raw
        }
    }

    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            if !self.0.is_invalid() && !self.0.0.is_null() {
                unsafe {
                    let _ = CloseHandle(self.0);
                }
            }
        }
    }

    /// The ConPTY side of the terminal. It must stay open while the child runs.
    pub struct Console(HPCON);

    // The handle is process-local and only used from the thread that owns it.
    unsafe impl Send for Console {}

    impl Drop for Console {
        fn drop(&mut self) {
            // SAFETY: we own the console and close it once.
            unsafe { ClosePseudoConsole(self.0) };
        }
    }

    /// The child process, as a Win32 handle instead of a `std::process::Child`
    /// (ConPTY needs `CreateProcessW` directly).
    pub struct Child {
        process: HANDLE,
        exited: Option<Option<i32>>,
    }

    // HANDLE is process-local and this one is only used from one thread at a
    // time (behind the mutex in pi_auth).
    unsafe impl Send for Child {}

    impl Drop for Child {
        fn drop(&mut self) {
            // SAFETY: we own the handle and close it once.
            unsafe {
                let _ = CloseHandle(self.process);
            }
        }
    }

    impl Child {
        pub fn try_wait(&mut self) -> Status {
            if let Some(code) = self.exited {
                return match code {
                    Some(code) => Status::Exited(Some(code)),
                    None => Status::Exited(None),
                };
            }
            const STILL_ACTIVE: u32 = 259;
            let mut code = 0u32;
            // SAFETY: the handle is valid for the life of this value.
            let read = unsafe {
                windows::Win32::System::Threading::GetExitCodeProcess(self.process, &mut code)
            };
            if read.is_err() || code == STILL_ACTIVE {
                return Status::Running;
            }
            self.exited = Some(Some(code as i32));
            Status::Exited(Some(code as i32))
        }

        pub fn kill(&mut self) {
            if matches!(self.try_wait(), Status::Exited(_)) {
                return;
            }
            // 先按进程树终止（cmd.exe 启动的 node.exe 孙进程会挂在 ConPTY 上），再用 TerminateProcess 兜底。
            let pid = unsafe { GetProcessId(self.process) };
            if pid != 0 {
                use std::os::windows::process::CommandExt as _;
                let mut cmd = std::process::Command::new("taskkill");
                cmd.args(["/T", "/F", "/PID", &pid.to_string()]);
                cmd.creation_flags(0x0800_0000);
                let _ = cmd.output();
            }
            // SAFETY: the handle is valid; a process that already exited makes
            // TerminateProcess fail, which is fine.
            unsafe {
                let _ = windows::Win32::System::Threading::TerminateProcess(self.process, 1);
            }
        }
    }

    pub fn spawn(
        program: &Path,
        args: &[OsString],
        env: &[(&str, OsString)],
    ) -> std::io::Result<Pty> {
        let (input_read, input_write) = pipe()?;
        let (output_read, output_write) = pipe()?;

        // SAFETY: the two pipe ends are open; on success the console owns them
        // and we drop our copies right after.
        let console = unsafe {
            CreatePseudoConsole(
                COORD {
                    X: COLUMNS as i16,
                    Y: ROWS as i16,
                },
                input_read.raw(),
                output_write.raw(),
                0,
            )
        }
        .map_err(|error| std::io::Error::other(error.to_string()))?;
        drop(input_read);
        drop(output_write);
        let console = Console(console);

        let mut command_line = command_line(program, args)?;
        let environment = environment_block(env);
        let attributes = AttributeList::new(console.0)?;
        let mut process = PROCESS_INFORMATION::default();
        let mut startup: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
        startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        // 父进程标准句柄被管道重定向时，阻止子进程跳过 ConPTY 继承管道。
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.lpAttributeList = attributes.list;

        // SAFETY: the command line is null-terminated and mutable, the
        // environment block is null-terminated, and every out-pointer is valid
        // for the duration of the call.
        let created = unsafe {
            CreateProcessW(
                PCWSTR::null(),
                Some(PWSTR(command_line.as_mut_ptr())),
                None,
                None,
                false,
                EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT,
                Some(environment.as_ptr() as *const std::ffi::c_void),
                PCWSTR::null(),
                &startup.StartupInfo,
                &mut process,
            )
        };
        if let Err(error) = created {
            return Err(std::io::Error::other(error.to_string()));
        }
        // The thread handle is not needed; the process handle is.
        // SAFETY: both handles were returned by CreateProcessW and are ours.
        unsafe {
            let _ = CloseHandle(process.hThread);
        }

        // SAFETY: the pipes are open and nobody else owns these ends.
        let input = unsafe { File::from_raw_handle(input_write.into_raw().0 as RawHandle) };
        let reader = unsafe { File::from_raw_handle(output_read.into_raw().0 as RawHandle) };
        Ok(Pty {
            input,
            reader,
            child: super::Child::Windows(Child {
                process: process.hProcess,
                exited: None,
            }),
            keep_alive: console,
        })
    }

    fn pipe() -> std::io::Result<(OwnedHandle, OwnedHandle)> {
        let mut read = HANDLE(std::ptr::null_mut());
        let mut write = HANDLE(std::ptr::null_mut());
        // SAFETY: CreatePipe writes the two handles into our variables.
        unsafe { CreatePipe(&mut read, &mut write, None, 0) }
            .map_err(|error| std::io::Error::other(error.to_string()))?;
        Ok((OwnedHandle(read), OwnedHandle(write)))
    }

    /// The process-wide attribute list that carries the HPCON to the child.
    struct AttributeList {
        list: LPPROC_THREAD_ATTRIBUTE_LIST,
        _buffer: Vec<usize>,
    }

    impl AttributeList {
        fn new(console: HPCON) -> std::io::Result<Self> {
            let mut size = 0usize;
            // SAFETY: a null list with a size out-pointer asks for the size;
            // the call is expected to fail with ERROR_INSUFFICIENT_BUFFER.
            let _ = unsafe { InitializeProcThreadAttributeList(None, 1, None, &mut size) }.ok();
            if size == 0 {
                return Err(std::io::Error::other(
                    "could not size the process attribute list",
                ));
            }
            let words = size.div_ceil(size_of::<usize>());
            let mut buffer = vec![0usize; words];
            let list = LPPROC_THREAD_ATTRIBUTE_LIST(buffer.as_mut_ptr().cast());
            // SAFETY: the buffer is large enough (the API said so) and lives
            // until the attribute list is deleted in Drop.
            unsafe {
                InitializeProcThreadAttributeList(Some(list), 1, None, &mut size)
                    .and_then(|()| {
                        UpdateProcThreadAttribute(
                            list,
                            0,
                            PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                            Some(console.0 as *const std::ffi::c_void),
                            size_of::<HPCON>(),
                            None,
                            None,
                        )
                    })
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
            }
            // The buffer must stay alive as long as the list points into it.
            Ok(Self {
                list,
                _buffer: buffer,
            })
        }
    }

    impl Drop for AttributeList {
        fn drop(&mut self) {
            // SAFETY: the list was initialized once and is deleted once; its
            // buffer is still owned by this struct.
            unsafe { DeleteProcThreadAttributeList(self.list) };
        }
    }

    /// `cmd.exe` expands `%NAME%` and can split at `&` whatever the quoting,
    /// so a batch file is started only with a path and arguments that have
    /// none of its special characters. pi's arguments here are fixed words
    /// and a provider name.
    fn safe_for_cmd(text: &OsStr) -> bool {
        !text
            .to_string_lossy()
            .chars()
            .any(|character| "%\"&|<>^!\r\n".contains(character))
    }

    /// `program args…`, quoted the way `CreateProcessW` parses it and null
    /// terminated.
    fn command_line(program: &Path, args: &[OsString]) -> std::io::Result<Vec<u16>> {
        let mut line = Vec::new();
        let batch = program
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("cmd") || extension.eq_ignore_ascii_case("bat")
            });
        if batch {
            if !safe_for_cmd(program.as_os_str()) || !args.iter().all(|arg| safe_for_cmd(arg)) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "cmd.exe cannot be given this path or argument safely",
                ));
            }
            // npm installs pi as `pi.cmd`; CreateProcess cannot start that
            // directly, so run it through the command interpreter.
            let interpreter =
                std::env::var_os("ComSpec").unwrap_or_else(|| OsString::from("cmd.exe"));
            push_quoted(&mut line, &interpreter);
            line.extend(" /d /s /c ".encode_utf16());
            // `/s` means "strip exactly the outer quotes and use the rest".
            // Every part inside is quoted, so spaces and brackets are text.
            line.push(b'"' as u16);
            let parts =
                std::iter::once(program.as_os_str()).chain(args.iter().map(OsString::as_os_str));
            for (index, part) in parts.enumerate() {
                if index > 0 {
                    line.push(b' ' as u16);
                }
                line.push(b'"' as u16);
                line.extend(part.encode_wide());
                line.push(b'"' as u16);
            }
            line.push(b'"' as u16);
        } else {
            push_quoted(&mut line, program.as_os_str());
            for arg in args {
                line.push(b' ' as u16);
                push_quoted(&mut line, arg);
            }
        }
        line.push(0);
        Ok(line)
    }

    /// One argument, quoted as `CommandLineToArgvW` and `cmd` expect it.
    fn push_quoted(line: &mut Vec<u16>, argument: &OsStr) {
        let wide: Vec<u16> = argument.encode_wide().collect();
        let plain = !wide.is_empty()
            && !wide
                .iter()
                .any(|character| [b' ', b'\t', b'"'].contains(&(*character as u8)));
        if plain {
            line.extend(wide);
            return;
        }
        line.push(b'"' as u16);
        let mut backslashes = 0;
        for character in wide {
            match character {
                character if character == b'\\' as u16 => backslashes += 1,
                character if character == b'"' as u16 => {
                    line.extend(std::iter::repeat_n(b'\\' as u16, backslashes * 2 + 1));
                    line.push(b'"' as u16);
                    backslashes = 0;
                }
                character => {
                    line.extend(std::iter::repeat_n(b'\\' as u16, backslashes));
                    backslashes = 0;
                    line.push(character);
                }
            }
        }
        line.extend(std::iter::repeat_n(b'\\' as u16, backslashes * 2));
        line.push(b'"' as u16);
    }

    /// The parent's environment with `env` applied, as `CreateProcessW` wants
    /// it: sorted, `KEY=VALUE` entries, double null terminated.
    fn environment_block(env: &[(&str, OsString)]) -> Vec<u16> {
        let mut variables: Vec<(OsString, OsString)> = std::env::vars_os()
            .filter(|(key, _)| {
                !env.iter()
                    .any(|(name, _)| key.to_string_lossy().eq_ignore_ascii_case(name))
            })
            .collect();
        for (key, value) in env {
            variables.push((OsString::from(*key), value.clone()));
        }
        variables.sort_by(|left, right| {
            left.0
                .to_string_lossy()
                .to_uppercase()
                .cmp(&right.0.to_string_lossy().to_uppercase())
        });
        let mut block = Vec::new();
        for (key, value) in variables {
            block.extend(key.encode_wide());
            block.push(b'=' as u16);
            block.extend(value.encode_wide());
            block.push(0);
        }
        block.push(0);
        block
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn line(program: &str, args: &[&str]) -> std::io::Result<String> {
            let args: Vec<OsString> = args.iter().map(OsString::from).collect();
            let mut line = command_line(Path::new(program), &args)?;
            line.pop();
            Ok(String::from_utf16_lossy(&line))
        }

        #[test]
        fn a_batch_file_runs_through_cmd_with_every_part_quoted() {
            let line = line(
                r"C:\Program Files (x86)\nodejs\pi.cmd",
                &["auth", "login", "github-copilot"],
            )
            .unwrap();
            assert!(line.ends_with(
                r#" /d /s /c ""C:\Program Files (x86)\nodejs\pi.cmd" "auth" "login" "github-copilot"""#
            ));
        }

        #[test]
        fn cmd_special_characters_are_refused_for_a_batch_file() {
            assert!(line(r"C:\pi.cmd", &["auth", "login", "a&calc"]).is_err());
            assert!(line(r"C:\pi.cmd", &["%PATH%"]).is_err());
            assert!(line(r"C:\R&D\pi.cmd", &["auth"]).is_err());
            // A real program gets the plain quoting and takes anything.
            assert!(line(r"C:\pi.exe", &["a&b", "two words"]).is_ok());
        }

        #[test]
        fn conpty_spawns_and_reads_child_output() {
            let shell = std::env::var_os("ComSpec").unwrap_or_else(|| OsString::from("cmd.exe"));
            let args = [OsString::from("/c"), OsString::from("echo conpty-ok")];
            let pty = spawn(Path::new(&shell), &args, &[]).expect("spawn conpty");
            let mut reader = pty.reader;
            let mut child = pty.child;
            let keep_alive = pty.keep_alive;
            let (tx, rx) = std::sync::mpsc::channel();
            let reader_thread = std::thread::spawn(move || {
                let mut buf = [0u8; 256];
                let mut total = Vec::new();
                while total.len() < 4096 {
                    match std::io::Read::read(&mut reader, &mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            total.extend_from_slice(&buf[..n]);
                            if String::from_utf8_lossy(&total).contains("conpty-ok") {
                                break;
                            }
                        }
                    }
                }
                let _ = tx.send(total);
            });
            let total = rx
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap_or_default();
            child.kill();
            drop(keep_alive);
            let _ = reader_thread.join();
            assert!(
                String::from_utf8_lossy(&total).contains("conpty-ok"),
                "ConPTY output missing marker: {:?}",
                String::from_utf8_lossy(&total)
            );
        }
    }
}
