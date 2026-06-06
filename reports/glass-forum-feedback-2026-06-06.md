# Cursor Glass — Forum Feedback Report

**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass)  
**Report date:** June 6, 2026  
**Scope:** 500 search hits; **179 Glass/Agents Window-specific topics** (title or excerpt explicitly mentions Glass/Agents Window)

---

## Executive Summary

Glass (the Agents Window layout) is generating sustained, high-volume forum activity. The dominant themes are **remote development gaps** (WSL, SSH, Dev Containers), **forced adoption friction** (users cannot easily default to the classic Editor), **Git/SCM/worktree regressions**, and **UI stability issues** in multi-window and streaming chat. Staff frequently acknowledge these as known limitations with workarounds (`cursor --classic`, Open Editor Window), but users report the workarounds are inconsistent or insufficient.

**Overall sentiment:** Mixed-to-negative among power users. Remote/container developers and Editor-first users are the most frustrated. Some users praise the agent-centric workflow but want parity fixes before fully switching.

---

## Theme Breakdown

### 1. Remote / WSL / SSH / Dev Containers
**~21 topics · ~15+ unique reporters on top threads · highest-engagement blocker**

| Signal | Count |
|--------|-------|
| Glass-specific topics | 21 |
| Top thread participants | 15 users ([Dev container remotes](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214)) |
| Top thread views | 811 |

**Pain points:**
- Dev Containers install loop — extension prompt repeats endlessly in Glass
- WSL Agents Window fails with `wsl.exe terminated with exit code: 1`
- SSH remote: branch selector frozen, file tree doesn't refresh, MCP config resolves on wrong host after IDE ↔ Agents switch

**Quotes:**
> "I get 'Extension Dev Containers is required to open the remote window' but after reloading I still get the same error." — **@keith-bcr** ([thread](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214))

> "It's so disappointing Windows+WSL is clearly not a priority. I would love to use this new setup." — **@mwjt42** ([thread](https://forum.cursor.com/t/agents-window-still-fails-on-wsl/160388))

> "Agents Window (Glass) doesn't correctly resolve the MCP config for remote workspaces yet (WSL and SSH)." — **@deanrie** (staff, [thread](https://forum.cursor.com/t/mcp-breaks-after-switching-between-cursor-ide-and-agents-window-on-the-same-wsl-remote-workspace/162587))

**Actionable:** Dev Container support is the #1 remote blocker. Fix is promised in 3.7 for install loop; broader remote parity (MCP routing, branch picker, file tree refresh) still open.

---

### 2. Forced Glass / Can't Default to Editor
**~10+ dedicated threads · 34-post megathread · strong negative sentiment**

| Signal | Count |
|--------|-------|
| [Set editor as default window](https://forum.cursor.com/t/set-editor-as-default-window/159979) | 34 posts, 1,726 views |
| [How can I turn off agents window](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666) | 18 posts, 1,027 views |
| [Trapped in Cursor Agents Window?](https://forum.cursor.com/t/trapped-in-cursor-agents-window/157432) | 10 posts |

**Pain points:**
- `cursor .` opens Agents Window instead of Editor
- `--classic` and `cursor editor` don't reliably bypass Glass routing
- Closing Agents Window first auto-closes Editor window
- High CPU/memory when Agents Window is active

**Quotes:**
> "+1 same problem here, idk how I can get Editor as default startup window. Cursor always start Agents but I dont want this." — **@ericgaebel**

> "Nobody wants agent mode, stop forcing it on us… For those suffering here is a hack: Start cursor with `cursor . --classic`" — **@RelevantUsername**

> "I finally turned off Agents Window, and then Cursor's CPU consumption dropped significantly! … the way to disable/turnoff a feature is really not obvious! Also the performance penalty is too high." — **@Ron_Yan**

> "Agreed, it's annoying our devs too… We're fixing it." — **@deanrie** (staff, on `--classic` CLI routing)

**Actionable:** Add a visible "Default to Editor" setting. Make CLI folder opens respect `--classic`. Document window-close ordering behavior.

---

### 3. Git / SCM / Worktrees / Branch Management
**~33 topics · blocks daily git workflows**

| Signal | Count |
|--------|-------|
| Glass-specific git topics | 33 |
| [GitProvider CWD bug](https://forum.cursor.com/t/agents-window-gitprovider-spawns-git-without-cwd-or-git-dir-for-some-workspaces-causing-warning-not-a-git-repository-and-an-empty-scm-panel-7-of-10-sister-clones/160679) | 4 participants, 7/10 clones broken |
| [No /apply-worktree](https://forum.cursor.com/t/no-apply-worktree-in-new-agent-window/158490) | 9 posts |

**Pain points:**
- SCM panel empty / "Initialize Repository" on valid repos (Windows Glass SCM provider)
- Branch switcher stuck on "Loading branches…" over SSH
- No `/apply-worktree` in Agents Window — catch-22 for worktree workflow
- "Remove from Sidebar" removes all worktrees for a repo, not just selected entry

**Quotes:**
> "For 7 of 10 byte-identical sister clones… Cursor's GitProvider spawns the git binary without a CWD inside the repo." — **@Kevin_Pohlmeier**

> "The Agent Window doesn't currently have an /apply-worktree equivalent… catch-22 with the suggestion I made on your other thread." — **@deanrie** (staff)

> "In the Glass sidebar, Remove from Sidebar removes all worktrees and branches linked to the same repo, not just the selected entry." — **@deanrie** (staff)

**Actionable:** GitProvider CWD fix is confirmed in progress. Prioritize `/apply-worktree` parity and branch picker on remote hosts.

---

### 4. Multi-Window UI & Layout Jank
**~25 topics · active reports from @OmryA and others**

**Pain points:**
- Split/multi-window: right panel collapses/reopens on every focus change
- Pinned skill buttons disappear on defocus, shifting layout
- Chat doesn't stick to bottom during streaming (terminal/code blocks expand)
- Multiple concurrent sessions cause lag and timeout errors

**Quotes:**
> "Every focus change re-lays-out the whole multi-window panel… which is disorienting." — **@OmryA** ([thread](https://forum.cursor.com/t/multi-window-split-agent-right-side-panel-closes-reopens-on-window-focus-change-causing-constant-re-layout/162434))

> "When I start to open 2/3/4 sessions, it becomes very slow, start throwing error 'agent does not response in time…'" — **@Duc_Trung_Mai** ([thread](https://forum.cursor.com/t/agent-window-is-so-laggy-when-having-multiple-sessions-running/158418))

> "The chat can lose its 'stick to bottom' lock when a terminal or code block expands… new output lands below the fold." — **@mohitjain** (staff, acknowledged active work)

**Actionable:** Side-panel visibility should be stable across split tiles. Cap or optimize concurrent session rendering. Chat auto-scroll fix is in progress but not complete.

---

### 5. Agent Execution & Stability
**~31 topics · crashes, timeouts, data loss fears**

**Pain points:**
- Agent execution timeouts (especially Nightly Glass + untrusted workspace)
- "Workspace folders changed to none" mid-session → chat messages stop rendering
- PTYs never closed → eventual IDE crash
- Window init stalls after auto-update (extension hosts unresponsive)
- Renderer crashes (`setCardContentReady`, tooltip infinite loop)

**Quotes:**
> "Workspace folders silently drop to none mid-chat… Agent chat messages stop arriving… transcript file on disk survives — confirms UI rendering layer issue." — **@zendesk_kk** ([thread](https://forum.cursor.com/t/glass-3-4-17-workspace-folders-changed-to-none-agent-chat-messages-dropping-mid-session-macos-apple-silicon/161190))

> "This is a known issue affecting the Agents Window (Glass) when a project folder hasn't been 'trusted' yet. Glass doesn't currently show the workspace trust prompt." — **@deanrie** (staff)

**Actionable:** Surface workspace trust prompt in Glass. Fix workspace context transitions on sleep/resume. PTY lifecycle cleanup.

---

### 6. Cloud Agents & Handoff
**~9 topics · breaks mobile→desktop workflow**

| Signal | Count |
|--------|-------|
| [Cloud Agents not in sidebar](https://forum.cursor.com/t/cloud-agents-do-not-show-in-agents-recent-agents-sidebar/158067) | 22 posts, 4 participants, 210 views |

**Pain points:**
- Cloud agents spawned from mobile/web don't appear in desktop Agents sidebar
- No "Move to → Machine" for cloud-origin agents (asymmetric vs local→cloud)
- Self-hosted runners not eligible in macOS app (works on web)
- Cloud Desktop keeps loading

**Quotes:**
> "One of the key unlocks that Cursor 2 provided was being able to trigger a cloud agent from the mobile app… Now, agents launched in the cloud are not shown in the Agents window's recent agents sidebar." — **@MishaTheMisha**

> "Same issue here. Web created agent sessions don't sync into macOS Cursor." — **@harryfear**

**Actionable:** Fix cloud agent sync to desktop sidebar. Implement cloud→local handoff without requiring pre-existing local agent.

---

### 7. MCP & Plugins
**~3 Glass-specific topics · high severity for integrations**

**Pain points:**
- MCP config stale after switching IDE ↔ Agents on WSL
- MCP elicitation UI doesn't render (routing fails with multiple windows)
- Team plugins not loading on first run after repo modification

**Quotes:**
> "Settings → MCP still shows the server as Connected, but tool calls fail or return empty results." — **@manhmaluc** ([thread](https://forum.cursor.com/t/mcp-breaks-after-switching-between-cursor-ide-and-agents-window-on-the-same-wsl-remote-workspace/162587))

> "MCP elicitation does not render… the tool call eventually times out." — **@Arturo_Rodriguez**

**Actionable:** Unify MCP resolution path between Editor and Agents on remote hosts. Fix elicitation routing across windows.

---

### 8. Editor Parity & Missing IDE Features
**~50 topics · largest category by topic count**

**Pain points:**
- Quick Fix / auto-import (Cmd+.) not available in Agents Window
- Vim ESC key intercepted before reaching extension
- "Add to Chat" missing from terminal (Windows/Mac)
- Drag-and-drop images into chat unreliable
- No theming with VS Code themes in Agents Window
- LSP features (go-to-definition, linting) incomplete

**Quotes:**
> "Quick Fix with auto-import in a normal window vs an empty Quick Fix in the Agents Window on the same code." — **@oliverkidd** ([thread](https://forum.cursor.com/t/quick-fix-cmd-useless-in-agents-window/162250))

> "Glass's keybinding system is intercepting Escape before it reaches the Vim extension." — staff on [ESC key bug](https://forum.cursor.com/t/esc-key-exit-vim-insert-mode-doesnt-work-in-glass/157787)

> "I love the agents window, but I'm sad that I can't theme it with VS Code themes." — **@Brent_Phillips** ([megathread](https://forum.cursor.com/t/cursor-3-agents-window/156509))

**Actionable:** LSP parity is the long tail. Prioritize Quick Fix, Vim keybindings, Add to Chat, and image drag-drop as highest-frequency editor gaps.

---

### 9. Model Selection & Usage Limits
**~11 topics · billing UX blocking agent interaction**

**Pain points:**
- Usage limit overlay blocks AskQuestion multiple-choice prompts
- Opus 4.8 selection switches back to Composer 2.5
- Linux Glass shows only 4 models in picker (Pro+)
- Misleading "Switched to composer-2.5" copy; spawns extra agents

**Quotes:**
> "Usage limit reached overlay blocks AskQuestion multiple-choice prompts" — [thread](https://forum.cursor.com/t/usage-limit-reached-overlay-blocks-askquestion-multiple-choice-prompts/157289), 15 posts, 235 views

**Actionable:** Don't pin uncloseable billing strips over primary input. Fix model selection persistence when at quota limits.

---

### 10. Feature Requests (Top Votes by Engagement)
**~24 topics**

| Request | Thread activity |
|---------|----------------|
| Set Editor as default window | 34 posts |
| Turn off / escape Agents Window | 18 posts |
| Cloud long-running agents from Glass | 3 posts |
| "Open in Editor" from Agents (Cmd+O) | 6 posts |
| Bring back fork-at-reply in Glass | 1 post |
| Custom sidebar grouping | 3 posts |
| Trigger cloud agents from Glass (parity with web) | 3 posts |
| `/apply-worktree` and worktree lifecycle | 9+ posts |
| Visible layout toggle in Settings | 1 post (Windows reopen behavior) |

---

## Positive Sentiment (Minority but Present)

- **@Brent_Phillips:** "I love the agents window" (wants VS Code theme support)
- **@nerdimite** (alpha feedback): "Glass… is the preferred experience" for agentic work
- **@kevinn** (staff): Glass and Editor coexist — "use both for different tasks"
- Dev Container fix acknowledged coming in 3.7; several bugs actively being worked (scroll, multi-window, git CWD)

---

## Highest-Engagement Threads (Glass-Specific)

| Thread | Posts | Views | Participants |
|--------|-------|-------|-------------|
| [Cursor 3: Agents Window](https://forum.cursor.com/t/cursor-3-agents-window/156509) | 128 | 8,453 | many |
| [Extension WSL required](https://forum.cursor.com/t/cursor-3-extension-wsl-is-required-to-open-the-remote-window/156531) | 36 | — | many |
| [Set editor as default window](https://forum.cursor.com/t/set-editor-as-default-window/159979) | 34 | 1,726 | many |
| [Dev container remotes don't work with Glass](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214) | 23 | 811 | 15 |
| [Cloud Agents not in sidebar](https://forum.cursor.com/t/cloud-agents-do-not-show-in-agents-recent-agents-sidebar/158067) | 22 | 210 | 4 |
| [Opens agent mode by default](https://forum.cursor.com/t/everytime-i-open-a-repository-it-now-opens-the-agent-mode/159997) | 21 | — | — |
| [Glass Alpha Bugs List](https://forum.cursor.com/t/glass-alpha-bugs-list-feedback/155365) | 19 | 447 | — |

---

## Actionable Insights (Priority Order)

1. **Ship remote parity** — Dev Containers (3.7), MCP on WSL/SSH, branch picker, file tree refresh. This is the largest blocker cluster for professional devs.
2. **Stop forcing Glass** — Respect `--classic`, add "Default to Editor" setting, fix CLI folder routing. High anger, easy to measure (reopen behavior, support tickets).
3. **Git/worktree workflow** — GitProvider CWD, `/apply-worktree`, sidebar remove bug. Users running parallel agents on worktrees are stuck.
4. **Stability** — Workspace trust prompt, workspace folder transitions, PTY cleanup, multi-session performance.
5. **Cloud continuity** — Sync cloud agents to desktop sidebar; cloud→local handoff.
6. **Editor parity quick wins** — Quick Fix, Vim ESC, Add to Chat, image drag-drop.
7. **Billing UX** — Don't block agent AskQuestion UI with usage overlays.

---

*Generated by Cursor Automation from public forum data.*
