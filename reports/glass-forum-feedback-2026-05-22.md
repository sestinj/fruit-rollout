# Cursor Glass / Agents Window — Forum feedback digest

**Source:** [forum.cursor.com search: glass](https://forum.cursor.com/search?q=glass) (Discourse API `search.json`, first results page).  
**Captured:** 2026-05-22.  
**Scope note:** The query matches the word “glass” in posts — including `Layout: glass` in diagnostics — so results mix **Agents Window / Glass UI** feedback with unrelated bugs that only mention the layout string.

**Quant snapshot (first search page):** 50 distinct topics; **23** tagged `agents-window`. Forum indicates **50+** total hits (`more_full_page_results: true`). Engagement on this page is concentrated in a few threads (e.g. “Set editor as default window” **21** posts; “Auto/Composer 2.5…” **22** posts; “Broken git changes in 3.4.x” **11** posts).

---

## Executive summary

Users are pushing hard on **discoverability and control of the new layout** (default to classic editor, visible settings vs command palette), **Git/source control behavior inside Glass** (confirmed cwd/git-dir issues; Windows-specific SCM pain), **reliability** (renderer crashes, workspace dropping to none, chat UI vs transcript), **cloud agent parity** between desktop Glass and the web (terminal transport, file browser for self-hosted workers), and **plan/build workflow gaps** in Glass vs the classic IDE. Staff replies often acknowledge **known bugs** and workarounds (open Editor window for full settings, use browser for some cloud sessions). Sentiment skews **frustrated** on regressions and layout lock-in, with **positive** notes where support explains Agents Window intent quickly.

---

## Themes (with topic counts on this page, quotes, signals)

### 1. Layout, defaults, and VS Code parity (feature requests + pain)

| Metric | Value |
|--------|--------|
| **Topics (this page, representative)** | 2 strongly on-point (`Set editor as default window` — 21 posts; `Cursor 3 on Windows often reopens in Glass/Agents mode…` — 1 post); broader “missing options” thread tied to Glass |

**Quotes**

- User (feature request excerpt): *“Expected behavior: On launch, open the classic editor by default (not Glass / Agents-only UI). Provide visible settings (not only command palette) for: Default interface: Editor vs Agents / Glass…”* — [Cursor 3 on Windows often reopens in Glass/Agents mode…](https://forum.cursor.com/t/cursor-3-on-windows-often-reopens-in-glass-agents-mode-instead-of-the-classic-editor-agent-left-code-center-files-right-recovery-requires-file-open-editor-window-and-command-palette-commands-not-shown-in-cursor-settings-general-please-add-visible-la/161019)
- Support (clarifying product intent): *“Your version info shows Layout: glass, which means you're currently in the Agents Window, Cursor 3's new agent-focused interface. This is intentionally simplified and doesn't support VS…”* — [Just starting with Cursor and missing so many options](https://forum.cursor.com/t/just-starting-with-cursor-and-missing-so-many-options/161257)
- Support (settings confusion): *“In your screenshot, you've opened the wrong Settings window. Those are the glass/Agents window settings, so the option you need won't be there. Do this: Cmd+Shift+P then Open Editor Window…”* — [Unable to resolve your shell environment…](https://forum.cursor.com/t/unable-to-resolve-your-shell-environment-in-a-reasonable-time-please-review-your-shell-configuration-and-restart/161024)

**Actionable:** Ship or surface **first-class “default surface: Editor vs Agents”** in visible settings; reduce **dead-ends** where Glass settings look like the full IDE; document **recovery path** without palette archaeology.

---

### 2. Git / SCM inside Glass (bugs, high severity)

| Metric | Value |
|--------|--------|
| **Topics (explicit Glass/Agents SCM cluster on this page)** | 4 direct (`Git actions - Agents window`; `Agents Window: GitProvider spawns git without CWD…`; `Cursor stopped recognising git…`; `Broken git changes in 3.4.x` with staff citing **Glass SCM provider** on Windows) |

**Quotes**

- Staff (confirmed root cause): *“This is a confirmed bug. The Glass layout's git integration spawns certain commands without properly setting the working directory, which is why git can't find the repo even though VS…”* — [Agents Window: GitProvider spawns git without CWD…](https://forum.cursor.com/t/agents-window-gitprovider-spawns-git-without-cwd-or-git-dir-for-some-workspaces-causing-warning-not-a-git-repository-and-an-empty-scm-panel-7-of-10-sister-clones/160679)
- Staff (Windows path): *“That points to a Windows-specific path in the Glass SCM provider, not auth or a specific workspace.”* — [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777)
- User frustration (workflow): *“Am I the only one that cannot stand the git actions inside the Agents window? Adding a message to the thread to tell the agent to do something with git is so slow…”* — [Git actions - Agents window](https://forum.cursor.com/t/git-actions-agents-window/160366)
- Staff (commit flow gap): *“We're looking into a direct non-agent commit flow, but we don't have an exact ETA for when it'll ship in the Glass UI yet.”* — same thread

**Actionable:** Prioritize **CWD / `--git-dir` correctness** for all Glass-spawned git; **non-agent commit UI** parity with editor SCM; communicate **workaround** (use editor SCM) until fixed.

---

### 3. Stability: crashes, workspace loss, timeouts (bugs)

| Metric | Value |
|--------|--------|
| **Topics (sample cluster)** | Glass renderer OOM/tooltip loop; workspace folders → none + dropped messages; agent execution timeout pattern; constant reload due to timeouts |

**Quotes**

- Staff (renderer crash): *“This is a known bug with the Glass mode agent window. The crash pattern you're seeing (the Tooltip render cycle leading to renderer OOM, code 5) matches an issue our team is aware of…”* — [Glass mode agent window crashes renderer process with Tooltip infinite render loop](https://forum.cursor.com/t/glass-mode-agent-window-crashes-renderer-process-with-tooltip-infinite-render-loop-v3-5-17/161174)
- Staff (workspace/chat symptoms): *“These are known bugs that our team is actively working on… on-disk transcript surviving… confirms the issue is in the UI rendering layer, not the agent process itself.”* — [Glass 3.4.17 — “Workspace folders changed to none” + agent chat messages dropping…](https://forum.cursor.com/t/glass-3-4-17-workspace-folders-changed-to-none-agent-chat-messages-dropping-mid-session-macos-apple-silicon/161190)
- Staff (trust + timeout): *“This looks like a known pattern on the Glass layout. If the workspace isn't trusted, cursor-agent-exec won't activate and you'll only see a timeout with no trust prompt.”* — [Cursor agent execution timeout (“deadline_exceeded”)…](https://forum.cursor.com/t/cursor-agent-execution-timeout-deadline-exceeded-on-v3-4-20-macbook/161124)
- User: *“I constantly have to reload the agents window because I get ‘Agent Execution Timed Out’. The reload closes all termina…”* — [Constant Agent Time Out and need to Reload Window](https://forum.cursor.com/t/constant-agent-time-out-and-need-to-reload-window/160863)

**Actionable:** **Trust prompt surfacing** when agent exec cannot start; continue **UI layer fixes** for transcript vs chat mismatch; **tooltip/render loop** hardening.

---

### 4. Cloud agents in desktop Glass (parity + reliability)

| Metric | Value |
|--------|--------|
| **Topics (cluster)** | 5 on this page (terminal spinner vs web; self-hosted files message; repeated setup failures; new chat/GitHub app error; wrong model badge) |

**Quotes**

- Staff (terminal): *“This is a known bug in the desktop client (Glass). The transport for the cloud agent tmux/WebSocket terminal can silently fail in the Electron window, even though it works in the browser.”* — [Terminal for cloud agents not loading in Agents window…](https://forum.cursor.com/t/terminal-for-cloud-agents-not-loading-in-agents-window-but-is-loading-on-https-cursor-com-agents/160952)
- Staff (model display): *“Glass has a hydration gap for the model badge, so it can show the wrong variant for agents launched externally.”* — [Cloud agent/dashboard wrong model](https://forum.cursor.com/t/cloud-agent-dashboard-wrong-model/160846)

**Actionable:** Treat **Electron transport** for cloud terminal as a **P0 parity** item with web; fix **model badge hydration** to match billing/usage truth.

---

### 5. Plan mode / Build / context (feature requests + bugs)

| Metric | Value |
|--------|--------|
| **Topics (cluster)** | Plan “build in new agent”; skipping questions; Build button context; plan file write failures; overwrite dialog thread (plan iteration annoyance) |

**Quotes**

- Staff (feature gap): *“In the IDE, you can already build selected todos in a new agent via the markdown plan editor, but in the agents window Glass that option isn't available yet. We've logged a request…”* — [Sounds like the “Build” button isn't cleaning the context window](https://forum.cursor.com/t/sounds-like-the-build-button-isnt-cleaning-the-context-window/160849)
- User (plan mode bug excerpt): *“When in planning mode the agent keeps asking questions and silently skipping them. I have to tell it to ask again before they are rendered.”* — [Cursor Agent keeps skipping questions in plan mode](https://forum.cursor.com/t/cursor-agent-keeps-skipping-questions-in-plan-mode/161150)

**Actionable:** **Parity Glass vs IDE** for plan execution flows; audit **Build** semantics (context reset); fix **question rendering** race in plan mode.

---

### 6. Agents Window UX features (sidebar, projects, worktrees)

| Metric | Value |
|--------|--------|
| **Topics (cluster)** | Rename project (staff escalated to Glass team); custom grouping merged; worktree shortcut; quick Glass↔IDE switch; manual PR link |

**Quotes**

- Staff: *“I'll pass the request to rename the project name to the Glass team as a separate ticket… I can't share an ETA.”* — [feat(Agents Windows): support rename project name…](https://forum.cursor.com/t/feat-agents-windows-support-rename-project-name-like-codex-app-style/160595)
- User: *“When working in the glass/agents view, we have the files screen, but it is not enough many times, so we need a quick and easy way to just swap between Glass and IDE…”* — [Quick and easy switch between Glass and IDE in work trees](https://forum.cursor.com/t/quick-and-easy-switch-between-glass-and-ide-in-work-trees/160873)
- User: *“Currently, there is an unlink PR option in the Glass interface. unfortunately, there isn't complementary link PR command.”* — [Manually PR linking](https://forum.cursor.com/t/manually-pr-linking/160920)

**Actionable:** **Project/workspace identity** controls in sidebar; **one-click** Glass↔editor; **symmetric PR link/unlink** in Glass.

---

### 7. Performance and “stuck” agent UX

| Metric | Value |
|--------|--------|
| **Topics (cluster)** | Slow chat switching (~20s); hangs at “Explored 2 searches”; Composer “only thinking”; remote extension host memory growth |

**Quote**

- User excerpt: *“Cursor UI is slow when switching between chats. It takes roughly 20 seconds to switch between chats.”* — [Cursor UI slow when opening an existing chat](https://forum.cursor.com/t/cursor-ui-slow-when-opening-an-existing-chat/161183)

**Actionable:** Profile **chat switching** in Glass; investigate **stuck exploration** states; long-session **memory** on remote/MCP tool churn.

---

## User sentiment (qualitative)

| Sentiment | Evidence |
|-----------|----------|
| **Frustrated / blocked** | Git broken in Glass, forced Glass on launch, timeouts without trust UI, cloud terminal not loading despite web working |
| **Confused** | Two settings worlds (Glass vs editor); “missing” VS Code features explained as intentional simplification |
| **Reassured** when staff confirm known issues with internal tracking and workarounds | Tooltip crash, workspace-none thread, cloud terminal thread |
| **Positive** | “Cursor support is quick!” when confusion resolved — [Just starting with Cursor…](https://forum.cursor.com/t/just-starting-with-cursor-and-missing-so-many-options/161257) |

---

## Slack delivery status

**Not posted:** Slack API returned `account_inactive` when listing channels; posting to `general` failed with “channel could not be found.” Reactivate or reconnect the Cursor Slack app and grant a channel the bot can access, then re-run delivery.

---

## Method

- `curl -A "Mozilla/5.0" https://forum.cursor.com/search.json?q=glass`
- Manual clustering of titles, tags (`agents-window`, `cloud-agents`, `plan-mode`, etc.), staff blurbs, and excerpts.
