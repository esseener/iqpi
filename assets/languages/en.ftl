# iqpi in English. This is the source catalog: every other language is a
# file like this one with the same ids, and a text that a language does not
# have is shown from here.
#
# The format is Fluent (https://projectfluent.org/fluent/guide/).
#   id = Text with a { $name } that the app fills in.
# A text that depends on a number picks a form by it:
#   sessions = { $count ->
#       [one] { $count } session
#      *[other] { $count } sessions
#   }
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.
#
# Not here, and always in English: what pi, the model and plugins write, and
# the errors a plugin gets back from the app.

# The name of this language, in the language itself.
language-name = English

## The menu bar

menu-about = About the assistant
menu-check-for-updates = Check for Pi updates…
menu-settings = Settings…
menu-services = Services
menu-hide = Hide assistant
menu-hide-others = Hide Others
menu-show-all = Show All
menu-quit = Quit assistant
menu-file = File
menu-new-session = New Session
menu-close-session = Close Session
menu-reload-sessions = Reload Project Sessions
menu-reload-all-sessions = Reload All Sessions
menu-add-project = Add Project…
menu-search-sessions = Search Sessions…
menu-edit = Edit
menu-undo = Undo
menu-redo = Redo
menu-cut = Cut
menu-copy = Copy
menu-copy-block = Copy block
menu-paste = Paste
menu-select-all = Select All
menu-view = View
menu-left-panel = Left Panel
menu-right-panel = Right Panel
menu-files = Files
menu-changes = Changes
menu-session-tree = Session Tree
menu-change-model = Change Model
menu-toggle-details = Expand or Collapse Step Details
menu-enter-full-screen = Enter Full Screen
menu-window = Window
menu-minimize = Minimize
menu-zoom = Zoom

## The title bar

titlebar-working = Working
titlebar-ready = Ready
titlebar-stopped = Stopped
titlebar-settings = Settings
titlebar-search = Search
titlebar-session-tree = Session tree
titlebar-collapse-step-details = Collapse step details
titlebar-expand-step-details = Expand step details
titlebar-settings-and-more = Settings and more
titlebar-left-panel = Left panel
titlebar-hide-left = Hide left panel
titlebar-show-left = Show left panel
titlebar-logo-hint = { $action } · Right-click for assistant menu
titlebar-right-panel = Right panel
titlebar-downloading = Downloading { $version }
titlebar-restart-to-update = Restart to update
titlebar-downloaded = Version { $version } downloaded
titlebar-dismiss = Dismiss
titlebar-minimize = Minimize
titlebar-restore = Restore
titlebar-maximize = Maximize
titlebar-close = Close

## The side panels

panel-projects = Projects
panel-resize = Drag to resize, double-click to reset
panel-files = Files
panel-changes = Changes

## Tabs and the sidebar

hub-empty-no-projects = Add a project folder to get started
hub-empty-no-session = Pick a session on the left or start a new one
hub-add-project = Add project
hub-new-session = New session
hub-close-question = Close "{ $title }"?
hub-close-about = pi is still working in this session. Closing it stops the run. The session itself is kept.
hub-remove-drafts-question = Remove this project from the list?
hub-quit-question = Quit iqpi?
hub-unsent-warning = Unsent text and attachments will be lost.
hub-close-changed = A session changed. Closing was cancelled.
hub-close = Close
hub-cancel = Cancel
hub-projects-not-saved = Could not save the project list: { $error }
hub-settings = Settings
hub-close-settings = Close settings
hub-close-session = Close session
hub-search-sessions = Search sessions
# The menu of a side panel.
hub-move-to-the-left = Move to the left
hub-move-to-the-right = Move to the right
hub-hide-panel = Hide panel
hub-check-for-updates = Check for Pi updates
hub-about = About the assistant
hub-about-iqpi = Personal assistant { $version } · Powered by Pi CLI
hub-quit = Quit
hub-reload-project = Reload the sessions of this project
hub-remove-while-running = Work is running: stop it first
hub-remove-project = Remove from list
hub-hide-hidden-sessions = Hide hidden sessions
sidebar-switch = Switch sessions
sidebar-switch-placeholder = Find a session, project or group
sidebar-search-body = Search messages
sidebar-no-match = No session found. Try searching messages.
sidebar-you = You
sidebar-extension = Add-on
sidebar-selected = { $count } selected
sidebar-organize = Organize selected sessions
sidebar-cancel-selection = Clear selection
sidebar-batch-changed = The selection changed. No sessions were moved.
sidebar-pinned = Pinned
sidebar-working = Working
sidebar-active = Recent
sidebar-snoozed = Snoozed
sidebar-settled = Settled
sidebar-archived = Archived
sidebar-waiting = Needs input
sidebar-terminal = In terminal
sidebar-unread = Unread
sidebar-minutes = In { $count } min
sidebar-pin = Pin session
sidebar-unpin = Unpin
sidebar-mark-read = Mark as read
sidebar-mark-unread = Mark as unread
sidebar-group = Move to group…
sidebar-group-name = New group name
sidebar-create-group = Create group and move
sidebar-ungroup = Remove from group
sidebar-settle = Settle
sidebar-reopen = Reopen
sidebar-archive = Archive session
sidebar-restore = Restore from archive
sidebar-later = Snooze…
sidebar-hour = In 1 hour
sidebar-four-hours = In 4 hours
sidebar-day = Tomorrow at this time
sidebar-week = In a week
sidebar-wake = Wake now
sidebar-organized = Updated
sidebar-undo = Undo
sidebar-back = Back
sidebar-reveal = Show in folder
sidebar-more = Load older sessions
sidebar-row-changed = The session changed. Select it again.
sidebar-archive-empty = Pi has not saved this session yet.
sidebar-restore-first = Restore this session from Archived first.
sidebar-archive-busy = Finish the task and review any unsent drafts before archiving.
sidebar-attach-busy = Finish the current action in this session before dropping files.
hub-no-sessions-yet = No sessions yet
hub-loading-sessions = Loading sessions…
# The "…" button on a session of the sidebar.
hub-more = More
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = Show
hub-hide-toggle = Hide
hub-move-to-trash = Move to Trash
hub-rename = Rename
hub-show-session = Show session
hub-hide-session = Hide session
hub-delete-menu = Delete…
hub-session-name = Session name
hub-pi-not-ready = pi is not ready yet; try again in a moment.
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = This session is open in { $holder }. Rename it there or close it first.
hub-could-not-rename = Could not rename the session: { $error }
hub-close-all-about = Closing stops the runs. The sessions themselves are kept.
hub-delete-question = Delete "{ $title }"?
hub-delete-about = The session file moves to the Trash, so it can still be restored from there.
hub-delete-confirm = Delete
hub-delete-changed = The session changed or is busy. Nothing was deleted.
hub-delete-open-elsewhere = This session is open in { $holder }. Close it there first.
hub-could-not-delete = Could not delete the session: { $error }
hub-hidden-sessions = { $count ->
    [one] { $count } hidden session
   *[other] { $count } hidden sessions
}

## Notices and questions of the window

hub-up-to-date = iqpi { $version } is up to date.
hub-update-ready = iqpi { $version } is ready: use "Restart to update" in the title bar.
hub-update-failed = Update failed: { $error }
hub-updated = Updated to iqpi { $version } (from { $previous }).
hub-restart-question = pi is still working. Restart anyway?
hub-restart-about = Running work stops; the sessions themselves are saved.
hub-restart = Restart
hub-reload = Reload
hub-reload-skipped = Skipped { $count } sessions that became busy during reload.
hub-plugin-needs-session = Open a session first: the plugin has nowhere to insert text.
# A iqpi:// link that points to a folder that is gone.
hub-link-no-project = Cannot open { $url }: no such project folder.
# The button of the folder picker.
hub-add = Add
hub-picker-failed = Could not open the folder picker: { $error }
hub-project-still-running = Work is still running in "{ $project }". Stop it before removing the project.
hub-add-a-project-first = Add a project first.
hub-another-app = another app
hub-open-elsewhere = This session is open in { $holder }. Close it there first: pi does not protect a session file from two writers.
hub-pi-being-checked = pi is still being checked, try again in a moment.
hub-pi-not-ready-steps = pi is not ready: see the steps in the main area.
hub-reload-question = { $count ->
    [one] pi is working in a session. Reload anyway?
   *[other] pi is working in { $count } sessions. Reload anyway?
}
hub-reloaded = { $count ->
    [one] Reloaded { $count } session.
   *[other] Reloaded { $count } sessions.
}

## When pi is missing, too old or too new

setup-checking-pi = Checking pi…
# The chip at the bottom of the sidebar.
setup-chip-ready = pi { $version } (iqpi)
setup-chip-untested = pi { $version } (iqpi) · not tested yet
setup-chip-not-installed = pi not installed
setup-chip-did-not-start = pi did not start
setup-chip-update-needed = pi { $version } · update needed
setup-chip-not-supported = pi { $version } · not supported yet
setup-install-title = Install pi to get started
setup-install-about = iqpi uses your local Pi installation. Choose a model and check the configuration folder in Settings.
setup-missing = Pi wasn’t found
setup-one-pi = iqpi and your terminal will share Pi models, accounts and sessions.
setup-user-install = Installs for your account and adds pi to your user PATH.
setup-official = Official
setup-mirror = China mirror
setup-download-source = Source
setup-mirror-tip = Downloads from npmmirror with the same integrity checks.
setup-one-click = Install Pi { $version }
setup-offline-kit = Use offline package
setup-kit-hint = Select pi-{ $version }-windows-x64-offline.zip
setup-download-step = Downloading Node.js… { $percent }%
setup-check-step = Checking the package…
setup-install-step = Installing Pi and its dependencies…
setup-verify-step = Checking that Pi starts…
setup-system-tools = System download or archive tools are missing. Follow the Pi installation guide.
setup-install-io = Cannot write to the install folder. Check permissions and disk space.
setup-unpack-failed = Extraction failed. Check disk space and try again.
setup-kit-invalid = Wrong or damaged offline package. Select the original archive.
setup-download-failed = Download failed. Try another source or an offline package.
setup-node-invalid = Installation stopped because Node.js verification failed.
setup-packages-failed = Pi dependency installation failed. Check disk space or try another source.
setup-verify-failed = Installation stopped because Pi could not start.
setup-install-conflict = The install folder is occupied or unavailable. Check again for Pi.
setup-path-failed = Pi is installed. Add { $path } to your user PATH for terminal access.
setup-update-title = Update pi
setup-update-about = pi { $version } is installed. This app needs pi { $needed } or newer.
setup-newer-title = pi { $major }.{ $minor } is newer than this app
setup-newer-about = This version of iqpi supports pi { $major }.x. A newer app version may support pi { $installed }.
setup-failed-title = Could not start pi
setup-failed-about = pi was found, but `pi --version` did not answer.
setup-copy = Copy
setup-check-again = Check again
setup-checks-on-return = Also checks again when you return to the app
# Above a command to copy.
setup-installer = Installer
setup-npm = Install with npm (Node.js 22.19+)
setup-pi-documentation = Installation guide
setup-unusual-place = Installed somewhere unusual? Set PI_EXECUTABLE to its path and reopen the app.
setup-run-in-a-terminal = Run in a terminal
setup-update-with-npm = If this command is unavailable, use your original installation method to upgrade.
setup-found = Found { $program }
setup-check-for-updates = Check for Updates
setup-check-pi-again = Check pi again
setup-found-version = Found pi { $version } at { $program }
setup-error = Error
setup-needs-node = pi needs Node.js 22.19 or newer on the same PATH.

## Chat

chat-message-placeholder = Message pi…
# The name of a pasted picture in the message field.
attachment-image = Image { $number }
attachment-image-label = Image
chat-link-checking = Checking { $session }
chat-link-open = Open { $session }
chat-link-project-missing = project { $project } isn't in the sidebar
chat-link-add-project = This session belongs to { $folder }. Add that project to the sidebar to open it here.
chat-link-current = This is the session you're in
chat-new-session = New session
chat-could-not-start = Could not start { $program }: { $error }
chat-pi-is-not-connected = pi is not connected
chat-unrecognized-line-from-pi = Unrecognized line from pi: { $line }
chat-run-stopped = Run stopped.
chat-retry = Retry { $attempt }/{ $attempts }: { $error }
chat-retry-restored = Retry succeeded. Connection restored.
chat-retry-stopped = Retry stopped
chat-retries-did-not-help = Retries did not help
chat-compaction-failed = Compaction failed
chat-extension-error = Extension error in { $extension }: { $error }
chat-unknown-error = unknown error
chat-go-back-not-in-tree = Could not go there: this message is not in pi's session tree.
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    Session: { $file }
    Messages: { $from_you } from you, { $answers } answers, { $tool_calls } tool calls.
    Tokens: { $input } in, { $output } out, { $cache_read } cache read.
    Cost: ${ $cost }.
    { $context }
chat-info-not-saved = not saved yet
chat-info-context = Context: { $tokens } of { $window } ({ $percent }%).
chat-info-context-unknown = Context: unknown until the next answer.
chat-process-open = Show process
chat-process-close = Hide process
chat-process-done = Completed
chat-process-open-history = View history
chat-process-close-history = Hide history
chat-process-tools = Tool calls · { $count }
chat-no-final = No final response
chat-message-copied = Copied
chat-edit-message = Edit and resend
chat-edit-wait = Wait for the reply to finish before editing
chat-edit-note = Editing · Resending keeps the original chat
chat-edit-on-branch = Editing in a new branch
chat-edit-send = Resend
chat-edit-images = Keep images · { $count }
chat-edit-command = Cancel editing before running a command.
chat-edit-changed = The content changed. Review the message before sending.
chat-copied-the-last-answer = Copied the last answer.
chat-nothing-to-copy = There is no answer to copy yet.
chat-exported-to = Exported to { $path }
chat-wait-to-clone = Wait until pi is idle, then clone.
chat-name-usage = Usage: /name <new session name>
chat-wait-to-compact = Wait until pi finishes, then compact.
chat-wait-to-move = Wait until pi is idle, then move in the tree.
chat-move-needs-extension = Moving in the tree needs the app's pi extension, which could not be written to the app data folder.
chat-fork-not-a-point = Could not fork: pi does not list this message as a fork point.
chat-fork-cancelled = An extension cancelled the fork.
chat-search-models = Search models…
chat-unknown-status = unknown status
chat-pi-exited = pi exited ({ $status }).
chat-status-forking = Forking…
chat-status-moving = Moving in the session tree…
chat-status-compacting = Compacting context…
chat-status-loading = Loading history…
chat-status-sending = Sending…
chat-status-waiting = Waiting for your answer…
chat-status-running = Running { $tool }…
chat-status-writing = Writing…
chat-status-thinking = Thinking…
chat-status-working = Working…
chat-model = Model
chat-restart-pi = Restart pi
chat-steering-message = Steering message
chat-live-log = Live log
chat-full-log = Full log
chat-summary-branch = Summary of the branch you left
chat-summary-compacted = Context compacted
chat-summary-stopped = Compaction stopped
chat-summary-failed = Compaction failed: { $reason }
chat-summary-tokens = { $before } → { $after } tokens
chat-summary-from-tokens = from { $before } tokens
chat-notice-cache-warm = Cache warmed{ $note }{ $cost }
chat-notice-compaction-cost = Compaction used { $tokens } tokens{ $cost }
chat-notice-branch-cost = Branch summary used { $tokens } tokens{ $cost }
chat-notice-cache-miss = Cache miss · { $tokens } tokens billed again{ $cost }
chat-notice-cache-switch = Cache miss after switching models · { $tokens } tokens billed again{ $cost }
chat-notice-cache-idle = Cache miss after { $minutes } min idle · { $tokens } tokens billed again{ $cost }
chat-notice-dropped = { $provider } omitted reasoning items · { $count }{ $reason }
chat-fork-from-this-message = Fork from this message
chat-fork-after-this-turn = Fork after this turn
chat-go-back-to-message = Go back and edit this message
chat-go-back-to-this-answer = Go back to this answer
chat-loading-models = Loading models…
chat-refresh-from = Reload Pi models from { $path }
chat-refresh-models = Reload model settings from Pi
chat-models-queued = Models will refresh when the session is idle
chat-models-protected = To keep this session intact, refresh models in a new session
home-model-none = Pi connected · No models available
home-model-active = { $model } · Models available: { $count }
home-model-count = Pi · Models available: { $count }
pi-model-directory = Pi settings folder: { $path }
home-pi-details = Thinking levels: { $levels } · Local commands: { $commands } · { $path }
chat-model-list-failed = Could not load models
chat-retry-models = Retry
chat-no-available-models = No models available. Set up an account for this Pi profile.
chat-no-models-match = No models match
chat-thinking-level = Thinking
pi-level-off = Off
pi-level-minimal = Minimal
pi-level-low = Low
pi-level-medium = Medium
pi-level-high = High
pi-level-xhigh = Extra high
pi-level-max = Max
pi-more-options = Advanced settings
wallpaper-more-options = Fit and rotation
wallpaper-library-options = Library
pi-defaults-open = Model and tool defaults
settings-more-options = More settings
chat-change-model = Change model
chat-add-files = Attach files or images
chat-attach-failed = Could not attach files. Select them again.
chat-images-text-only = This model only accepts text. Choose a model that supports images. Your draft is saved here.
chat-images-too-large = The images exceed 16 MiB in total. Send them in smaller groups.
chat-images-command = This command cannot receive images. Remove them or send a regular message.
chat-steer-the-run = Steer the run
chat-send = Send
chat-not-sent = This message wasn't sent. { $reason }
chat-no-receipt = Connection lost. Delivery could not be confirmed.
chat-restore-draft = Restore draft
chat-stop = Stop
chat-compact-context = Compact context
chat-loading-session-history = Loading session history…
chat-ready = Ready
chat-choose-model-hint = Choose a model or connect a provider in Models & accounts
chat-empty-hint = Enter to send  ·  Shift + Enter for a new line
assistant-greeting = What can I help with today?
chat-short-placeholder = Message…
chat-steer-placeholder = Add a detail…
dialog-select-placeholder = Type an option number…
dialog-choose-above = Choose Yes or No above
assistant-voice-title = Response style
assistant-voice-about = Applies to new or reloaded chats. Custom prompt arguments in a setup take precedence.
assistant-voice-personal = Personal assistant
assistant-voice-original = Pi default
chat-provider-error = Provider error
chat-response-interrupted = Response interrupted.
chat-response-limit = The reply reached the model’s output limit. Send “continue” to resume.
chat-status-preparing = Preparing { $tool }…
chat-hide-output = Hide output
chat-show-output = Show output
chat-hide-summary = Hide summary
chat-show-summary = Show summary
chat-hide-thought = Hide thought
chat-show-thought = Show thought
# Under the first lines of a tool's output.
chat-more-lines = { $count ->
    [one] … { $count } more line
   *[other] … { $count } more lines
}
# Above the last lines of a tool's output.
chat-earlier-lines = { $count ->
    [one] … { $count } earlier line
   *[other] … { $count } earlier lines
}
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } tok/s
chat-speed-detail = { $tokens } tokens in { $seconds } s
chat-copy-code = Copy Code
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = provider error

## Chat: the command menu, the session tree and the context ring

chat-select = Select
chat-complete = Complete
chat-run = Run
chat-add-the-skill = Add the skill
chat-close = Close
chat-loading-the-session-tree = Loading the session tree…
chat-tree-empty = Nothing here yet: send a message first.
chat-your-message = Your message
chat-answer = Answer
chat-compaction-summary = Compaction summary
chat-branch-summary = Branch summary
chat-session-tree = Session tree
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
    [one] { $entries } entry
   *[other] { $entries } entries
}, { $branches ->
    [0] no branches
    [one] { $branches } branch point
   *[other] { $branches } branch points
}
chat-move = Move
chat-branches = Branches
chat-go-here = Go here
chat-go-here-summarize = Go here, summarize the branch you leave
chat-fork-into-a-new-session = Fork into a new session
chat-context-compacted = Context compacted
chat-branch-summary-of = Branch summary: { $text }
# Who wrote an entry of the tree.
chat-tree-you = You
# A mark on the entry of the tree the session is at.
chat-tree-current = current
chat-context-used = Context { $percent }% used
chat-context-usage = Context usage
chat-context-used-of = { $percent }% used · { $tokens } / { $window } tokens
chat-context-known-later = Known after the next answer · { $window } tokens
chat-unknown-for-this-model = Unknown for this model
chat-compacts-automatically-at = Compacts automatically at { $percent }%
chat-automatic-compaction-is-off = Automatic compaction is off
chat-context-window = Context window
chat-last-turn = Last turn
chat-cache-share = { $percent }% cached
chat-expires-in = Expires in
# Instead of the time left, in "Expires in".
chat-cache-expired = expired
chat-prompt-cache = Prompt cache
chat-plan-limits = Plan limits
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = resets in { $time }
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $percent }% of { $limit }
chat-last-answer = Last answer
chat-speed = Speed
chat-written = Written
chat-this-session = This session
chat-input-output = Input / Output
chat-cache-read-write = Cache read / write
chat-cost = Cost
chat-subscription = Subscription
chat-footer-context = Context { $percent }% ({ $tokens }/{ $window })
chat-footer-context-short = Ctx { $percent }%
chat-footer-context-window = Context —/{ $window }
chat-footer-cache = Cache { $percent }%
chat-footer-thinking = Think: { $level }
chat-footer-tools = Tools { $count }
chat-footer-tool-running = Tools { $count } · { $name }

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = app
slash-source-terminal = Terminal
slash-terminal-guide = Use in the native Pi terminal
slash-thinking = View or change the thinking level
slash-level = [level]
slash-resume = Find and resume a session
cmd-scope = Choose models for cycling
cmd-keys = Keyboard shortcuts
cmd-assistant-menu = Assistant menu
cmd-no-files = Remove attachments first. Feedback accepts text. Choose conversation data in the next step.
cmd-import = Import a session
cmd-import-path = [JSONL file path]
cmd-share = Share session
cmd-trust = Project trust
cmd-bug = Report a problem to Pi
cmd-bug-hint = What went wrong? (optional)
cmd-review = Review this action
cmd-no-matches = No shortcuts match
cmd-wait = Please wait for the current task to finish.
cmd-processing = Working…
cmd-folder = Show in folder
cmd-no-sdk = This action requires Node.js and local modules matching the current Pi version.
cmd-sdk-error = Pi could not finish this action. Check your installation and connection.
cmd-empty = This session has no saved messages yet.
cmd-too-large = The session exceeds 128 MiB. Export a shorter branch first.
cmd-offline = Pi is offline. Network actions are disabled.
cmd-no-summary = Pi cannot summarize with this model. Choose a different attachment.
cmd-bad-keys = Could not read the current Pi shortcut settings.
keys-app = Desktop app
keys-terminal = Pi terminal
keys-search = Search actions or keys…
keys-newline = Insert a new line
keys-model-list = Model list
keys-session-list = Session list
keys-dialog-list = Selection menu
keys-text-editor = Editor
keys-fullscreen = Full-screen chat
keys-conversation = Chat
keys-fullscreen-toggle = Toggle full screen
keys-open-tab = Switch to session 1–9
scope-add-shown = Select matches
scope-clear-shown = Deselect matches
scope-list-missing = Select at least one available model.
trust-force = The launch option { $flag } overrides saved trust decisions.
import-external = Opening another project uses that project's Pi profile and trust settings.
keys-unbound = Unassigned
keys-pi-tui-editor-cursorup = Move cursor up
keys-pi-tui-editor-cursordown = Move cursor down
keys-pi-tui-editor-historyprevious = Select previous prompt history entry
keys-pi-tui-editor-historynext = Select next prompt history entry
keys-pi-tui-editor-cursorleft = Move cursor left
keys-pi-tui-editor-cursorright = Move cursor right
keys-pi-tui-editor-cursorwordleft = Move cursor word left
keys-pi-tui-editor-cursorwordright = Move cursor word right
keys-pi-tui-editor-cursorlinestart = Move to line start
keys-pi-tui-editor-cursorlineend = Move to line end
keys-pi-tui-editor-jumpforward = Jump forward to character
keys-pi-tui-editor-jumpbackward = Jump backward to character
keys-pi-tui-editor-pageup = Page up
keys-pi-tui-editor-pagedown = Page down
keys-pi-tui-editor-deletecharbackward = Delete character backward
keys-pi-tui-editor-deletecharforward = Delete character forward
keys-pi-tui-editor-deletewordbackward = Delete word backward
keys-pi-tui-editor-deletewordforward = Delete word forward
keys-pi-tui-editor-deletetolinestart = Delete to line start
keys-pi-tui-editor-deletetolineend = Delete to line end
keys-pi-tui-editor-yank = Yank
keys-pi-tui-editor-yankpop = Yank pop
keys-pi-tui-editor-undo = Undo
keys-pi-tui-input-newline = Insert newline
keys-pi-tui-input-submit = Submit input
keys-pi-tui-input-tab = Tab / autocomplete
keys-pi-tui-input-copy = Copy selection
keys-pi-tui-select-up = Move selection up
keys-pi-tui-select-down = Move selection down
keys-pi-tui-select-pageup = Selection page up
keys-pi-tui-select-pagedown = Selection page down
keys-pi-tui-select-confirm = Confirm selection
keys-pi-tui-select-cancel = Cancel selection
keys-pi-tui-altscreen-pageup = Scroll viewport up one page
keys-pi-tui-altscreen-pagedown = Scroll viewport down one page
keys-pi-tui-altscreen-halfpageup = Scroll viewport up half a page
keys-pi-tui-altscreen-halfpagedown = Scroll viewport down half a page
keys-pi-tui-altscreen-lineup = Scroll viewport up one line
keys-pi-tui-altscreen-linedown = Scroll viewport down one line
keys-pi-tui-altscreen-previousprompt = Jump to previous semantic prompt
keys-pi-tui-altscreen-nextprompt = Jump to next semantic prompt
keys-pi-tui-altscreen-search = Search the primary scroll view
keys-pi-tui-altscreen-searchnext = Select the next search match
keys-pi-tui-altscreen-searchprevious = Select the previous search match
keys-pi-tui-altscreen-searchclose = Close transcript search
keys-pi-tui-altscreen-top = Scroll viewport to top
keys-pi-tui-altscreen-bottom = Scroll viewport to bottom
keys-pi-app-interrupt = Cancel or abort
keys-pi-app-clear = Clear editor
keys-pi-app-exit = Exit when editor is empty
keys-pi-app-suspend = Suspend to background
keys-pi-app-thinking-cycle = Cycle thinking level
keys-pi-app-thinking-save = Save thinking level
keys-pi-app-model-cycleforward = Cycle to next model
keys-pi-app-model-cyclebackward = Cycle to previous model
keys-pi-app-model-select = Open model selector
keys-pi-app-tools-expand = Toggle tool output
keys-pi-app-thinking-toggle = Toggle thinking blocks
keys-pi-app-session-togglenamedfilter = Toggle named session filter
keys-pi-app-editor-external = Open external editor
keys-pi-app-message-copy = Copy selection or last assistant message
keys-pi-app-message-followup = Queue follow-up message
keys-pi-app-message-dequeue = Restore queued messages
keys-pi-app-clipboard-pasteimage = Paste files on macOS, images, or text from clipboard
keys-pi-app-session-new = Start a new session
keys-pi-app-session-tree = Open session tree
keys-pi-app-session-fork = Fork current session
keys-pi-app-session-resume = Resume a session
keys-pi-app-tree-foldorup = Fold tree branch or move up
keys-pi-app-tree-unfoldordown = Unfold tree branch or move down
keys-pi-app-tree-editlabel = Edit tree label
keys-pi-app-tree-togglelabeltimestamp = Toggle tree label timestamps
keys-pi-app-session-togglepath = Toggle session path display
keys-pi-app-session-togglesort = Toggle session sort mode
keys-pi-app-session-rename = Rename session
keys-pi-app-session-delete = Delete session
keys-pi-app-session-deletenoninvasive = Delete session when query is empty
keys-pi-app-models-save = Save model selection
keys-pi-app-models-enableall = Enable all models
keys-pi-app-models-clearall = Clear all models
keys-pi-app-models-toggleprovider = Toggle all models for provider
keys-pi-app-models-reorderup = Move model up in order
keys-pi-app-models-reorderdown = Move model down in order
keys-pi-app-tree-filter-default = Tree · default view
keys-pi-app-tree-filter-notools = Tree · hide tool results
keys-pi-app-tree-filter-useronly = Tree · user messages only
keys-pi-app-tree-filter-labeledonly = Tree · labeled entries only
keys-pi-app-tree-filter-all = Tree · show all entries
keys-pi-app-tree-filter-cycleforward = Tree · cycle forward
keys-pi-app-tree-filter-cyclebackward = Tree · cycle backward
scope-count = Selected · { $count }
scope-help = Models cycle in selection order. Applying reloads this session.
scope-once = This session only
scope-save = Save as default
scope-clear = Clear selection
scope-offline = Unavailable entries · { $count }. Clear or select all to replace the list.
scope-override = The launch options set a model list. Other sessions still use that list first.
scope-unavailable = No models are available. Check Models and accounts.
trust-project = Project folder
trust-default = No saved decision. Pi will use its default policy.
trust-allowed = Trusted · { $path }
trust-denied = Untrusted · { $path }
trust-about = Trust lets Pi load project settings, install packages and run project extensions.
trust-saved = Saved. Reload the session to apply.
trust-allow = Trust this project
trust-parent = Trust parent folder
trust-deny = Do not trust this project
trust-inherit = Clear this project's decision
trust-applies = Applies to
trust-parent-note = This trusts the parent and its subfolders without overrides, allowing project extensions to run there. This project will inherit that decision.
trust-deny-note = Pi will ignore project resources that require trust after reload.
trust-reset-note = The parent decision or Pi default will apply and may allow project extensions to run.
trust-invalid = Cannot determine trust. Check the folder and saved decisions.
import-choose = Choose JSONL file
import-destination = Save location
import-file = Session file
import-help = Opens in a new tab and keeps this session. Check the file source and project folder.
import-info = Messages · { $count } · Session ID { $id }
import-invalid = This is not a supported Pi JSONL session or its records are incomplete.
import-missing = The original folder is unavailable. The session will open in this project. Original folder · { $path }
import-name-conflict = Too many matching files. Rename the file before importing.
import-open = Import and open
import-read-error = Cannot read the session file. Check its path and permissions.
import-size = Choose a local JSONL file up to 128 MiB.
share-session = Current session
share-select = Choose where to share
share-radius = Upload the current branch to Radius, visible to your organization.
share-gist = Upload the entire session with branches as a secret GitHub Gist. Anyone with the link can view it.
share-private = The transcript contains your messages, replies and tool results, which may include file contents and private information.
share-review = Review sharing
share-now = Upload and share
share-result = Share link created
share-failed = Could not share. Check the destination account and network.
share-login-github = GitHub Gist requires a signed-in GitHub CLI.
share-login-radius = Sign in to Radius in Models and accounts first.
bug-description = Description
bug-long = Shorten the description and try again.
bug-none = No transcript
bug-none-note = Excludes messages, tool output and raw errors. Your description is kept as written.
bug-privacy = Includes the Pi version, system, model, selected settings and error statistics for the current branch.
bug-receiver = Pi developers · radius.pi.dev · private
bug-result = Report submitted. Your report ID is below.
bug-save-now = Save ZIP file
bug-saved = Report saved locally without uploading to the developers
bug-send-now = Submit report
bug-session = Attach current branch
bug-summary = Attach model summary
bug-summary-note = Summarizing sends the conversation to the current model provider and may incur charges, even for local ZIP export.
bug-target = Report destination
bug-upload = Send to Pi…
bug-zip = Export locally…
slash-reload = Reload Pi sessions and resources in this project
slash-clear-queue = Clear queue
slash-next-model = Cycle to the next model
slash-next-thinking = Cycle to the next thinking level
slash-bash = Run a command in the project after confirmation
slash-command = <command>
slash-quit = Close this session
terminal-only = /{ $name } requires the Pi terminal
terminal-guide = Type /{ $name } in the terminal for this session. Exit Pi to return here.
terminal-in-use = This session is open in the Pi terminal. Exit Pi to return here
pi-reconnecting = Reconnecting to Pi…
pi-stop-failed = Could not confirm that Pi stopped. Check the old process before reloading.
terminal-mcp = View MCP status or manage servers in the Pi terminal
terminal-mcp-status = Show connections
terminal-unavailable = Use an idle, saved session without a session selector or output mode in the launch options.
terminal-open-failed = Pi terminal could not start or exited with an error. Check the installation and project folder.
thinking-unavailable = This model does not offer { $level }. Choose an available thinking level.
chat-export-confirm = Export this session to HTML and replace any existing file
chat-bash-wait = Enter a complete command while the session is idle
chat-bash-context = Run this command and include the result in the model context?
chat-bash-local = Run this command and exclude its result from the model context?
chat-command-confirm = Proceed
chat-command-changed = Session changed. Nothing was run
chat-bash-private = bash · Excluded from context
chat-bash-running = Running command
chat-wait-retry = Waiting to retry
chat-unknown-ui = The { $name } interaction requires the Pi terminal.
chat-follow-up = Follow-up
chat-follow-placeholder = Send after the current task…
chat-queue-now = Steer
chat-queue-next = Queue
chat-queue-tip = Switch delivery or use the shortcut to queue a follow-up
queue-count = Steering { $steer } · Follow-ups { $follow }
queue-empty = Queue is empty
queue-removed = Removed from the queue · { $count }
queue-unsent = Removed from the queue
slash-source-extension = extension
slash-source-prompt = prompt
slash-source-skill = skill
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [instructions]
slash-arguments-provider = [provider]
slash-arguments-name = <name>
slash-compact = Summarize earlier history to free up context
slash-tree = Browse the session tree and move to another point
slash-fork = Fork a new session from one of your messages (opens the tree)
slash-clone = Copy this session into a new one
slash-model = Switch the model
slash-login = Log pi in to a model provider
slash-logout = Log pi out of a model provider
slash-new = Start a new session
slash-name = Rename this session
slash-session = Show session info, usage and cost
slash-copy = Copy the last answer
slash-export = Export the session to HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = Type your answer. Enter sends it, Esc cancels.
dialog-yes = Yes
dialog-no = No
dialog-answer-below = Answer in the message field below
dialog-empty-answer = (empty answer)
dialog-cancelled = Cancelled
dialog-closed = No longer waiting for an answer
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = choose
dialog-key-answer = answer
dialog-key-send = send
dialog-key-cancel = cancel
dialog-or-type = or type the number or your own answer below
dialog-pi-is-asking = pi is asking
dialog-pi-asked = pi asked

## Chat: the full output of a command

log-output = Output
log-arguments = Arguments
log-extension = Extension details
log-extension-limit = Too many extension items or invalid keys. Some items are hidden.
log-details = Details
log-exit = Exit code { $code }
log-cancelled = Cancelled
log-done = Completed
log-failed = Failed
log-untrusted-path = Only local temporary logs created by Pi open automatically.
log-skipped-bytes = Showing the latest output. Skipped { $count } bytes at the beginning.
log-lines = { $count ->
    [one] { $count } line
   *[other] { $count } lines
}
log-loading = Loading the full log…
log-file-gone = The full log is gone ({ $error }); this is what pi reported.
log-showing-the-end = Showing the last 16 MB; { $megabytes } MB more are in the log file.
log-live = Live: the newest output (pi sends up to 2,000 lines or 50 KB). The full log opens here when the command ends.
log-cut-and-gone = pi cut this output, and its full log file is gone.
log-no-output-yet = No output yet…
log-no-output = No output.
log-copy-the-log = Copy the log
log-open-in-editor = Open in editor
log-close = Close

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = file not found
link-file-not-found-long = { $file } doesn't exist.
link-unreadable = can't be read
link-unreadable-long = { $file } can't be read: { $error }.
link-not-a-session = not a pi session
link-not-a-session-long = { $file } isn't a pi session file.

## Plugins

plugin-show = Show
plugin-hide = Hide
plugin-cancel = Cancel
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = submit
plugin-key-next = next
plugin-key-cancel = cancel
plugin-key-move = move
plugin-key-toggle = toggle
plugin-key-pick = pick
# Under a field for a secret such as an API key.
plugin-secret-note = Goes to the plugin, not to the model or the chat
plugin-next = Next
plugin-back = Back
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = Playing in a newer message
plugin-release-keyboard = Esc to release the keyboard
plugin-click-to-play = Click to play
plugin-starting = Starting { $title }…
plugin-type-your-answer = Type your answer
plugin-other = Other
plugin-already-loaded = Plugin { $id } is already loaded; skipped the copy in { $folder }.
plugin-not-loaded = Plugins not loaded: { $errors }
plugin-input = Input
plugin-secret-placeholder = Paste or type the value
plugin-submit = Submit
plugin-unavailable = Plugin "{ $name }" is unavailable: { $error }
plugin-no-messages = Plugin "{ $name }" does not accept messages: { $error }
plugin-could-not-start = Could not start plugin "{ $name }": { $error }
plugin-stopped = Plugin "{ $name }" stopped with an error. { $details }

## Search in sessions

search-placeholder = Search sessions…
search-match-case = Match case
search-match-whole-words = Match whole words
search-use-regular-expression = Use regular expression
search-invalid-regular-expression = Invalid regular expression: { $error }
search-about = Searches what you wrote and what pi answered, in the sessions of every project in the sidebar. Tool output isn't searched.
search-no-matches = No matches
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = { $matches ->
    [one] { $shown } match
   *[other] { $shown } matches
} in { $sessions ->
    [one] { $sessions } session
   *[other] { $sessions } sessions
}
# { $found } is the text above.
search-found-truncated = { $found }. Stopped at { $limit }: narrow the search to see the rest
search-matches = { $matches ->
    [one] { $shown } match
   *[other] { $shown } matches
}
search-searching = Searching
search-more-lines = More lines match in this session; open it to see them.
# The title of the search.
search-title = Search sessions
search-close-search = Close search
search-regex-too-big = the regular expression is too big
search-untitled-session = Untitled session

## The Changes panel

changes-modified = Modified
changes-added = Added
changes-deleted = Deleted
changes-renamed = Renamed
changes-untracked = Untracked
changes-renamed-from = Renamed from { $path }
# Above the list: "3 files  +12 −4".
changes-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
changes-more-lines = { $count ->
    [one] { $count } more line not shown
   *[other] { $count } more lines not shown
}
changes-binary-file = Binary file
changes-no-text-changes = No text changes
changes-no-session = Open a session to see its project's changes.
changes-reading-git-diff = Reading git diff…
changes-not-a-repository = This project is not a git repository.
changes-git-diff-failed = git diff failed: { $error }
changes-none = No changes against HEAD.
changes-title = Working tree against HEAD
changes-refresh = Refresh
changes-could-not-run-git = could not run git: { $error }
changes-git-exited-with = git exited with { $status }

## The Files panel

files-reveal-in-finder = Reveal in Finder
files-show-in-file-manager = Show in File Manager
files-no-session = Open a session to see its project's files.
files-could-not-read = Could not read the folder: { $error }
files-empty = This folder is empty.
files-refresh = Refresh
files-open-in-editor = Open in editor
files-add-to-message = Add to message
files-copy-relative-path = Copy relative path

## Settings

settings-no-such-theme = No theme "{ $name }" in the themes folder; following the system appearance.
settings-could-not-save = could not save: { $error }
settings-not-an-object = the file must contain one JSON object
settings-theme-file-empty = "themes" has no themes
settings-theme-needs-background = needs a "background" color (or "style": {"{"}"editor.background"{"}"})
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = "{ $text }" does not fit { $setting }.
settings-theme-not-loaded = Theme not loaded: { $error }
settings-width-standard = Standard
settings-width-wide = Wide
settings-width-full = Full
settings-new-theme = New theme
settings-could-not-create-a-theme = Could not create a theme: { $error }
settings-open-the-themes-folder = Open the themes folder
# The buttons around a text size.
settings-smaller = Smaller
settings-larger = Larger
settings-title = Settings
settings-about = Saved in { $file }. The file is the source of truth: edit it by hand or let an agent change it, and the app applies it on save.
settings-open-settings-json = Open settings.json
settings-file-unreadable = settings.json could not be read, the previous settings stay in effect: { $error }
settings-model-providers = Model providers
settings-language = Language
settings-language-about = The language of the interface. System follows the languages of your device. What pi and the model write stays as it is.
# The first choice of the language: follow the system.
settings-language-system = System
settings-your-languages = Your languages
settings-your-languages-about = Fluent files in { $folder }. A file named after a new language, such as de.ftl, adds it; one named after a language above changes its texts. Edits apply on save.
settings-new-language = New language
settings-could-not-create-a-language = Could not create a language file: { $error }
settings-open-the-languages-folder = Open the languages folder
settings-appearance = Appearance
settings-theme-palette = Theme palette
settings-theme-palette-about = Built-in colors for the interface and code.
settings-theme-mode = Theme mode
settings-mode-system = System
settings-mode-light = Light
settings-mode-dark = Dark
settings-theme-mode-about = System follows your device’s light or dark appearance.
settings-your-themes = Your themes
settings-your-themes-about = JSON files in { $folder }. Six colors are enough; Zed themes work too. Edits apply on save.
settings-chat-width = Chat width
settings-chat-width-about = Messages and the message field are at most { $width } px wide. Another width can be set in settings.json.
settings-chat-width-full-about = Messages and the message field use the whole width of the window.
settings-fonts = Fonts
settings-interface-font = Interface font
settings-interface-font-about = Font family of the whole interface. ".SystemUIFont" is the system font.
settings-message-size = Message size
settings-message-size-about = Text size of your messages and the agent's answers.
settings-code-font = Code font
settings-code-font-about = Font family of code blocks, tool output and inline code.
settings-code-size = Code size
settings-code-size-about = Text size of code blocks and tool output.

## Settings: logging pi in to a model provider

login-filter-placeholder = Find a provider…
login-pi-is-not-ready-yet = pi is not ready yet.
login-your-answer = Your answer
login-could-not-start-pi = Could not start pi: { $error }
login-done = pi can use { $provider } now.
login-done-reloaded = pi can use { $provider } now. Open sessions were reloaded.
login-done-reload-later = pi can use { $provider } now. Reload sessions (⌘⇧R) when the work is done, so they use it too.
login-could-not-answer-pi = Could not answer pi: { $error }
login-logged-out = Logged out of { $provider }. Open sessions keep using it until they reload (⌘⇧R).
login-about = Log pi in to a provider with an account or an API key, like /login in pi's terminal. pi does the sign-in and keeps the credentials in { $file }; the app never reads them.
login-asking-pi-about-providers = Asking pi about providers
login-could-not-list-providers = Could not list providers: { $error }
# How a provider that is ready got its credentials.
login-how-account = account
login-how-api-key = API key
login-how-stored = stored credentials
login-how-environment = environment or models.json
login-no-provider-yet = pi has no provider set up yet.
login-ready = Connected
# Before the row of provider buttons.
login-log-in-to = Add account
login-more-providers = Show { $count } more
login-fewer-providers = Show fewer
login-confirm-logout = Sign out of { $provider }?
login-no-provider-matches = No provider matches. pi lists the ones it can log in to.
login-logging-in-to = Logging in to { $provider }
login-logged-in-to = Logged in to { $provider }
login-cancelled = Login to { $provider } cancelled
login-did-not-finish = Login to { $provider } did not finish
login-open-in-the-browser = Open in the browser
login-log-out = Log out
login-send = Send
login-use-an-api-key-instead = Use an API key instead
login-cancel = Cancel
login-close = Close
login-could-not-run-pi = could not run pi: { $error }
login-no-provider-list = pi did not list its providers
login-refresh = Refresh
login-no-stored-account = No stored sign-in. Check your environment or models.json.
login-models-unavailable = Some model statuses are unavailable. Refresh or sign in directly.
login-logout-failed = pi auth logout failed

## pi's version, and updates of pi and its extensions

piup-not-tested-chip = pi { $version } · not tested yet
piup-not-tested-tooltip = This app was tested with pi up to { $major }.{ $minor }.x. It should work; check for app updates.
piup-works = Pi can be updated without changing extensions
piup-not-tested = This release is newer than the tested range through { $major }.{ $minor }.x
piup-too-new = This app supports pi { $major }.x. Update iqpi first, or wait for a version that supports pi { $latest }.
piup-title = Pi update
piup-fallback = pi.dev is unavailable. Version checked against the official Pi package on npm.
piup-show-new = View { $count } new display options
piup-from-schema = From installed Pi { $version }. Reload to apply.
pi-cfg-conflict = The format of { $field } changed. The original value was kept. Open the configuration to review it.
piup-local-only = Watching local version changes
piup-local-check = Check local version
piup-done-pending = { $label } updated. Busy sessions switch when finished. Unsaved sessions keep the old version.
chat-unknown-command = /{ $name } isn't loaded. Try /reload or /terminal. To send it as text, add a few words before it.
piup-local-change = { $name } changed from { $from } to { $to }
piup-ahead = Installed version is ahead of the stable release { $version }
piup-offline-mode = Pi is offline. Online checks are paused
piup-details = Version details
piup-fold = Hide details
piup-manual = Manual checks
piup-frequency = Checks at launch and every 6 hours. You decide when to install
piup-now = Checked just now
piup-minutes = Last check { $minutes } min ago
piup-retry-later = Will check again later. Installation needs your approval.
piup-remind-on = Reminders on
piup-remind-off = Reminders off
piup-environment = Automatic online checks are disabled by this Pi setup
piup-pending = Sessions on the previous version · { $count }
piup-pending-help = Busy sessions switch when finished. Unsaved sessions stay on the previous version.
piup-compat-check = Interface changes detected
piup-new-count = New items detected · { $count }
piup-runtime = Session · Pi { $version } · { $count } dynamic commands
piup-runtime-unknown = Session · Pi { $version } · Commands unavailable
piup-local-docs = Installed Pi · { $rpc } RPC commands · { $ui } extension UI methods · { $terminal } terminal commands · { $fields } settings
piup-no-docs = This installation has no complete local reference. Showing runtime status only.
piup-new = Added in the installed version · { $names }
piup-missing = Missing from the installed reference · { $names }
piup-sync-help = Reload sessions to refresh models, skills and commands. New interfaces and controls require app support.
piup-models = Model catalog
piup-model-refresh = Update models
piup-model-refreshing = Updating model catalog
piup-changelog = Changelog
piup-terminal = Open Pi terminal
piup-current = Pi is up to date
piup-manual-hint = Only Pi will be updated. Extensions stay unchanged.
piup-no-curl = Cannot check Pi updates without curl
piup-network-error = Could not reach Pi. Check your connection and retry.
piup-offline = Pi is offline. Online checks are unavailable.
piup-invalid-response = Invalid Pi release information. Update skipped.
piup-release-changed = The Pi installation or release changed. Check again.
piup-verify-failed = Expected { $expected }, found { $actual }. Check the Pi path.
piup-verify-unreadable = Could not verify the Pi version. Check the installation and try again.
piup-command-failed = Pi update failed or timed out. Check network access and installation permissions.
pi-cfg-invalid-number = Invalid number for { $field }. Previous value restored.
piup-update-pi = Update Pi
piup-updating-pi-to = Updating pi to { $latest }
piup-check-for-app-updates = Check for app updates
piup-updating-package = Updating { $package }
piup-update = Update
piup-extension-updates = Extension updates
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = { $label } updated
piup-done-reloaded = { $label } updated. Idle sessions reloaded.
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = { $label } updated. Reload busy sessions once their work finishes.
piup-failed = { $label } failed: { $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count ->
    [one] { $count } extension
   *[other] { $count } extensions
}
piup-update-all = Update all { $count }
piup-updating-extensions = { $count ->
    [one] Updating { $count } extension
   *[other] Updating { $count } extensions
}

## Running pi

pi-not-found = pi was not found. Install pi or set its path in PI_EXECUTABLE.
pi-version-unreadable = Could not read the version of { $program }: { $details }
pi-too-old = Installed pi { $version } ({ $program }) is too old: this app needs pi { $needed } or newer. Update pi, then reopen the app.
pi-too-new = Installed pi { $version } ({ $program }) is a new major version: this app supports pi { $major }.x. Check for app updates.
# A setup names a pi that is not there.
pi-no-such-file = there is no such file
pi-could-not-run-pi = could not run pi: { $error }
pi-update-failed = pi update failed
pi-unexpected-output = unexpected output `{ $output }`
pi-exited-with = exited with { $status }
pi-timed-out = timed out and could not be stopped: { $error }
pi-no-answer = no answer within { $seconds } s
pi-exited-before-rename = pi exited before renaming the session
pi-rename-failed = rename failed
pi-process-stopped = the process has stopped
pi-process-no-input = the process does not accept input

## Updating the app

update-not-in-dev-build = updates work in the installed app, not in a development build
update-download-gone = the downloaded update is gone; it will be downloaded again
update-could-not-restart = could not restart to update: { $error }
update-app-not-found = could not find the app to relaunch: { $error }
update-could-not-relaunch = could not relaunch: { $error }; open the app again
update-unexpected-answer = unexpected answer from GitHub: { $error }
update-could-not-run-curl = could not run curl: { $error }
update-github-did-not-answer = GitHub did not answer: { $error }
update-no-home = no home directory
update-no-app-inside = the download has no app inside
update-wrong-app = the download is not iqpi { $version } ({ $identifier } { $found })
update-cannot-write-move = could not write next to the app in { $folder } ({ $error }); move the app to a folder you can write to
update-app-does-not-run = the download has no working app: { $error }
update-wrong-version = the download is not iqpi { $version } ({ $found })
update-cannot-write = could not write next to the app in { $folder } ({ $error })
update-could-not-replace = could not replace the app: { $error }
update-could-not-install = could not install the update: { $error }
update-app-has-no-name = the app has no name
update-missing-key = the download has no { $key }

## Deleting a session file

trash-failed = the file could not be moved to the Trash
trash-failed-recycle-bin = the file could not be moved to the Recycle Bin
trash-no-tool = no trash tool found (install gio, kioclient or trash-cli)

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month ->
    [1] Jan
    [2] Feb
    [3] Mar
    [4] Apr
    [5] May
    [6] Jun
    [7] Jul
    [8] Aug
    [9] Sep
    [10] Oct
    [11] Nov
   *[12] Dec
}
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { $day } { month-short } { $time }
time-other-year = { $day } { month-short } { $year } { $time }
time-full = { $day } { month-short } { $year }, { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = now
age-minutes = { $count }m
age-hours = { $count }h
age-days = { $count }d
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } ms
duration-s = { $seconds } s
duration-m-s = { $minutes } m { $seconds } s
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = under a minute
until-minutes = { $minutes } min
until-hours = { $hours } hr { $minutes } min
until-days = { $days } d { $hours } h
# The limits of a subscription plan.
limit-weekly = weekly limit
limit-daily = daily limit
limit-hours = { $hours }-hour limit
limit-minutes = { $minutes }-minute limit

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" must be a list of setups.
setups-no-name = Setup { $number } in "pi_setups" has no "name" and was left out.
setups-duplicate = There are two setups named "{ $name }"; the second was left out.
setups-project-twice = { $project } is listed in the setups "{ $first }" and "{ $second }"; it runs on "{ $first }".
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = The pi setup changed for { $projects }. Reload its sessions (⌘⇧R) when pi is done, so they use it.
# The section of Settings.
setups-title = Launch profiles
setups-about = A setup says how pi runs for its projects: which pi, and which agent folder with its own accounts, settings and extensions. A project that is in no setup runs on the default pi. Variables and arguments for pi are set in settings.json.
# The pi found on the system, with its own agent folder.
setups-default = Default
# The menu of a project in the sidebar.
setups-menu-title = Run this project on
setups-manage = Manage setups…
setups-new = New setup
# The name a new setup gets.
setups-new-name = Setup { $number }
setups-remove = Remove setup
setups-field-name = Name
setups-field-agent-dir = Agent folder
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = The pi found on the system
setups-projects = { $count ->
    [one] { $count } project
   *[other] { $count } projects
}
# A setup also sets environment variables and arguments in settings.json.
setups-extras = Variables: { $variables }, arguments: { $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = Accounts of

# Wallpaper
wallpaper-title = Wallpaper
wallpaper-mode = Backdrop mode
wallpaper-mode-about = Switch between theme, translucent wallpaper, or pure black (keeps your library).
wallpaper-mode-normal = Theme
wallpaper-mode-wallpaper = Wallpaper
wallpaper-mode-black = Solid black
wallpaper-sources = Wallpaper library
wallpaper-sources-about = Link local folders or images directly without copying files (PNG, JPG, WebP).
wallpaper-connect-folder = Link folder
wallpaper-add-image = Add image
wallpaper-refresh = Refresh
wallpaper-next = Next
wallpaper-folder-missing = Folder unavailable
wallpaper-folder-count = { $count } images
wallpaper-disconnect = Unlink
wallpaper-fit = Display fit
wallpaper-fit-about = How the wallpaper fills the window.
wallpaper-fit-cover = Cover
wallpaper-fit-contain = Contain
wallpaper-fit-stretch = Stretch
wallpaper-glass-transparency = Glass transparency
wallpaper-glass-transparency-about = Move right to reveal more wallpaper. Even at the highest setting, text keeps its contrast.
wallpaper-glass-blur = Blur strength
wallpaper-glass-blur-about = At 0% the wallpaper stays sharp. Move right to soften the details under the glass.
wallpaper-glass-reset = Reset glass
wallpaper-glass-reset-about = Reset transparency and blur to 50% and keep the backdrop dimming level.
wallpaper-dim = Default dimming
wallpaper-dim-about = Wallpapers without a custom setting use this value, from 0% (original) to 95% (darkest)
wallpaper-dim-image = Custom dimming
wallpaper-dim-current = Save dimming for { $name } or turn it off to follow the default
wallpaper-dim-uniform = Use for all
wallpaper-dim-uniform-about = Use the default on every wallpaper until you turn this off
wallpaper-dim-locked = Turn off “Use for all” to adjust this wallpaper
wallpaper-dim-using-default = Default { $percent }%
wallpaper-rotation = Auto rotation
wallpaper-rotation-about = Automatically cycle through your wallpaper library while open.
wallpaper-on = On
wallpaper-off = Off
wallpaper-minutes = { $count } min
wallpaper-accent = Accent color
wallpaper-accent-about = Extract a matching accent color from the active wallpaper.
wallpaper-accent-wallpaper = From wallpaper
wallpaper-accent-theme = From theme
wallpaper-empty = No wallpapers linked yet. Click "Link folder" or "Add image" to start without copying files.
wallpaper-library-count = { $count } wallpapers
wallpaper-prev-page = Prev
wallpaper-next-page = Next
wallpaper-active-badge = Active
wallpaper-too-many-folders = At most { $max } folders can be linked at once.
wallpaper-file-too-large = Image exceeds the 16 MB limit.
wallpaper-unreadable = Could not read “{ $name }”. Choose another image.
wallpaper-pixel-limit = Resolution too high. Choose a smaller image.
wallpaper-invalid-source = Select a readable folder or a PNG, JPEG or WebP image up to 16 MB
wallpaper-too-many-images = You can add up to { $max } images
wallpaper-preview = Dimming { $percent }%
wallpaper-scanning = Reading images…

# Collapsible settings sections
settings-sec-wallpaper = Wallpaper
settings-sec-pi-engine = Pi engine
settings-sec-pi-plugins = Pi extensions
settings-sec-models = Models & accounts
settings-sec-appearance = Appearance
settings-sec-language = Language & more

# Pi engine settings & plugin manager
pi-scope-terminal = Terminal Pi
pi-cfg-no-path = Could not locate the Pi configuration folder.
pi-cfg-locked = Pi settings are in use. Please try again shortly.
pi-cfg-open-json = Open JSON
pi-cfg-sync-to-terminal = Sync to Terminal Pi
pi-cfg-sync-profile = Sync to { $name }
pi-cfg-synced = Synced Pi preferences to { $target }.
pi-cfg-reload-sessions = Reload sessions
pi-cfg-target-path = { $path } · Reload sessions to apply changes

pi-sub-model = Model & Thinking
pi-sub-tools = Tools & Interaction
pi-sub-sessions = Sessions & Compaction
pi-sub-terminal = Terminal & Display
pi-sub-network = Network & Retries
pi-sub-shell = Shell & Updates
pi-sub-extras = More options
pi-extra-auto = Auto
pi-extra-default = Default
pi-extra-notice = Show cache warming costs
pi-extra-tree = Terminal tree filter
pi-extra-tree-tools = Hide tools
pi-extra-tree-user = My messages
pi-extra-tree-label = Labeled
pi-extra-shrink = Clear empty rows when content shrinks
pi-extra-links = Terminal hyperlinks
pi-extra-color = Terminal true color
pi-extra-protocol = Terminal image protocol
pi-extra-indent = Terminal code indent in spaces
pi-extra-models = Models for cycling, comma-separated
pi-extra-budget = Thinking budget · { $level } (tokens)
pi-extra-theme = Terminal theme
pi-extra-images = Image width in terminal cells
pi-extra-scroll = Fullscreen scroll lines (1–100)
pi-extra-timeout = Provider timeout (ms)
pi-extra-retries = Provider retries
pi-extra-delay = Maximum provider retry delay (ms)

pi-opt-streaming = Streaming
pi-opt-idle = Idle
pi-opt-one-at-a-time = One at a time
pi-opt-all = All at once
pi-opt-ask = Ask
pi-opt-always = Always
pi-opt-never = Never
pi-opt-header-only = Header only

pi-s-default-provider = Default provider
pi-s-default-provider-desc = Startup AI provider name (leave blank for automatic).
pi-s-default-model = Default model
pi-s-default-model-desc = Startup model ID (leave blank for automatic).
pi-s-thinking-level = Default thinking level
pi-s-thinking-level-desc = Reasoning depth for new Pi sessions.
pi-s-hide-thinking = Hide thinking block
pi-s-hide-thinking-desc = Hide model reasoning blocks in transcripts.
pi-s-cache-warming = Prompt cache warming
pi-s-cache-warming-desc = Keep eligible prompt caches warm during runs or idle gaps.
pi-s-notice-cache-misses = Cache-miss notices
pi-s-notice-cache-misses-desc = Warn when a response re-bills prompt cache.
pi-s-notice-compaction = Compaction cost notices
pi-s-notice-compaction-desc = Show cost of context compactions and summaries.
pi-s-notice-reasoning-drops = Reasoning drop notices
pi-s-notice-reasoning-drops-desc = Warn when a provider drops reasoning items.

pi-s-default-tools = Enabled built-in tools
pi-s-default-tools-desc = Toggle which built-in tools Pi loads at startup (defaultTools).
pi-s-steering-mode = Steering queue mode
pi-s-steering-mode-desc = How queued mid-run messages are delivered.
pi-s-followup-mode = Follow-up queue mode
pi-s-followup-mode-desc = How queued follow-up messages are delivered.
pi-s-project-trust = Default project trust
pi-s-project-trust-desc = Trust policy for project-local .pi configurations.
pi-s-double-esc = Double-Esc action
pi-s-double-esc-desc = Action on double Escape in terminal Pi.
pi-s-codemode-mode = CodeMode presentation
pi-s-codemode-mode-desc = How codemode exposes tools (on / only).
pi-s-codemode-budget = CodeMode inline budget
pi-s-codemode-budget-desc = Token budget for inline tool declarations (0 = default).

pi-s-compaction-enabled = Auto compaction
pi-s-compaction-enabled-desc = Automatically summarize older context near window limit.
pi-s-compaction-reserve = Compaction reserve tokens
pi-s-compaction-reserve-desc = Free context tokens below which compaction triggers.
pi-s-compaction-keep = Keep recent tokens
pi-s-compaction-keep-desc = Recent tokens retained verbatim during compaction.
pi-s-branch-reserve = Branch summary reserve
pi-s-branch-reserve-desc = Tokens reserved when summarizing branch history.
pi-s-branch-skip = Skip branch summary prompt
pi-s-branch-skip-desc = Skip asking before summarizing branches.
pi-s-share-dest = Session share target
pi-s-share-dest-desc = Destination used by /share (auto / gist / radius).
pi-s-session-dir = Custom session directory
pi-s-session-dir-desc = Override where Pi stores session files.
pi-s-external-editor = External editor
pi-s-external-editor-desc = Command used by terminal Pi external-editor shortcut.

pi-s-tui-mode = Terminal UI mode
pi-s-tui-mode-desc = Fullscreen or regular terminal scrolling mode.
pi-s-quiet-startup = Quiet startup
pi-s-quiet-startup-desc = Hide startup banner and loaded resource listing in terminal Pi.
pi-s-hw-cursor = Hardware cursor
pi-s-hw-cursor-desc = Use native terminal cursor for IME compatibility.
pi-s-fs-copy = Copy on select (fullscreen)
pi-s-fs-copy-desc = Automatically copy selected text in fullscreen terminal Pi.
pi-s-fs-scrollbar = Fullscreen scrollbar
pi-s-fs-scrollbar-desc = Scrollbar visibility in fullscreen terminal Pi.
pi-s-fs-exit = Fullscreen exit output
pi-s-fs-exit-desc = Print full transcript or resume hint on terminal exit.
pi-s-autocomplete-max = Autocomplete max visible
pi-s-autocomplete-max-desc = Max visible completion entries (3–20).
pi-s-editor-pad-x = Editor horizontal padding
pi-s-editor-pad-x-desc = Terminal editor side padding in cells (0–3).
pi-s-output-pad = Transcript output padding
pi-s-output-pad-desc = Horizontal transcript padding in terminal Pi (0 or 1).
pi-s-term-images = Terminal inline images
pi-s-term-images-desc = Display inline images in supported terminals.
pi-s-term-progress = Terminal tab progress
pi-s-term-progress-desc = Show OSC 9;4 progress in terminal tab bar.
pi-s-img-autoresize = Auto-resize images
pi-s-img-autoresize-desc = Resize images to at most 2000×2000 before sending to models.
pi-s-img-block = Block sending images
pi-s-img-block-desc = Prevent images from being sent to models.
pi-s-mermaid = Mermaid diagram rendering
pi-s-mermaid-desc = Render Mermaid diagrams off, on final, or streaming.

pi-s-transport = Provider transport
pi-s-transport-desc = Preferred network transport (auto / SSE / WebSocket).
pi-s-http-proxy = HTTP / HTTPS proxy
pi-s-http-proxy-desc = Proxy URL for Pi-managed HTTP requests.
pi-s-http-timeout = HTTP idle timeout (ms)
pi-s-http-timeout-desc = Header/body idle timeout in milliseconds (0 disables).
pi-s-ws-timeout = WebSocket timeout (ms)
pi-s-ws-timeout-desc = WebSocket connection timeout in milliseconds.
pi-s-retry-enabled = Automatic retries
pi-s-retry-enabled-desc = Retry transient provider failures automatically.
pi-s-retry-max = Max retries
pi-s-retry-max-desc = Maximum automatic retry attempts (default 3).
pi-s-retry-base = Retry base delay (ms)
pi-s-retry-base-desc = Initial exponential backoff delay (default 2000).
pi-s-retry-cap = Retry max delay (ms)
pi-s-retry-cap-desc = Maximum retry backoff cap (default 60000).

pi-s-shell-path = Custom shell path
pi-s-shell-path-desc = Override shell executable used by Pi bash tool.
pi-s-shell-prefix = Shell command prefix
pi-s-shell-prefix-desc = Prefix prepended to every shell command.
pi-s-skill-commands = Skill slash commands
pi-s-skill-commands-desc = Register skills as /skill:name slash commands.
pi-s-collapse-changelog = Collapse changelog
pi-s-collapse-changelog-desc = Condense update changelogs to one line per package.
pi-s-warn-anthropic = Anthropic extra usage warning
pi-s-warn-anthropic-desc = Warn when subscription auth may incur extra usage.

pi-ext-builtins-title = Official Pi Built-in Extensions
pi-ext-mcp-desc = Built-in MCP server integration and tool bridging.
pi-ext-codemode-desc = Batch tool execution via scriptable codemode.
pi-ext-tool-search-desc = On-demand dynamic tool discovery.
pi-ext-llama-desc = Local llama.cpp model runner integration.

pi-pkg-installed-title = Installed Pi Packages ({ $count })
pi-pkg-installed-count = { $count } installed
pi-pkg-update-all = Update all
pi-pkg-config = Select package resources
pi-pkg-configuring = Selecting resources in the Pi terminal. Refreshing when it closes.
pi-pkg-configured = Configuration refreshed. Reload sessions to apply the resource selection.
pi-pkg-none-installed = No external Pi packages installed in this scope yet.
pi-pkg-filtered-note = Uses custom resource filters in settings.json
pi-pkg-uninstall = Uninstall
pi-pkg-install = Install
pi-pkg-pick-local = Local folder
pi-pkg-install-placeholder = npm:pi-web-access, git:github.com/user/repo, or local path
pi-pkg-empty-source = Enter a package name, git URL, or local path first.
pi-pkg-invalid-source = Invalid package source. Check the package name, repository or path.
pi-pkg-command-failed = Pi could not complete the package operation. Check the source, network and folder permissions.
pi-pkg-installing = Installing { $source }…
pi-pkg-installed = Installed { $source }
pi-pkg-removing = Uninstalling { $source }…
pi-pkg-removed = Cleanly uninstalled { $source }
pi-pkg-updating = Updating installed Pi packages…
pi-pkg-updated = All installed Pi packages are up to date.

pi-pkg-gallery-title = Official Pi Package Gallery (npm keywords:pi-package)
pi-pkg-search-placeholder = Search official Pi plugins (e.g. web, mcp, subagent, memory)…
pi-pkg-search = Search
pi-pkg-searching = Searching official Pi package registry…
pi-pkg-gallery-hint = Search or click a tag above to browse official Pi packages and install/uninstall cleanly in one click.
pi-pkg-tag-popular = Popular
pi-pkg-tag-web = Web Search
pi-pkg-tag-subagent = Subagents
pi-pkg-tag-memory = Memory

hub-update-available = iqpi { $version } is available. Update in Settings → Kernel & Shell.
hub-restart-drafts-question = Restart to update iqpi?
update-check-app = Check shell updates
update-checking = Checking for iqpi updates…
update-download-now = Update iqpi
update-available = iqpi { $version } is available on GitHub Releases.
update-portable-hint = Portable updates replace iqpi.exe in place and keep your data folder.
update-checksum-missing = SHA256SUMS.txt does not list { $asset }
update-checksum-mismatch = checksum mismatch for { $asset }
update-source-repo = Update source: GitHub · { $repo }
update-mirror-title = Shell update mirror
update-mirror-about = Optional HTTPS mirror prefix for GitHub downloads (e.g. https://ghfast.top). Checksums are still verified directly.
update-mirror-clear = Clear
update-mirror-https-only = Mirror URL must start with https://
tray-show = Show iqpi
tray-hide = Hide to tray
tray-quit = Quit iqpi
settings-tray-group = System tray
settings-tray-icon = Taskbar tray icon
settings-tray-icon-about = Show the gold-leaf iqpi icon in the Windows notification area.
settings-close-to-tray = Close to tray
settings-close-to-tray-about = Hide the window to the tray instead of quitting when clicking close.
settings-performance-group = Memory & Performance
settings-idle-hibernate = Hibernate idle sessions
settings-idle-hibernate-about = Release background Pi processes after inactivity; switching back reconnects automatically.
settings-hibernate-off = Off
settings-hibernate-minutes = { $minutes } min
chat-export-formats = Export supports .html/.htm or .jsonl files (or run /export jsonl to choose a file).
chat-exported = Exported session branch to { $path }
cmd-changelog = Pi changelog
changelog-unavailable = No changelog file found for the current Pi installation.
changelog-open-file = Open file
pi-res-scope-global = Global
pi-res-scope-project = Project overrides
pi-res-search-placeholder = Filter extensions, skills, prompts, themes…
pi-res-loading = Loading package resources…
pi-res-empty = No matching package resources found.
pi-res-ext = Ext
pi-res-skill = Skill
pi-res-prompt = Prompt
pi-res-theme = Theme
settings-sec-mcp = MCP Servers
slash-mcp = Manage MCP servers
mcp-about = Configure global and project MCP servers, exposures, and OAuth sign-in without a terminal.
mcp-refresh = Check status
mcp-add = Add server
mcp-empty = No MCP servers configured yet.
mcp-scope-global = Global
mcp-scope-project = Project
mcp-scope-override = Project override
mcp-status-connected = Connected ({ $count } tools)
mcp-status-auth = Sign in required
mcp-status-unprobed = Not checked
mcp-login = Sign in
mcp-logout = Sign out
mcp-remove = Remove server
mcp-exposure = Exposure:
mcp-name = Name
mcp-command = Command
mcp-args = Arguments
mcp-bearer-env = Bearer env var
mcp-desc = Description
mcp-desc-placeholder = Optional short summary shown in system prompt
mcp-save = Save
mcp-saved = Saved MCP server { $name }
mcp-updated = Updated MCP server { $name }
mcp-removed = Removed MCP server { $name }
mcp-logged-in = Signed in to MCP server { $name }
mcp-logged-out = Signed out of MCP server { $name }
mcp-auth-failed = MCP authentication command failed.
mcp-invalid-name = Server name must use 1–64 letters, digits, '-' or '_'.
mcp-invalid-transport = Provide a command or an http:// / https:// URL.

login-auth-reason = Status detail: { $reason }
models-invalid-id = Provider ID must use 1–128 non-whitespace characters and not start with '-'.
models-invalid-url = Base URL must start with http:// or https:// without whitespace.
models-invalid-api = Select an API protocol.
models-invalid-number = Context window and max tokens must be positive integers.
models-name-placeholder = Display name (optional)
models-saved = Saved custom provider { $id }
models-removed = Removed custom provider { $id }
models-custom-title = Custom Providers & Endpoints (models.json)
models-custom-about = Configure OpenAI-compatible, Anthropic, Gemini, vLLM, or Ollama endpoints in models.json.
models-open-file = Open models.json
models-add-provider = Add provider
models-field-id = Provider ID
models-field-name = Display name
models-field-api = API protocol
models-field-base-url = Base URL
models-field-api-key = API key or $ENV_VAR
models-field-models = Model IDs (comma-separated)
models-field-context = Context window
models-field-max-tokens = Max tokens
models-flag-reasoning = Reasoning
models-flag-image = Image input
models-flag-auth-header = Send Bearer authHeader
models-custom-empty = No custom providers in models.json yet.
slash-llama = Manage local llama.cpp models
llama-invalid-url = Router URL must start with http:// or https:// without whitespace.
llama-connect-error = Could not reach llama.cpp router at { $url }.
llama-invalid-repo = Enter an owner/repo[:quant] GGUF identifier without whitespace.
llama-loaded = Loaded { $id }
llama-unloaded = Unloaded { $id }
llama-download-started = Requested download for { $repo }
llama-title = Local Models (llama.cpp Router)
llama-about = Load, unload, and download GGUF models on your local llama.cpp router (/llama).
llama-open = Open router
llama-collapse = Hide
llama-loading = Querying llama.cpp router…
llama-empty = No GGUF models found on this router yet.
llama-load = Load
llama-unload = Unload
llama-download = Download
llama-gated = Gated
setups-field-tools = Allowed tools (--tools)
setups-field-exclude-tools = Excluded tools (--exclude-tools)
setups-field-append-prompt = Appended system prompt (--append-system-prompt)
setups-append-prompt-placeholder = Optional extra instructions appended to system prompt
pi-res-context-title = Loaded Context Files (AGENTS.md / CLAUDE.md)
pi-res-context-global = Global
pi-res-context-project = Project
assistant-voice-custom = Custom
assistant-prompt-placeholder = Enter extra system prompt appended to new or reloaded sessions…
assistant-prompt-save = Save
assistant-prompt-reload = Apply & reload sessions
assistant-prompt-open-agents = Global AGENTS.md
assistant-prompt-per-setup = Per-setup overrides
close-tray-prompt-title = Close window or minimize to tray?
close-tray-prompt-about = Choose whether to keep iqpi running in the Windows system tray or quit completely. You can change this default in Settings.
close-tray-hide = Minimize to tray
close-tray-always-hide = Always minimize to tray
close-tray-quit = Quit completely
settings-close-behavior = Close button behavior
settings-close-behavior-about = Ask, minimize to the Windows tray, or quit completely when closing the window.
settings-close-ask = Ask every time
settings-close-tray = Hide to tray
settings-close-quit = Quit directly
settings-wake-hotkey = Wake / toggle window hotkey
settings-wake-hotkey-about = Global Windows shortcut to bring up or hide the window from anywhere (e.g. F3, Ctrl+X, Alt+Space).
settings-hotkey-record = Record
settings-hotkey-recording = Press shortcut… (Esc cancels)
settings-hotkey-clear = Clear
settings-hotkey-active = Active global hotkey: { $key }
settings-hotkey-conflict = Windows could not register { $key }; another app may be using it.
settings-hotkey-need-modifier = Include Ctrl, Alt, or Win with regular keys (F1–F24 work standalone).
settings-hotkey-invalid = Unsupported shortcut format. Try e.g. F3, Ctrl+X, or Alt+Space.

media-loading = Loading image…
media-load-failed = Could not load image: { $error }
media-retry = Retry
media-open-browser = Open in Browser
media-copy-image = Copy Image
media-save-image = Save As…
media-reveal-file = Show in Folder
media-fit = Fit
media-zoom-in = Zoom In
media-zoom-out = Zoom Out
media-prev = Previous Image
media-next = Next Image

menu-open-link = Open Link
menu-copy-link = Copy Link Address
menu-reveal-in-folder = Show in Folder

toast-copied = Copied to clipboard
toast-link-copied = Link copied
toast-image-copied = Image copied to clipboard
toast-image-saved = Image saved
toast-image-copy-failed = Failed to copy image: { $error }
toast-image-save-failed = Failed to save image: { $error }
toast-link-not-found = Target not found: { $target }
code-lines = { $count } lines
code-preview = Preview
code-wrap = Wrap
code-scroll = Scroll
code-collapse = Collapse
code-expand = Expand
code-expand-more = Show all { $count } lines
code-save = Save as
table-copy-md = Copy Markdown
table-copy-tsv = Copy TSV
chat-regenerate = Regenerate response
chat-jump-bottom = Jump to latest
mention-scanning = Scanning workspace files…
mention-empty = No matching workspace files
mention-insert = Insert file path
snippets-title = Prompt Snippets
snippets-add = New Snippet
snippets-empty = No saved snippets yet
snippets-name-placeholder = Snippet title…
snippets-body-placeholder = Prompt text to insert…
snippets-save = Save
snippets-delete = Delete snippet
toast-preview-opened = Preview opened in browser
toast-file-saved = Saved to file
toast-file-save-failed = Failed to save file: { $error }
toast-snippet-saved = Snippet saved
toast-snippet-deleted = Snippet removed
tray-new-chat = New Chat
tray-settings = Settings
notify-done-title = Task completed
notify-done-body = { $title } is ready for review.
notify-failed-title = Task ended with error
notify-failed-body = { $title } stopped because of an error.
notify-waiting-title = Input needed
notify-waiting-body = { $title } is waiting for your confirmation.
settings-bg-notify = Background task notifications
settings-bg-notify-about = Show Windows tray notifications and flash the taskbar when a background task finishes or needs approval.
settings-autostart = Launch at Windows startup
settings-autostart-about = Start iqpi automatically minimized to the tray when you sign in to Windows.
settings-autostart-portable-only = Only available when running from an installed portable location
toast-autostart-enabled = Enabled Windows startup launch
toast-autostart-disabled = Disabled Windows startup launch
toast-autostart-failed = Could not update startup setting: { $error }
settings-wechat-auto-connect = Keep WeChat connected with iqpi
settings-wechat-auto-connect-about = Auto-clean stale locks on launch, prevent idle hibernation while bridged, auto-reconnect on crash, and disconnect cleanly on quit.
hub-wechat-reconnecting = WeChat bridge session exited unexpectedly; reconnecting...
hub-wechat-taking-over = Moving WeChat bridge from the previous tab to this session...
weixin-mirror-title = WeChat Mirror
weixin-badge-online = WeChat online
weixin-badge-login = WeChat login
weixin-badge-starting = WeChat starting
weixin-badge-stopped = WeChat stopped
weixin-status-running = Bridge daemon running
weixin-status-running-pid = Bridge daemon running (PID { $pid })
weixin-status-waiting-login = Waiting for WeChat login
weixin-status-starting = Bridge daemon starting
weixin-status-stopped = Bridge daemon stopped
weixin-mirror-subtitle = Read-only live mirror of pi-weixin-bridge
weixin-mirror-synced-at = Synced { $time }
weixin-mirror-truncated = Showing the latest 64 MiB of this session; older messages are hidden.
weixin-empty-running = Waiting for new WeChat messages…
weixin-empty-stopped = The bridge daemon is stopped. Start it to mirror new messages.
weixin-empty-login = Scan the QR code in the bridge terminal or log to finish logging in.
weixin-action-start = Start
weixin-action-stop = Stop
weixin-action-restart = Restart
weixin-action-log = Log
weixin-action-new-session = New chat
weixin-action-new-session-tip = Clear current WeChat context and start fresh without old images
weixin-action-open-live = Open live session
weixin-toast-new-session = Started a new WeChat session
weixin-toast-model-switched = Switched WeChat model to { $model }
weixin-toast-thinking-switched = WeChat thinking level set to { $level }
weixin-toast-started = WeChat bridge started
weixin-toast-stopped = WeChat bridge stopped
weixin-toast-restarted = WeChat bridge restarted
weixin-toast-failed = WeChat bridge action failed: { $error }
weixin-locked-session = This WeChat bridge tab cannot start a new session, fork, clone, rename, or open a terminal.
weixin-direct-connected = WeChat Direct Link
weixin-direct-placeholder = Message your assistant (shared live with WeChat)…
weixin-sync-phone-on = Sync to WeChat: On
weixin-sync-phone-off = Sync to WeChat: Off
weixin-sync-phone-tip = Toggle syncing assistant replies from PC to your phone WeChat
weixin-badge-busy = WeChat busy
weixin-live-sending = Sending to WeChat bridge…
weixin-live-preparing = Preparing context…
weixin-live-thinking = Thinking…
weixin-live-streaming = Replying…
weixin-live-retrying = Retrying request…
weixin-live-processing = Processing…
weixin-live-tool = Running tool: { $tool }
weixin-live-image-sent = [Image sent]
weixin-toast-sent-failed = Send failed: { $error }
weixin-images-too-many = Too many images attached (max { $max })
weixin-payload-too-large = Message payload exceeds { $limit } MiB limit
weixin-toast-not-ready = WeChat direct link unavailable; start or update pi-weixin-bridge
weixin-toast-aborted = Sent stop signal to WeChat bridge
weixin-mirror-readonly-hint = Start bridge service to chat directly from PC and WeChat
settings-weixin-sync-phone = Sync PC replies to phone WeChat
settings-weixin-sync-phone-about = When enabled, assistant replies in the PC WeChat tab also push to phone WeChat while keeping PC prompts in the shared session; when disabled, they stay locally in the shared session.
settings-weixin-bridge = WeChat bridge daemon
settings-weixin-bridge-mode = Bridge lifecycle
settings-weixin-bridge-mode-about = Choose whether pi-weixin-bridge runs independently or starts and stops with iqpi.
settings-weixin-mode-independent = Independent
settings-weixin-mode-follow = Follow iqpi

chat-export-markdown = Save answer as Markdown
chat-retry-turn = Retry
chat-process-thoughts = Thinking
chat-process-subagents = { $count } sub-agents
chat-status-subagent = Sub-agent { $tool } is working
tool-copied = Copied
tool-copy-command = Copy command
tool-copy-output = Copy output
tool-copy-result = Copy result
tool-diff-omitted = … { $count } more lines
tool-tokens = { $tokens } tokens
dialog-status-pending = Waiting for you
dialog-status-answered = Answered
dialog-status-cancelled = Cancelled
dialog-status-closed = Closed
callout-note = Note
callout-tip = Tip
callout-important = Important
callout-warning = Warning
callout-caution = Caution
md-details = Details
md-copy-latex = Copy LaTeX
toast-latex-copied = LaTeX copied
find-placeholder = Find in this chat…
find-no-matches = No matches
find-prev = Previous match
find-next = Next match
find-close = Close find
chat-milestone-label = Progress update
chat-milestone-expand = Show more
chat-milestone-collapse = Show less
activity-tool-read = Reading files…
activity-tool-edit = Editing files…
activity-tool-command = Running command…
activity-tool-search = Searching…
activity-tool-web = Browsing web…
activity-tool-subagent = Running subagent…
activity-tool-mcp = Calling external service…
activity-tool-generic = Running tool…
weixin-live-details-open = Details
weixin-live-details-close = Hide
weixin-live-raw-tool = Tool: { $tool }
