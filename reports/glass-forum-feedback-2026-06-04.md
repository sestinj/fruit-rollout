# Cursor Glass — Forum Feedback Report

**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass)  
**Generated:** 2026-06-04 (cron automation)  
**Scope:** 50 most recent topic hits (sorted by latest post)  
**Primary layout:** `Layout: glass` / Agents Window

---

## Executive summary

Glass (Agents Window) feedback on the forum is **heavily bug-weighted**. Users are actively adopting the layout but report **regressions vs. the classic editor**, especially around **Git/SCM**, **remote/WSL/dev containers**, and **multi-window split layouts**. Several high-engagement threads have **staff acknowledgment** (“known bug”, fixes targeted for **3.7**). Sentiment is mixed: power users file detailed reports and appreciate staff replies, but **frustration is high** where Git or remote workflows are blocked.

**Top priorities from user voice:**
1. Git/branch/Changes view reliability (Windows, WSL, SSH)
2. Dev container + remote agent window parity
3. Multi-window split layout stability (new cluster of reports today)
4. Extension/LSP parity with editor layout
5. Agent chat UX (auto-scroll, drag-drop, usage-limit overlays)

---

## Theme breakdown

| Theme | Topics* | Approx. unique reporters† | Notable engagement |
|-------|---------|---------------------------|-------------------|
| Git / SCM / branches | 8 | 8+ | 20p thread “Broken git changes”; 18p WSL branches |
| Stability / hangs / crashes | 16 | 12+ | PTYs, ext-host stalls, random code deletion |
| Editor / extension parity | 8 | 8+ | 23p dev containers; 14p second sidebar |
| Agent chat UX | 9 | 9+ | Scroll pin, DnD images, LaTeX, workspace folder drops |
| MCP / plugins | 6 | 6 | move_agent_to_root, elicitation, team plugins |
| Multi-window / split layout | 2 (+3 today) | 2+ | **Burst Jun 4** from @OmryA |
| Billing / usage limits | 2 | 2 | 15p usage overlay blocking AskQuestion |
| Feature requests | 4 | 4 | Plan mode “build in new agent”, chat-first mode |
| Design / browser / canvas | 3 | 3 | Open in Cursor browser (13p) |
| Automations / cloud | 4 | 4 | Automations page load, cloud plugins |

\*Topics can match multiple themes; counts from keyword classification over 50 search hits.  
†`posts_count - 1` replies as lower-bound proxy for engaged users per thread.

---

## 1. Bugs reported

### Git / SCM / branches (8 topics, highest pain)

**User count:** 8+ distinct OPs; **20+ replies** on flagship thread alone.

**Pain:** Glass SCM provider breaks Git entirely for some users on 3.4.x+; branch picker stuck on remote hosts.

**Quotes:**
- @ORanuare on [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777) (20 posts): *"Once I update to 3.4.x git changes are completely broken… Not a single 3.4.x version works for me."*
- @Robert_Luo on [WSL branch list](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) (18 posts): *"the branch selector in Cursor stays on 'Loading branches…' indefinitely… 'Link to master' cannot…"*
- @deanrie (staff) on same WSL thread: *"The Glass branch switcher gets stuck on 'Loading branches…' on remote extension hosts (WSL/SSH) because the git context provider isn't registering on the remote…"*
- @deanrie on [Unable to change Branch](https://forum.cursor.com/t/unable-to-change-branch-within-cursor/162359): *"known bug: in the Glass layout… connecting over SSH from Windows to a remote Linux machine, the branch selector freezes"*

### Remote / dev containers (2 core topics, 27 posts combined)

**User count:** 7+ user replies on dev container thread.

**Quotes:**
- @keith-bcr on [Dev container remotes don't work with Glass](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214) (23 posts): *"trying to use cursor glass on remote servers with dev containers… after reloading I still get the same error."*
- @Colin (staff): *"A fix for the Glass agent window dev container install loop is coming in Cursor 3.7."*

### Multi-window / split Agent layout (5 topics, spike Jun 4)

**User count:** 2+ reporters today (@OmryA filed 3 related bugs).

**Quotes:**
- @OmryA on [chat scroll pin](https://forum.cursor.com/t/agent-glass-window-chat-does-not-stay-pinned-to-bottom-while-agent-streams-output/162437): *"the view does not stick to the bottom… seems to stop tracking the bottom once terminal/code-block widgets get appended."*
- @OmryA on [pinned skills layout shift](https://forum.cursor.com/t/multi-window-pinned-skill-buttons-above-prompt-disappear-on-window-defocus-and-reappear-on-refocus-shifting-layout/162436): *"pinned skill buttons disappear when the window loses focus… appearing/disappearing shifts the layout each time."*
- @OmryA on [split panel re-layout](https://forum.cursor.com/t/multi-window-split-agent-right-side-panel-closes-reopens-on-window-focus-change-causing-constant-re-layout/162434): *"focus changes between windows… toggle the right side panel… causing constant re-layout."*

### Stability / resource leaks (16 topics)

**Quotes:**
- @jgogstad on [PTYs never closed](https://forum.cursor.com/t/ptys-are-never-closed-eventually-causes-ide-crash/162433): *"Pseudoterminals are not closed when an agent is archived… hits the macOS maximum… (512)… Cursor crashes."*
- @MartyMeh on [Write/Web search hang](https://forum.cursor.com/t/write-tool-and-web-search-hanging-indefinitely/162328) (11 posts): *"Write tool and Web search tool hang indefinitely with relatively small requests."*
- @Onni_Siverno on [code deletion](https://forum.cursor.com/t/cursor-keeps-deleting-half-my-code-randomly/162296): *"when I close the program… sometimes… it just deletes half the code."*

### Agent chat UX bugs (9 topics)

**Quotes:**
- @deanrie on [screenshot drag to chat](https://forum.cursor.com/t/when-i-take-screenshot-using-cmd-shift-4-and-drag-the-image-it-does-not-attached-to-agent-chat-in-cursor-3/162357): *"known limitation of the new Agents Window Glass layout. Drag and drop for files and images into chat doesn't work reliably everywhere yet."*
- @OmryA on [workspace folders changed](https://forum.cursor.com/t/glass-3-4-17-workspace-folders-changed-to-none-agent-chat-messages-dropping-mid-session-macos-apple-silicon/161190): multi-root workspace + mid-session *"Workspace folders changed…"* breaking agent context.

### MCP / integrations (6 topics)

**Quotes:**
- Reports of `move_agent_to_root` hanging and MCP elicitation not rendering in Agents window (macOS, 3.6.31).
- @Alexander_Efimov: `cursor-backend-control` *"declared but not registered at runtime"* while `cursor-app-control` works.

### Billing / usage UI (2 topics, 19 posts)

**Quotes:**
- @JonEcho (15 posts): usage-limit overlay *"renders above the agent's AskQuestion multiple-choice prompt… options become unreadable and the prompt is not interactable."*

---

## 2. Feature requests

| Request | Topics | Users | Quote |
|---------|--------|-------|-------|
| Plan mode → build in new agent | 1 (9p) | 4+ in thread | @Waldemar_Neto: *"plan and then select to build in a new agent… I can't find it in Cursor IDE and Glass, was it removed?"* |
| @Sergio_Agosti: *"we really DO need this feature"* | | | |
| Open links in Cursor browser by default | 1 (13p) | 9+ replies | @Eugen_Konkov: *"Menu should suggest to open link in Cursor browser… when I click links from files or Canvas"* |
| Chat-first / no editor auto-focus | 1 | 1 | Agents-only workflow request |
| CLI → editor routing (`--classic`) | 1 | 1+ | @Colin (staff): *"when i open from a terminal it means i want to explore the codebase… its always a dance"* — fix in progress |
| Hotkey for API key toggle | 1 | 1 | Agent window convenience |

---

## 3. User sentiment

| Sentiment | Signal | Example |
|-----------|--------|---------|
| **Frustrated / blocked** | Git broken, can't ship | *"it's exhausting, especially when work in org repos is blocked"* — @deanrie quoting user on Git thread |
| **Cautiously hopeful** | Staff confirms fixes in 3.7 | Dev container loop, design-mode lasso retest invites |
| **Resigned / workaround** | Dual layout (editor + Glass) | @deanrie on Quick Fix: keep Agents Window *"switching between them as needed… until LSP parity lands in Glass"* |
| **Product direction acceptance** | Secondary sidebar removal | @deanrie: *"We're not planning to bring back the old behavior"* for extensions in second sidebar — some users unhappy |
| **Active quality reporting** | @OmryA filed 3 Glass bugs in ~2 min on Jun 4 | Indicates engaged power users stress-testing multi-window |

**Overall:** Sentiment skews **negative on workflow blockers** (Git, remote, containers) but **neutral-to-positive when staff engages** with acknowledged issues and version targets.

---

## 4. Common pain points (ranked)

1. **Git doesn't work reliably in Glass** — Windows SCM cwd bug, branch picker on WSL/SSH, Changes view stuck on “Initialize Repository”, `gh` asymmetry vs repo window.
2. **Remote/dev container agent window** — install loop; fix promised in 3.7.
3. **Layout regressions vs classic editor** — extensions moved to panel system; LSP/Quick Fix gaps; drag-drop attachments.
4. **Multi-window split instability** — focus-driven panel close/reopen, skill button flicker, scroll pinning with terminal blocks.
5. **Agent reliability** — hangs (Write/Web), PTY leaks → crash, workspace trust not prompted, usage overlays blocking UI.
6. **Missing Glass-specific features** — plan→new agent build, browser link defaults, CLI routing.

---

## 5. Staff / product signals (from threads)

- **3.7** called out for dev container Glass fix (@Colin).
- Known limitations explicitly documented: drag-drop to chat, Glass vs editor sandbox for `gh`.
- Intentional UX change: secondary sidebar → panel system (extensions won't return to old placement).
- Windows-only Glass SCM bug actively worked (@deanrie on Git thread).

---

## 6. Actionable insights

| Priority | Action | Rationale |
|----------|--------|-----------|
| P0 | Ship & communicate **3.7 dev container / remote** fixes | Highest-reply Glass blocker; staff already set expectation |
| P0 | **Git context provider** on remote + Windows SCM cwd | 18–20 post threads; org work blocked |
| P1 | **Multi-window split** QA pass | 3 new reports same day; same reporter → systemic focus bug |
| P1 | **Auto-scroll pin** when terminal/code blocks append | Breaks “follow agent” UX during streaming |
| P1 | **PTY lifecycle** on agent archive | Data-loss-class crash at 512 terminals |
| P2 | Restore or replace **plan → new agent** in Glass | Clear feature request with “really DO need” language |
| P2 | **Usage-limit overlay** z-index / dismissibility | Blocks AskQuestion MC prompts (15p thread) |
| P2 | Document **Glass parity matrix** (DnD, LSP, trust prompt, `gh`) | Reduces duplicate forum posts; sets expectations |
| P3 | **Drag-drop attachments** parity with editor layout | Staff acknowledged known limitation |

---

## Appendix: Highest-engagement threads

| Posts | Topic |
|------:|-------|
| 23 | [Dev container remotes don't work with Glass](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214) |
| 20 | [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777) |
| 18 | [WSL branch list does not load](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) |
| 15 | [Usage limit overlay blocks AskQuestion](https://forum.cursor.com/t/usage-limit-reached-overlay-blocks-askquestion-multiple-choice-prompts/157289) |
| 14 | [Extension no longer in second sidebar](https://forum.cursor.com/t/extension-no-longer-supported-in-second-sidebar/156491) |
| 13 | [Open links in Cursor's browser](https://forum.cursor.com/t/open-links-in-cursors-browser/159502) |
| 11 | [Write tool / Web search hanging](https://forum.cursor.com/t/write-tool-and-web-search-hanging-indefinitely/162328) |
| 9 | [Plan mode: build using new agent removed?](https://forum.cursor.com/t/plan-mode-was-build-using-a-new-agent-removed/161151) |

---

*Report produced by Glass forum feedback automation.*
