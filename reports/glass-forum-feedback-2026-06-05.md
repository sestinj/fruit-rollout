# Cursor Glass Forum Feedback Report

**Date:** June 5, 2026  
**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass)  
**Scope:** 250 topics analyzed (pages 1–5 via Discourse `search.json`), posts from late May through June 5, 2026  
**Cursor versions referenced:** predominantly 3.6.21–3.7.9 Nightly (Glass / Agents Window layout)

---

## Executive Summary

Glass feedback this week clusters around **multi-window layout regressions**, **ongoing Git/SCM pain on Windows and remote hosts**, and **agent-session stability** (PTY leaks, execution timeouts, chat scroll). Users who adopt Glass multi-window workflows (splits, pinned skills) are reporting **focus-driven UI flicker** as a new high-annoyance theme. Staff continue to label many items as known bugs/limitations with active fixes shipping on 3.7.x.

Sentiment remains **mixed-to-frustrated**: power users appreciate agent-first UX but compare unfavorably to classic editor parity; several threads explicitly mention reverting or disabling Agents Window when Git, dev containers, or performance block daily work.

---

## Theme Breakdown

### 1. Git / SCM & Source Control
**46 topics | ~62 estimated participants | 241 total posts**

Still the highest-impact workflow cluster for Glass users.

| Topic | Posts | Participants (est.) |
|-------|-------|---------------------|
| [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777) | 20 | ~14 |
| [WSL branch list does not load](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) | 18 | ~10 |
| [Unable to change Branch within Cursor](https://forum.cursor.com/t/unable-to-change-branch-within-cursor/162359) | 2 | ~2 |
| [Changes View stuck on Initialize Repository](https://forum.cursor.com/t/changes-view-is-stuck-in-initialize-repository/162005) | 3 | ~3 |
| [Remove from Sidebar removes other projects](https://forum.cursor.com/t/remove-from-sidebar-unexpectedly-removes-other-projects-from-the-sidebar/162210) | 4 | ~4 |

**Key quotes:**
> "Once I update to 3.4.x git changes are completely broken. I got it working going back to 3.3.30. Not a single 3.4.x version works for me." — **ORanuare** ([Broken git changes](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777))

> Staff (deanrie): "This looks like a Windows-only bug in the Glass SCM provider. For some workspaces it doesn't pick up the cwd, so getGitRoot returns empty."

> Staff (deanrie): "In the Glass layout (Agents Window), when connecting over SSH from Windows to a remote Linux machine, the branch selector freezes and the list never loads." — ([162359](https://forum.cursor.com/t/unable-to-change-branch-within-cursor/162359))

> Staff (deanrie): "This is the same known bug… The Glass branch switcher gets stuck on 'Loading branches…' on remote extension hosts (WSL/SSH)." — ([159097](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097))

---

### 2. Multi-Window & Split-Agent Layout (NEW — rising this week)
**9 topics | ~12 estimated participants | 37 total posts**

Several fresh reports from **OmryA** on June 4–5; staff acknowledge internal tracking.

| Topic | Posts | Participants (est.) |
|-------|-------|---------------------|
| [Split panel closes/reopens on focus change](https://forum.cursor.com/t/multi-window-split-agent-right-side-panel-closes-reopens-on-window-focus-change-causing-constant-re-layout/162434) | 4 | ~3 |
| [Pinned skill buttons flicker on defocus](https://forum.cursor.com/t/multi-window-pinned-skill-buttons-above-prompt-disappear-on-window-defocus-and-reappear-on-refocus-shifting-layout/162436) | 2 | ~2 |
| [Remove from Sidebar removes other projects](https://forum.cursor.com/t/remove-from-sidebar-unexpectedly-removes-other-projects-from-the-sidebar/162210) | 4 | ~4 |

**Key quotes:**
> "In the multi-window Agent layout, dragging the 'New Agent' entry from the left into a split opens a new window panel. From then on, focus changes between windows… cause the right side panel to close and reopen, causing constant re-layout." — **OmryA** ([162434](https://forum.cursor.com/t/multi-window-split-agent-right-side-panel-closes-reopens-on-window-focus-change-causing-constant-re-layout/162434))

> Staff (mohitjain): "In the split/multi-window Agent layout, side-panel visibility currently follows window focus in ways that cause the panel to collapse and reopen."

> "With 'Pin skill' enabled… in a multi-window scenario, these pinned skill buttons disappear when the window loses focus and reappear on refocus, shifting layout." — **OmryA** ([162436](https://forum.cursor.com/t/multi-window-pinned-skill-buttons-above-prompt-disappear-on-window-defocus-and-reappear-on-refocus-shifting-layout/162436))

> Staff (Colin): "We've had a few internal reports of this same issue, and I've added your report to the ticket."

> Staff (deanrie): "In the Glass sidebar, Remove from Sidebar removes all worktrees and branches linked to the same repo, not just the selected entry."

---

### 3. Agent Chat & Streaming UX
**28 topics | ~48 estimated participants | 233 total posts**

| Topic | Posts | Participants (est.) |
|-------|-------|---------------------|
| [Chat does not stay pinned to bottom while streaming](https://forum.cursor.com/t/agent-glass-window-chat-does-not-stay-pinned-to-bottom-while-agent-streams-output/162437) | 2 | ~2 |
| [Screenshot drag-and-drop doesn't attach to agent chat](https://forum.cursor.com/t/when-i-take-screenshot-using-cmd-shift-4-and-drag-the-image-it-does-not-attached-to-agent-chat-in-cursor-3/162357) | 2 | ~2 |
| [Workspace folders changed to none + messages dropping](https://forum.cursor.com/t/glass-3-4-17-workspace-folders-changed-to-none-agent-chat-messages-dropping-mid-session-macos-apple-silicon/161190) | 6 | ~4 |
| [Slash command suggestions disappear](https://forum.cursor.com/t/slash-command-suggestions-disappear-after-conversation-starts) | 18 | ~8 |

**Key quotes:**
> "When an agent session is producing output, the view does not stick to the bottom — the latest output scrolls out of view and I have to manually scroll down." — **OmryA** ([162437](https://forum.cursor.com/t/agent-glass-window-chat-does-not-stay-pinned-to-bottom-while-agent-streams-output/162437))

> Staff (mohitjain): "While the agent is streaming, the chat can lose its 'stick to bottom' lock when a terminal or code block expands and changes the layout mid-stream."

> Staff (deanrie): "Drag and drop for files and images into chat doesn't work reliably everywhere yet, unlike the regular editor layout."

---

### 4. Stability, Timeouts & Resource Leaks
**37 topics | ~55 estimated participants | 222 total posts**

| Topic | Posts | Participants (est.) |
|-------|-------|---------------------|
| [PTYs never closed → IDE crash](https://forum.cursor.com/t/ptys-are-never-closed-eventually-causes-ide-crash/162433) | 2 | ~2 |
| [Agent Execution Timed out (Nightly Glass)](https://forum.cursor.com/t/agent-execution-timed-out-issue/162490) | 2 | ~2 |
| [Write tool and Web search hanging](https://forum.cursor.com/t/write-tool-and-web-search-hanging-indefinitely/162328) | 11 | ~3 |
| [Window init stalls after auto-update](https://forum.cursor.com/t/bug-window-initialization-stalls-after-auto-update-extension-hosts-spawn-but-never-become-responsive/160630) | 8 | ~5 |
| [RangeError renderer crash during agent-loop](https://forum.cursor.com/t/rangeerror-invalid-array-length-in-setcardcontentready-crashes-renderer-code-5-during-agent-loop/162101) | 3 | ~3 |

**Key quotes:**
> "Pseudoterminals are not closed when an agent is archived… eventually it hits the macOS maximum open terminals limit (512)." — **jgogstad** ([162433](https://forum.cursor.com/t/ptys-are-never-closed-eventually-causes-ide-crash/162433))

> Staff (mohitjain): "Background terminals/PTYs created by agent shell commands aren't always released when an agent is archived… Our team is actively working on the terminal lifecycle."

> Staff (deanrie): "This looks like a known issue with the Glass layout on Nightly… the workspace trust prompt was not showing… fix addresses this case." — ([162490](https://forum.cursor.com/t/agent-execution-timed-out-issue/162490))

---

### 5. Performance (CPU / RAM / Thermal)
**10 topics | ~22 estimated participants | 47 total posts**

| Topic | Posts | Participants (est.) |
|-------|-------|---------------------|
| [Agent window makes my pc on fire](https://forum.cursor.com/t/agent-window-makes-my-pc-on-fire/161743) | 2 | ~2 |
| [How can I turn off agents window](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666) | 18 | ~10 |
| [Cursor runaway memory usage](https://forum.cursor.com/t/cursor-runaway-memory-usage/161852) | 2 | ~2 |

**Key quotes:**
> "Using Agent Window my pc temperature reached 85 degrees. After I turned it off, my pc temperature decreased to 65 degrees." — **MarceloDiani**

> "I finally turned off Agents Window, and then Cursor's CPU consumption dropped significantly! I'd say the way to disable/turnoff a feature is really not obvious!" — **Ron_Yan** ([157666](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666))

---

### 6. Editor / LSP Parity vs Classic IDE
**14+ topics (cross-tagged) | ~30 estimated participants | 80+ total posts**

| Topic | Posts | Participants (est.) |
|-------|-------|---------------------|
| [Extension no longer in second sidebar](https://forum.cursor.com/t/extension-no-longer-supported-in-second-sidebar/156491) | 14 | ~6 |
| [Quick Fix useless in Agents Window](https://forum.cursor.com/t/quick-fix-cmd-useless-in-agents-window/162250) | 4 | ~2 |
| [ESC / vim doesn't work in Glass](https://forum.cursor.com/t/esc-key-exit-vim-insert-mode-doesnt-work-in-glass/157787) | 6 | ~4 |
| [Inline diffs need restart to show](https://forum.cursor.com/t/inline-diffs-need-a-restart-to-show/161966) | 4 | ~3 |

**Key quotes:**
> Staff (deanrie): "We're not planning to bring back the old behavior. In Glass and the Agents Window, the secondary sidebar was intentionally replaced with the new panel system."

> Staff (deanrie): "Extension-provided LSP features like Quick Fix Cmd+. and auto-import are not fully integrated" in Agents Window — **oliverkidd** asking for timeline ([162250](https://forum.cursor.com/t/quick-fix-cmd-useless-in-agents-window/162250))

> Staff (Colin): "Can confirm on my side as well. I've reopened the bug." — ESC/vim in Glass

---

### 7. Remote Dev (WSL / SSH / Dev Containers)
**11 topics | ~25 estimated participants | 99 total posts**

| Topic | Posts | Participants (est.) |
|-------|-------|---------------------|
| [Dev container remotes don't work with Glass](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214) | 23 | ~13 |
| [WSL branch list does not load](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) | 18 | ~10 |
| [Agents Window (still) fails on WSL](https://forum.cursor.com/t/agents-window-still-fails-on-wsl) | 12 | — |

**Key quotes:**
> "Dev container support is a hard blocker for us to migrate to the new UI." — **love_chaos** ([156214](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214))

> Staff (Colin): "A fix for the Glass agent window dev container install loop is coming in Cursor 3.7."

> New activity June 5: continued WSL failure reports in Glass despite prior "shipped" messaging.

---

### 8. Cloud Agents & Local Handoff
**7 topics | ~15 estimated participants | 28 total posts**

| Topic | Posts | Participants (est.) |
|-------|-------|---------------------|
| [No Move to → Machine for cloud-origin agents](https://forum.cursor.com/t/cloud-origin-agents-have-no-move-to-machine-option-in-agents-window-glass-cant-hand-off-to-local/162470) | 3 | ~3 |
| [Self-hosted runner not eligible in macOS Glass](https://forum.cursor.com/t/self-hosted-runner-not-eligible-in-macos-app-works-in-web/162209) | 2 | ~2 |
| [Cloud env not loading team plugins on first run](https://forum.cursor.com/t/cloud-env-is-not-loading-team-plugins-at-all-on-the-first-run-after-plugin-repo-is-modified/162405) | 3 | ~3 |

**Key quotes:**
> Staff (deanrie): "The Move to → Local option for a cloud agent only shows up when there's already a local agent for the same repo in the Agents Window."

> Staff (mohitjain): "Use pool mode — `agent worker start --pool` — makes it visible to Glass directly, though only one agent session can claim it at a time."

---

### 9. Sandbox & Terminal Asymmetry
**10 topics | ~14 estimated participants | 38 total posts**

| Topic | Posts |
|-------|-------|
| [Agents unable to read terminal output (Windows)](https://forum.cursor.com/t/agents-unable-to-read-terminal-commands-output/162344) | 2 |
| [Can't access GitHub via `gh` in agents window](https://forum.cursor.com/t/cursor-in-agents-window-cant-access-github-via-gh-while-it-can-in-the-repo-window/162146) | 4 |

**Key quotes:**
> Staff (mohitjain): "The agents window enforces sandbox restrictions differently than the editor-embedded Composer, and that gap is on our team's radar."

> Staff (deanrie): "In the default sandbox, the agent terminal tool doesn't return any output" on Windows ([162344](https://forum.cursor.com/t/agents-unable-to-read-terminal-commands-output/162344))

---

### 10. MCP, Automations & Integrations
**9 topics | ~18 estimated participants | 34 total posts**

| Topic | Posts |
|-------|-------|
| [MCP elicitation not rendering in Agents window](https://forum.cursor.com/t/mcp-elicitation-does-not-render-in-the-cursor-agents-window-on-macos/162243) | 2 |
| [cursor-backend-control not registered at runtime](https://forum.cursor.com/t/cursor-backend-control-is-declared-but-not-registered-at-runtime/161965) | 4 |
| [Automations page doesn't load](https://forum.cursor.com/t/automations-page-doesnt-load/161919) | 4 |

**Key quotes:**
> Staff (deanrie): "Automations in Glass IDE is a brand-new feature, so some early rough edges are possible."

---

### 11. Feature Requests (Glass-Specific)
**7 topics | ~20 estimated participants | 42 total posts**

| Topic | Posts |
|-------|-------|
| [Open links in Cursor's browser](https://forum.cursor.com/t/open-links-in-cursors-browser/159502) | 14 |
| [Plan Mode: build using a new agent](https://forum.cursor.com/t/plan-mode-was-build-using-a-new-agent-removed/161151) | 9 |
| [Chat-first mode without auto-focusing editor](https://forum.cursor.com/t/chat-first-mode-agent-work-without-auto-focusing-editor/161925) | 2 |
| [How to open previously created canvases](https://forum.cursor.com/t/how-to-open-previously-created-canvases/162242) | 4 |

**Key quotes:**
> "I also can't see this feature when using the new Glass layout mode, and we really DO need this feature" — **Sergio_Agosti** (Plan Mode / new agent)

> Staff (kevinn): Plan Mode "build" still exists but is "kind of a hidden feature" — select to-dos in dynamic plan view first.

---

### 12. Billing & Usage UI in Agents Window
**4 topics | ~20 estimated participants | 25 total posts**

| Topic | Posts |
|-------|-------|
| [Usage limit overlay blocks AskQuestion](https://forum.cursor.com/t/usage-limit-reached-overlay-blocks-askquestion-multiple-choice-prompts/157289) | 15 |
| [Usage-limit breaks manual model selection](https://forum.cursor.com/t/usage-limit-handling-breaks-manual-model-selection-misleading-switched-to-composer-2-5-copy-fallback-fails-ui-spawns-agents/162142) | 4 |

**Key quotes:**
> "It didn't happen in editor view. It's specific to the new Agents window." — **JonEcho** ([157289](https://forum.cursor.com/t/usage-limit-reached-overlay-blocks-askquestion-multiple-choice-prompts/157289))

---

## User Sentiment

| Segment | ~Share | Description |
|---------|--------|-------------|
| **Frustrated / blocked** | ~40% | Git/SCM broken on Windows/org repos, dev containers unsupported, multi-window flicker, can't disable Glass easily |
| **Cautiously optimistic** | ~25% | Staff responsiveness; fixes shipping in 3.7; workarounds (`Open Editor Window`, pool mode for runners) |
| **Feature-hungry** | ~35% | Want LSP parity, clearer plan-mode UX, extension sidebar alternatives, canvas discoverability |

**Staff response pattern:** deanrie, mohitjain, and Colin dominate replies with "known bug/limitation" plus targeted workarounds. Users often follow up asking for ETAs; Glass-specific regressions vs classic editor working fine amplify frustration.

---

## Recent Activity (June 4–5, 2026)

**24 topics** had last activity in the last 48 hours. Notable new/updated threads:

- Multi-window split panel re-layout on focus ([162434](https://forum.cursor.com/t/162434)) — **4 posts**
- Pinned skills flicker on window defocus ([162436](https://forum.cursor.com/t/162436))
- Chat stick-to-bottom during streaming ([162437](https://forum.cursor.com/t/162437)) — fix in progress per mohitjain
- PTY leak → macOS terminal limit crash ([162433](https://forum.cursor.com/t/162433))
- Cloud agent local handoff UX ([162470](https://forum.cursor.com/t/162470))
- Agent execution timeout on Nightly 3.7.9 Glass ([162490](https://forum.cursor.com/t/162490))
- SSH branch selector frozen on Windows → Linux ([162359](https://forum.cursor.com/t/162359))
- WSL Agents Window still failing (June 5)
- Plugin loading regression reports (June 5)

Dominant build in new reports: **3.6.31 Stable** and **3.7.9 Nightly** with `Layout: glass`.

---

## Actionable Insights (Priority Order)

1. **Ship multi-window stability fixes** — split-panel focus churn and pinned-skill flicker are fresh, reproducible, and reported by the same power user; Colin/mohitjain already tracking internally.

2. **Close Glass Git/SCM gaps on Windows + SSH/WSL** — branch selector freeze and empty Changes view remain top blockers; org-repo pattern persists in megathread [160777](https://forum.cursor.com/t/160777).

3. **Fix PTY lifecycle on agent archive** — direct path to macOS crash at 512 terminals; users will hit this in long multi-agent sessions.

4. **Restore chat auto-scroll reliability during streaming** — known issue with partial fixes; terminal/code-block expansion is the trigger.

5. **Dev Container support in Glass or honest blocking UX** — 23-post thread still active; Colin promised 3.7 fix for install loop but enterprise "hard blocker" language continues.

6. **Parity checklist: sandbox/terminal, drag-drop images, MCP elicitation** — each has staff acknowledgment but no ETA; users compare to classic layout.

7. **Cloud ↔ local handoff discoverability** — document when "Move to → Machine" appears; reduce confusion for Linear/cloud-spawned agents.

8. **Usage-limit overlay z-index in Agents Window only** — blocks AskQuestion; editor layout handles correctly per JonEcho.

---

*Report generated by Cursor Automation on 2026-06-05. Data via Discourse API (`search.json?q=glass`, 250 topics).*
