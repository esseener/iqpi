/**
 * [INPUT]: Rust 通过标准输入发送单次请求。工作目录是已核对版本的 Pi 安装包。
 * [OUTPUT]: 调用 Pi 自带的快捷键、分享和反馈实现。只返回结构化结果。
 * [POS]: Pi 侧只读适配器。按 RPC 的活动分支构建内存会话。未注册插件或聊天命令。
 * [PROTOCOL]: Update this header on change, then check AGENTS.md
 */
import { readFileSync, statSync, mkdtempSync, unlinkSync, rmdirSync, writeFileSync } from "node:fs";
import { basename, dirname, join, relative } from "node:path";
import { pathToFileURL } from "node:url";
import { stripVTControlCharacters } from "node:util";

const load = name => import(pathToFileURL(join(process.cwd(), "dist", name + ".js")));
const fail = code => ({ error: code });

async function handleResources(input, agent, workspace) {
    const { SettingsManager } = await load("core/settings-manager");
    const { DefaultPackageManager } = await load("core/package-manager");
    let builtinExtensions = ["mcp", "codemode", "tool-search", "llama.cpp"];
    try {
        const extMod = await load("extensions/index");
        if (Array.isArray(extMod?.builtInExtensions)) {
            const names = extMod.builtInExtensions.map(e => e?.name).filter(Boolean);
            if (names.length) builtinExtensions = names;
        }
    } catch {}
    const hasProject = Boolean(input.hasProject);
    const projectTrusted = hasProject && Boolean(input.projectTrusted);
    const cwd = hasProject ? workspace : agent;
    const settingsManager = SettingsManager.create(cwd, agent, { projectTrusted });

    const resolveCatalog = async () => {
        const pm = new DefaultPackageManager({
            cwd,
            agentDir: agent,
            settingsManager,
            builtinExtensions,
            commandOutput: "capture",
        });
        const resolved = await pm.resolve(async () => "skip");
        const groupMap = new Map();
        const add = (list, resourceType) => {
            for (const res of list ?? []) {
                const { path, enabled, metadata } = res;
                const origin = metadata?.origin ?? "top-level";
                const scope = metadata?.scope ?? "user";
                const source = metadata?.source ?? "auto";
                const baseDir = metadata?.baseDir ?? null;
                const key = `${origin}:${scope}:${source}:${baseDir ?? ""}`;
                if (!groupMap.has(key)) {
                    const label = origin === "package"
                        ? `${source} (${scope})`
                        : source === "builtin"
                            ? (scope === "user" ? "Built-in" : "Built-in (project)")
                            : (scope === "user" ? "User" : "Project");
                    groupMap.set(key, { label, origin, scope, source, items: [] });
                }
                const fileName = basename(path);
                const parentFolder = basename(dirname(path));
                let displayName;
                if (source === "builtin" && path.startsWith("builtin:")) {
                    displayName = path.slice("builtin:".length);
                } else if (resourceType === "extensions" && parentFolder !== "extensions") {
                    displayName = `${parentFolder}/${fileName}`;
                } else if (resourceType === "skills" && fileName === "SKILL.md") {
                    displayName = parentFolder;
                } else {
                    displayName = fileName;
                }
                groupMap.get(key).items.push({
                    resourceType,
                    path,
                    displayName,
                    enabled: Boolean(enabled),
                    origin,
                    scope,
                    source,
                    baseDir,
                });
            }
        };
        add(resolved.extensions, "extensions");
        add(resolved.skills, "skills");
        add(resolved.prompts, "prompts");
        add(resolved.themes, "themes");
        const groups = Array.from(groupMap.values());
        groups.sort((a, b) => {
            if (a.origin !== b.origin) return a.origin === "package" ? -1 : 1;
            if (a.scope !== b.scope) return a.scope === "user" ? -1 : 1;
            return a.source.localeCompare(b.source);
        });
        return { hasProject: projectTrusted, groups };
    };

    if (input.action === "resources_list") {
        return await resolveCatalog();
    }

    // resources_toggle
    const writeScope = input.writeScope === "project" && projectTrusted ? "project" : "user";
    const item = input.item;
    if (!item || !["extensions", "skills", "prompts", "themes"].includes(item.resourceType)) {
        return fail("request");
    }
    const enabled = Boolean(input.enabled);
    const scopeSettings = writeScope === "project"
        ? settingsManager.getProjectSettings()
        : settingsManager.getGlobalSettings();
    const stripPrefix = p => (p.startsWith("!") || p.startsWith("+") || p.startsWith("-") ? p.slice(1) : p);
    const projectDir = join(cwd, ".pi");

    if (item.origin === "top-level") {
        const arrayKey = item.resourceType;
        const current = [...(scopeSettings[arrayKey] ?? [])];
        let pattern;
        if (item.source === "builtin") {
            pattern = item.path;
        } else if (writeScope === "project" && item.scope === "user") {
            pattern = item.path;
        } else {
            const base = item.baseDir ?? (writeScope === "project" ? projectDir : agent);
            pattern = relative(base, item.path);
        }
        const candidates = new Set([pattern, item.path]);
        if (item.baseDir) candidates.add(relative(item.baseDir, item.path));
        const updated = current.filter(p => !candidates.has(stripPrefix(p)));
        if (writeScope === "project" && item.scope === "user" && item.source !== "builtin" && !updated.includes(item.path)) {
            updated.push(item.path);
        }
        updated.push(`${enabled ? "+" : "-"}${pattern}`);
        if (writeScope === "project") {
            if (arrayKey === "extensions") settingsManager.setProjectExtensionPaths(updated);
            else if (arrayKey === "skills") settingsManager.setProjectSkillPaths(updated);
            else if (arrayKey === "prompts") settingsManager.setProjectPromptTemplatePaths(updated);
            else if (arrayKey === "themes") settingsManager.setProjectThemePaths(updated);
        } else {
            if (arrayKey === "extensions") settingsManager.setExtensionPaths(updated);
            else if (arrayKey === "skills") settingsManager.setSkillPaths(updated);
            else if (arrayKey === "prompts") settingsManager.setPromptTemplatePaths(updated);
            else if (arrayKey === "themes") settingsManager.setThemePaths(updated);
        }
    } else {
        const packages = [...(scopeSettings.packages ?? [])];
        let pkgIndex = packages.findIndex(pkg => (typeof pkg === "string" ? pkg : pkg.source) === item.source);
        if (pkgIndex === -1 && writeScope === "project") {
            packages.push({ source: item.source, autoload: false });
            pkgIndex = packages.length - 1;
        }
        if (pkgIndex !== -1) {
            let pkg = typeof packages[pkgIndex] === "string" ? { source: packages[pkgIndex] } : { ...packages[pkgIndex] };
            const arrayKey = item.resourceType;
            const current = [...(pkg[arrayKey] ?? [])];
            const pattern = relative(item.baseDir ?? dirname(item.path), item.path);
            const updated = current.filter(p => stripPrefix(p) !== pattern);
            updated.push(`${enabled ? "+" : "-"}${pattern}`);
            pkg[arrayKey] = updated.length > 0 ? updated : undefined;
            if (!["extensions", "skills", "prompts", "themes"].some(k => pkg[k] !== undefined) && pkg.autoload === undefined) {
                packages[pkgIndex] = pkg.source;
            } else {
                packages[pkgIndex] = pkg;
            }
            if (writeScope === "project") settingsManager.setProjectPackages(packages);
            else settingsManager.setPackages(packages);
        }
    }
    if (typeof settingsManager.flush === "function") {
        await settingsManager.flush();
    }
    return await resolveCatalog();
}

async function run(input) {
    const { agent, workspace, action, file, model, offline } = input;
    if (action === "resources_list" || action === "resources_toggle") {
        return await handleResources(input, agent, workspace);
    }
    if (action === "keys") {
        const { KeybindingsManager, KEYBINDINGS } = await load("core/keybindings");
        const bindings = KeybindingsManager.create(agent);
        if (bindings.getLoadError()) return fail("keys");
        return { keys: Object.entries(bindings.getEffectiveConfig()).map(([id, value]) => {
            const keys = Array.isArray(value) ? value : [value];
            return [id, KEYBINDINGS[id]?.description ?? id, keys.join(" · ")];
        }) };
    }
    if (action === "scope") {
        const { resolveModelScopeFromModels } = await load("core/model-resolver");
        const { scopedModels, diagnostics } = resolveModelScopeFromModels(input.patterns, input.models);
        return {
            models: scopedModels.map(({ model, thinkingLevel }) => [model.provider + "/" + model.id, thinkingLevel]),
            unmatched: diagnostics.filter(d => d.code === "no-match").map(d => d.pattern),
        };
    }
    if (!["share", "report", "export_jsonl"].includes(action)) return fail("request");
    if (offline && (action === "share" || input.upload || input.attachment === "summary")) return fail("offline");

    const { SessionManager, parseSessionEntries } = await load("core/session-manager");
    const persisted = file && input.size !== null;
    const unchanged = () => {
        const stat = statSync(file, { bigint: true });
        return stat.isFile() && stat.size === BigInt(input.size) && stat.size <= 128n * 1024n * 1024n
            && stat.mtimeNs.toString() === input.mtime;
    };
    if (persisted && !unchanged()) return fail("changed");
    const entries = persisted ? parseSessionEntries(readFileSync(file, "utf8")) : [];
    if (persisted && (!unchanged() || entries[0]?.type !== "session" || entries[0].id !== input.id)) {
        return fail("changed");
    }
    const sm = SessionManager.inMemory(workspace, undefined, entries);
    if (input.leaf) {
        if (!sm.getEntry(input.leaf)) return fail("changed");
        sm.branch(input.leaf);
    } else {
        sm.resetLeaf();
    }
    if ((action === "share" || action === "export_jsonl" || input.attachment !== "none") && !sm.getBranch().some(e => e.type === "message")) {
        return fail("empty");
    }
    if (action === "export_jsonl") {
        if (typeof input.output !== "string" || !input.output.toLowerCase().endsWith(".jsonl")) {
            return fail("request");
        }
        const { serializeSessionBranch } = await load("core/session-export");
        writeFileSync(input.output, serializeSessionBranch(sm), "utf8");
        return { exported: input.output };
    }
    const loadRuntime = async () => {
        const { ModelRuntime } = await load("core/model-runtime");
        return ModelRuntime.create({ authPath: join(agent, "auth.json"), modelsPath: join(agent, "models.json") });
    };
    if (action === "share") {
        const { shareSession } = await load("modes/interactive/session-share");
        const { initTheme } = await load("modes/interactive/theme/theme");
        const { exportSessionToHtml } = await load("core/export-html/index");
        initTheme("dark");
        // Pi 负责 Radius 或 gh 的认证和上传。限定用户选择的目标，禁止自动改投。
        if (!["gist", "radius"].includes(input.target)) return fail("request");
        const runtime = input.target === "radius" ? await loadRuntime() : undefined;
        const session = {
            modelRuntime: runtime,
            sessionManager: sm,
            settingsManager: { getSessionShareDestination: () => input.target },
            state: { systemPrompt: "", tools: [] },
            exportToHtml: (outputPath, opts) => exportSessionToHtml(
                Object.assign(Object.create(sm), { getSessionFile: () => file }), undefined,
                { ...opts, outputPath }
            ),
        };
        let result = fail("share");
        await shareSession({
            session,
            ui: { setFocus() {}, requestRender() {} },
            editorContainer: { clear() {}, addChild() {} },
            showError(message) {
                if (/GitHub CLI/i.test(message)) result = fail("github");
                else if (/Radius authentication/i.test(message)) result = fail("radius");
            },
            showStatus(message) {
                const links = stripVTControlCharacters(message).match(/https:\/\/[^\s\x00-\x1f]+/g) ?? [];
                if (links.length) result = { links };
            },
        });
        return result;
    }

    const { SettingsManager } = await load("core/settings-manager");
    const settings = SettingsManager.create(workspace, agent, { projectTrusted: false }).getGlobalSettings();
    const report = await load("core/bug-report");
    const runtime = model ? await loadRuntime() : undefined;
    const selected = model && runtime.getModel(model.provider, model.id);
    const messages = sm.buildSessionContext().messages;
    const includeSession = input.attachment === "session";
    const includeSummary = input.attachment === "summary";
    let summary;
    if (includeSummary) {
        if (!selected) return fail("model");
        const { createAgentSession } = await load("core/sdk");
        const { DefaultResourceLoader } = await load("core/resource-loader");
        // 摘要只使用明确选择的模型。内存中运行，不重复加载工作区插件。
        const settingsManager = SettingsManager.inMemory();
        const resourceLoader = new DefaultResourceLoader({
            cwd: workspace, agentDir: agent, settingsManager, noExtensions: true, noSkills: true,
            noPromptTemplates: true, noThemes: true, noContextFiles: true,
        });
        const { session } = await createAgentSession({
            cwd: workspace, agentDir: agent, sessionManager: sm, settingsManager, resourceLoader,
            modelRuntime: runtime, model: selected, noTools: true,
        });
        try {
            summary = await session.summarizeForBugReport({ hint: input.hint, signal: AbortSignal.timeout(90000) });
        } finally {
            session.dispose();
        }
    }
    const { serializeSessionBranch } = await load("core/session-export");
    const diagnosticSettings = {};
    for (const key of ["transport", "defaultThinkingLevel", "tuiMode", "hideThinkingBlock", "httpIdleTimeoutMs"]) {
        if (["boolean", "number", "string"].includes(typeof settings[key])) diagnosticSettings[key] = settings[key];
    }
    const diagnostics = report.collectBugReportDiagnostics({
        getSessionId: () => sm.getSessionId(), getEntries: () => sm.getBranch(),
    });
    // 错误原文和提供商诊断也可能含对话片段。没有明确选择附带对话时只保留状态。
    if (!includeSession) {
        diagnostics.assistant = diagnostics.assistant.map(({ entryId, timestamp, provider, model, api, stopReason }) =>
            ({ entryId, timestamp, provider, model, api, stopReason, diagnostics: [] }));
    }
    const bundle = {
        metadata: report.collectBugReportMetadata({
            hint: input.hint, sessionId: input.id || sm.getSessionId(), cwd: workspace,
            includeSession, includeSummary, messageCount: messages.length, model: selected,
            modelRuntime: runtime, thinkingLevel: input.level, extensions: [], extensionErrors: [],
            globalSettings: diagnosticSettings, projectSettings: {},
        }),
        diagnostics,
        sessionJsonl: includeSession ? serializeSessionBranch(sm) : undefined,
        summary,
    };
    if (input.upload) {
        const { uploadBugReport } = await load("core/bug-report-upload");
        const uploaded = await uploadBugReport(bundle, {
            gatewayUrl: "https://radius.pi.dev", signal: AbortSignal.timeout(45000),
        });
        return { report: uploaded.id };
    }
    // 先在私有目录生成归档，再独占复制到项目目录，绝不覆盖同名文件。
    const { copyFileSync, constants } = await import("node:fs");
    const name = report.bugReportArchiveFileName(bundle.metadata.id);
    const dir = mkdtempSync(join(workspace, ".iqpi-report-"));
    const temp = join(dir, name);
    try {
        await report.writeBugReportArchive(bundle, temp);
        copyFileSync(temp, join(workspace, name), constants.COPYFILE_EXCL);
        return { zip: name };
    } finally {
        try { unlinkSync(temp); } catch {}
        try { rmdirSync(dir); } catch {}
    }
}

try {
    const input = JSON.parse(readFileSync(0, "utf8"));
    const result = await run(input);
    process.stdout.write(JSON.stringify(result), () => process.exit(0));
} catch {
    // 禁止把 SDK 异常、认证详情或用户输入返回界面或写进日志。
    process.stdout.write(JSON.stringify(fail("failed")), () => process.exit(1));
}
