# Cursor Glass / Agents Window — Forum feedback digest

**Source:** [forum.cursor.com search: glass](https://forum.cursor.com/search?q=glass) (50+ topics, sorted by latest post as of fetch on 2026-05-19).  
**Note:** Slack delivery for this automation run failed (Slack workspace integration inactive / channel not accessible). This file is the canonical report.

---

## Executive summary

Recent forum traffic clusters around **Glass as the default Agents-first layout**: users hit **discoverability and control** problems (startup layout, settings vs command palette), **Git/SCM regressions** (missing `cwd` / empty repo detection in Glass), **Remote SSH gaps** (terminal, diff, connection stability vs classic editor), and **reliability** (cloud agent terminal transport in Electron, duplicated responses, subagent preview races). Staff replies often label issues as **known bugs or known gaps** with workarounds (toggle layout, open in editor, `cursor . --classic`). Sentiment skews **frustrated** where users compare to VS Code or lose hours to silent failures.

---

## Themes (with indicative thread counts and quotes)

Thread counts below are **distinct topics from the search results page** grouped by theme (not unique individuals; one user may open multiple threads).

### 1. Default layout and startup: Glass opens when users want the classic editor

**~4 topics** (e.g. Windows reopening in Glass/Agents, default editor window, “why change what worked”).

- *“On launch, open the classic editor by default (not Glass / Agents-only UI). Provide visible settings (not only command palette) for: Default interface: Editor vs Agents / Glass…”* — [Cursor 3 on Windows often reopens in Glass/Agents mode…](https://forum.cursor.com/t/cursor-3-on-windows-often-reopens-in-glass-agents-mode-instead-of-the-classic-editor-agent-left-code-center-files-right-recovery-requires-file-open-editor-window-and-command-palette-commands-not-shown-in-cursor-settings-general-please-add-visible-la/161019)
- *“The Open Agents Window on startup toggle doesn't cover every case where Glass forces it to open.”* — [Why do companies change things that work](https://forum.cursor.com/t/why-do-companies-change-things-that-work/160329/8)
- *“Launch from terminal: `cursor . --classic` … Or edit your…”* (Linux workaround cited in thread) — same topic

**Pain points:** Recovery paths hidden; expectation mismatch with VS Code-style layout controls.

---

### 2. Feature requests: parity, toggles, and workflow in Glass

**~6 topics.**

- *“Quick and easy way to just swap between Glass and IDE”* — [Quick and easy switch between Glass and IDE in work trees](https://forum.cursor.com/t/quick-and-easy-switch-between-glass-and-ide-in-work-trees/160873)
- *“There isn't a complementary link PR command”* (Glass has unlink PR) — context in search snippet tied to PR linking / Glass UI
- *“In the agents window Glass that option isn't available yet. We've logged a request to add this option in Glass”* (Build / todos → new agent) — [Build button isn’t cleaning the context window](https://forum.cursor.com/t/sounds-like-the-build-button-isnt-cleaning-the-context-window/160849/4)
- *“There isn't a full commit history view in the Agents Window Glass yet. It's a known gap.”* — [How can I view my Git repository history…](https://forum.cursor.com/t/how-can-i-view-my-git-repository-history-in-cursor-3s-agent-window/160277/5)
- *“No documented or supported way”* to keep conversation storage portable with path moves (`glass.localAgentProjects.v1` in state) — [Allow storing conversation history inside the project directory](https://forum.cursor.com/t/allow-storing-conversation-history-inside-the-project-directory/160515)

---

### 3. Bugs: Git / SCM in Glass (cwd, empty panel, org repos)

**~4 topics.**

- *“Glass layout's git integration spawns certain commands without properly setting the working directory”* — [Agents Window: GitProvider spawns git without CWD…](https://forum.cursor.com/t/agents-window-gitprovider-spawns-git-without-cwd-or-git-dir-for-some-workspaces-causing-warning-not-a-git-repository-and-an-empty-scm-panel-7-of-10-sister-clones/160679/9)
- *“Confirmed bug in the Glass layout's git integration”* — [Cursor stopped recognising git repositories…](https://forum.cursor.com/t/cursor-stopped-recognising-git-repositories-after-an-update/160726/6)
- *“`[GlassDiffService] getGitRoot returned empty` … `kind=notGitRepository`”* — [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777/10)

**Pain point:** Git works in classic layout but breaks or shows empty SCM in Glass for multi-root / org / sister clones.

---

### 4. Bugs / limitations: Remote SSH and Glass Agents window

**~4 topics.**

- *“Glass Agent Window doesn't yet have full parity… Terminal and Diff/Review”* unavailable over Remote SSH — [When connecting via SSH…](https://forum.cursor.com/t/when-connecting-via-ssh-using-agent-window-the-diff-and-terminal-functions-that-were-available-locally-are-unavailable/160667/5)
- *“Known gap… terminal and some features can be buggy. The classic view works fine”* — [SSH remote connection in agents window not working](https://forum.cursor.com/t/ssh-remote-connection-in-agents-window-not-working/160784/5)
- *“Same bug with Glass root + Remote-SSH”* — [macOS 26 Remote-SSH extension prompt loop…](https://forum.cursor.com/t/macos-26-remote-ssh-extension-prompt-loop-on-every-startup-anysphere-remote-ssh-installed-but-ms-vscode-remote-remote-ssh-id-checked/160607/10)
- *“Switch to the editor layout… Toggle Glass… SSH connections should work”* — [SSH connection cannot be open](https://forum.cursor.com/t/ssh-connection-cannot-be-open/160519/6)

---

### 5. Cloud agents + desktop Glass: terminal transport and self-hosted messaging

**~2 topics.**

- *“Known bug in the desktop client (Glass). The transport for the cloud agent tmux/WebSocket terminal can silently fail in the Electron window”* while browser works — [Terminal for cloud agents not loading in Agents window…](https://forum.cursor.com/t/terminal-for-cloud-agents-not-loading-in-agents-window-but-is-loading-on-https-cursor-com-agents/160952/5)
- *“Files are not available for self-hosted workers from the web”* in desktop Agents window — [Agents Window… self-hosted workers…](https://forum.cursor.com/t/agents-window-in-cursor-desktop-shows-files-are-not-available-for-self-hosted-workers-from-the-web/160955)

---

### 6. Reliability and UI bugs (agent session, files, skills, trust)

**~12 topics** (largest bucket).

- *“Duplicated responses”* — [Cursor Agent window sometimes returns duplicated responses](https://forum.cursor.com/t/cursor-agent-window-sometimes-returns-duplicated-responses/160910)
- *“Agent drops connection/fails while writing plan files”* — [160953](https://forum.cursor.com/t/agent-drops-connection-fails-while-writing-plan-files/160953)
- *“Opening files takes me to agent window with no file presented”* — [160783](https://forum.cursor.com/t/opening-files-takes-me-to-agent-window-with-no-file-presented/160783)
- *“Known bug with the slash menu in Glass… restart”* for skills/commands — [Skills not showing…](https://forum.cursor.com/t/skills-not-showing-does-anyone-else-having-to-keep-restarting-the-desktop-app-or-open-a-new-repo-to-get-their-skills-and-commands-to-show-i-often-just-get-the-inbuild-ones-until-i-do-this-and-its-pretty-annoying/160599/6)
- *“Folder fails to load, it silently shows as empty with no retry”* — [File viewer doesn’t show files…](https://forum.cursor.com/t/file-viewer-doesnt-show-files-sighs-around-agents-window/160389/6)
- *“Known issue… subagent preview opens before the child agent has time to register”* — [Cannot start sub agent](https://forum.cursor.com/t/cannot-start-sub-agent/160494/5)
- *“Glass silently blocks the agent from starting (unlike the classic…”* untrusted folder — [[Bug][Windows]… agent execution provider did not respond…](https://forum.cursor.com/t/bug-windows-3-30-30-the-agent-execution-provider-did-not-respond-in-time/160631/7)
- *“Remote extension host memory grows unboundedly… RPC reply handlers leak”* — [160881](https://forum.cursor.com/t/remote-extension-host-memory-grows-unboundedly-over-long-agent-chats-rpc-reply-handlers-leak/160881)
- *“Constant Agent Time Out and need to Reload Window”* — [160863](https://forum.cursor.com/t/constant-agent-time-out-and-need-to-reload-window/160863)
- *“Disabled team rules still loaded into context”* — [160899](https://forum.cursor.com/t/disabled-team-rules-still-loaded-into-context-and-reported-as-always-applied-workspace-rules/160899)
- *“McpProcess IPC crash loop… legacyMcpMode workaround”* / Dev Containers + Glass — [160598](https://forum.cursor.com/t/macos-26-mcpprocess-ipc-crash-loop-on-startup-agent-execution-fails-until-legacymcpmode-workaround-applied/160598/5)

---

### 7. Dashboard, usage, and model display (trust in what Glass shows)

**~3 topics.**

- *“AI Line Edits grid empty for months & Token usage logs stuck at 0”* — [Persistent Dashboard Issues…](https://forum.cursor.com/t/persistent-dashboard-issues-ai-line-edits-grid-empty-for-months-token-usage-logs-stuck-at-0/160978)
- *“Glass has a hydration gap for the model badge, so it can show the wrong variant”* — [Cloud agent/dashboard wrong model](https://forum.cursor.com/t/cloud-agent-dashboard-wrong-model/160846/5)
- Context limit / Opus display mismatches (multiple threads in search results with `Layout: glass` in diagnostics)

---

### 8. User sentiment (qualitative)

- **Frustration / change fatigue:** threads explicitly push back on default Glass and hidden recovery (*“Why do companies change things that work”*, Windows reopen thread).
- **Resignation when workarounds exist:** staff and users point to **Toggle Glass**, **Open in Editor**, **`cursor . --classic`**, clearing `globalStorage` — signals product is usable but **migration cost** is on users.
- **Trust erosion** when UI is silent (*empty file tree*, *wrong model badge*, *dashboard zeros*) vs loud errors.

---

## Actionable insights (for product / eng)

1. **Make layout choice obvious and dependable:** Surface “default to editor vs agents” in visible settings; fix cases where startup toggles do not prevent Glass from opening; document recovery (single help surface, not scattered forum replies).
2. **Treat Glass Git as a first-class integration:** Audit all `git` spawn sites for correct `cwd` / `--git-dir`; add telemetry for `getGitRoot` empty; prioritize org/multi-root scenarios called out in logs.
3. **Remote SSH parity roadmap (communicated):** Terminal + diff/review gaps drive repeated threads; until fixed, **in-product** warning when opening Agents over SSH could reduce surprise.
4. **Electron vs web parity for cloud agents:** Cloud terminal transport failures that work in browser undermine confidence; align or degrade gracefully with explicit error state (not infinite spinner).
5. **Reduce silent failure modes:** File tree load errors, untrusted-folder agent block in Glass, subagent race — prefer visible errors and retry.
6. **Hydration / dashboard correctness:** Model badge and usage dashboards should match runner state; empty analytics for months damages credibility for billing-related views.
7. **Workflow gaps as prioritized FRs:** Glass↔IDE switch, PR link symmetry, build-from-plan in Glass, portable conversation storage — each has clear user-authored requests.

---

## Method limitations

- Counts are **topic counts from one search results page**, not deduplicated users or votes.
- Snippets are abbreviated; full thread nuance may differ.
- Slack relay was **not completed** due to integration status.
