# Cursor Glass Forum Feedback Report

**Date:** June 3, 2026  
**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass)  
**Scope:** 100 topics analyzed (pages 1–2), posts from late May through June 3, 2026  
**Cursor versions referenced:** predominantly 3.5.x–3.6.31 (Glass layout)

---

## Executive Summary

Feedback on Cursor Glass (Agents Window) is dominated by **parity gaps vs. the classic editor**, **Git/SCM regressions**, and **performance issues**. Sentiment is mixed-to-frustrated: users appreciate the agent-first UX but many are blocked from migrating—or actively revert to classic—due to missing features, high CPU/RAM usage, and broken daily workflows.

Cursor staff acknowledge most issues as "known bugs/limitations" with workarounds (`cursor --classic`, "Open Editor Window"). Users frequently ask for ETAs and clearer migration guidance.

---

## Theme Breakdown

### 1. Git/SCM & Source Control
**20 topics | ~57 estimated participants | 118 total posts**

The most impactful workflow blocker cluster.

| Topic | Posts | Participants (est.) |
|-------|-------|---------------------|
| [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777) | 20 | ~14 |
| [WSL branch list does not load](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) | 18 | ~8 |
| [The content of the file is newer…](https://forum.cursor.com/t/the-content-of-the-file-is-newer-do-you-want-to-overwrite-the-file-with-your-changes-or-revert-your-changes/150997) | 22 | ~8 |
| Changes View stuck on Initialize Repository | 2 | ~2 |
| Revert changes not actually reverting | 2 | ~2 |
| Branch swapping in Glass View | 7 | ~4 |

**Key quotes:**
> "Once I update to 3.4.x git changes are completely broken. I got it working going back to 3.3.30. Not a single 3.4.x version works for me." — **ORanuare** ([Broken git changes](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777))

> "It happens with repositories that are owned by an org I'm part of. Personal projects in my own github account seem to be working fine!" — **ORanuare**

> Staff (deanrie): "This looks like a Windows-only bug in the Glass SCM provider. For some workspaces it doesn't pick up the cwd, so getGitRoot returns empty."

> "branch selector in Cursor stays on 'Loading branches…' indefinitely" — **Robert_Luo** ([WSL branch list](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097))

---

### 2. Performance & Stability
**24 topics | ~67 estimated participants | 102 total posts**

Users report extreme resource consumption, crashes, and hangs—especially in long multi-agent sessions.

| Topic | Posts | Views |
|-------|-------|-------|
| [Agent window makes my pc on fire 🔥](https://forum.cursor.com/t/agent-window-makes-my-pc-on-fire/161743) | 2 | 27 |
| [Cursor Runaway memory usage](https://forum.cursor.com/t/cursor-runaway-memory-usage/161852) | 2 | 27 |
| [Write tool and Web search hanging](https://forum.cursor.com/t/write-tool-and-web-search-hanging-indefinitely/162328) | 7 | — |
| Window init stalls after auto-update | 8 | — |
| RangeError renderer crash during agent-loop | 3 | — |
| Cursor 3.0.16 crashes on Intel Mac startup | 16 | — |

**Key quotes:**
> "Using Agent Window my pc temperature reached 85 degrees. After I turned it off, my pc temperature decreased to 65 degrees." — **MarceloDiani**

> Staff (deanrie): "High CPU usage in the Agent Window (Glass) is on our radar. It's part of a cluster of known performance bugs in this mode."

> "Twice today I killed it at 100GB and 89GB — needless to say my machine was unusable" — **Brad_Hefta-Gaub**

> Staff (mohitjain): "Running 5-10 agents over 4-5 hours is exactly the usage pattern where memory grows unboundedly."

> "I finally turned off Agents Window, and then Cursor's CPU consumption dropped significantly! I'd say the way to disable/turnoff a feature is really not obvious!" — **Ron_Yan** ([How can I turn off agents window](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666), 18 posts)

---

### 3. Editor Parity & LSP Gaps
**9 topics | ~25 estimated participants | 55 total posts**

Glass lacks VS Code extension/LSP features users rely on for daily coding.

| Topic | Posts | Views |
|-------|-------|-------|
| [How can I turn off agents window](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666) | 18 | — |
| [Extension no longer supported in second sidebar](https://forum.cursor.com/t/extension-no-longer-supported-in-second-sidebar/156491) | 14 | 711 |
| [Quick Fix (Cmd+.) Useless In Agents Window](https://forum.cursor.com/t/quick-fix-cmd-useless-in-agents-window/162250) | 3 | 15 |
| [ESC key doesn't work in Glass](https://forum.cursor.com/t/esc-key-exit-vim-insert-mode-doesnt-work-in-glass/157787) | 6 | — |

**Key quotes:**
> "Quick Fix with auto-import in a normal window vs an empty Quick Fix in the Agents Window on the same code" — **oliverkidd**

> Staff (deanrie): "This is a known limitation of the Agents Window (Glass). Extension-provided LSP features like go-to-definition, linting, diagnostics, and code actions like Quick Fix Cmd+. and auto-import are not fully integrated."

> **oliverkidd:** "Is there a sense internally if this will be delivered in weeks, months, or years? Trying to decide how I best invest my time to setup my daily tooling."

> Staff (deanrie): "We're not planning to bring back the old behavior. In Glass and the Agents Window, the secondary sidebar was intentionally replaced with the new panel system." — on extension sidebar ([156491](https://forum.cursor.com/t/extension-no-longer-supported-in-second-sidebar/156491))

> Staff (Colin): "Can confirm on my side as well. I've reopened the bug." — on ESC/vim in Glass

---

### 4. Remote Dev (WSL/SSH/Dev Containers)
**3 topics | ~12 estimated participants | 32 total posts**

Hard blocker for teams using dev containers.

| Topic | Posts | Views |
|-------|-------|-------|
| [Dev container remotes don't work with Glass](https://forum.cursor.com/t/156214) | 22 | 772 |
| Unable to connect when SSH on non-22 ports | 7 | — |
| Agents window SSH remote files not sync | 3 | — |

**Key quotes:**
> "Dev container support is a hard blocker for us to migrate to the new UI. Our team relies on dev containers heavily for our development workflow, so until that's supported we're stuck on the current UI." — **love_chaos**

> Staff (mohitjain): "WSL support in the Agents Window shipped recently, and Dev Containers is next. No ETA yet, but the team is actively tracking it."

> **keith-bcr:** "may be useful to have the tooltip indicate that instead of prompting for an action that won't fix it!"

---

### 5. Agent Features & UX
**17 topics | ~45 estimated participants | 105 total posts**

Mix of feature requests and agent-mode-specific bugs.

**Feature requests:**

| Topic | Posts |
|-------|-------|
| [Plan Mode: "build using a new agent" removed?](https://forum.cursor.com/t/plan-mode-was-build-using-a-new-agent-removed/161151) | 9 |
| Restore Delete alongside Archive in chat history | 6 |
| Chat-first mode without auto-focusing editor | 2 |
| Rename project (Codex-style) | 2 |

**Bugs:**

| Topic | Posts |
|-------|-------|
| [Usage limit overlay blocks AskQuestion](https://forum.cursor.com/t/usage-limit-reached-overlay-blocks-askquestion-multiple-choice-prompts/157289) | 15 |
| Lost Review button in agent window | 9 |
| Design Mode + Multitask broken | 3 |
| Auto/Composer 2.5 emitting few tokens | 23 |
| Subagent Allow/Stop layout shift | 2 |

**Key quotes:**
> "I also can't see this feature when using the new Glass layout mode, and we really DO need this feature" — **Sergio_Agosti** (Plan Mode build-in-new-agent)

> "It didn't happen in editor view. It's specific to the new Agents window." — **JonEcho** (usage limit overlay)

> Staff (deanrie): "Focus on the selected element gets lost and any partially typed text resets when a parallel agent is streaming." — Design Mode + multitask

---

### 6. MCP, CLI & Integrations
**9 topics | ~19 estimated participants | 35 total posts**

| Topic | Posts |
|-------|-------|
| Self-hosted runner not eligible in macOS Glass app | 2 |
| MCP elicitation does not render in Agents window | 2 |
| cursor-backend-control MCP not registered at runtime | 4 |
| Automations page doesn't load | 4 |
| Cloud agent can't start from Agents Window (works on web) | 5 |
| move_agent_to_root MCP hangs in worktrees | 3 |

**Key quotes:**
> Staff (mohitjain): "Use pool mode — start your worker with `agent worker start --pool` instead. This makes it visible to Glass directly." — self-hosted runner workaround

> Staff (deanrie): "Automations in Glass IDE is a brand-new feature, so some early rough edges are possible."

> Staff (Colin): "I use glass most of the time but when i open from a terminal it means i want to explore the codebase in an ide and its always a dance to get there. We're fixing it." — CLI `--classic` routing

---

### 7. Sandbox & Terminal Asymmetry
**4 topics | ~4 estimated participants**

Agents Window enforces sandbox restrictions differently than editor-embedded Composer.

| Topic | Posts |
|-------|-------|
| Agents unable to read terminal output (Windows) | 2 |
| Can't access GitHub via `gh` in agents window | 3 |
| Enter key doesn't approve shell commands | 2 |
| Shell working_directory ignored in multi-root workspaces | 3 |

**Key quotes:**
> Staff (mohitjain): "The agents window enforces sandbox restrictions differently than the editor-embedded Composer, and that gap is on our team's radar."

---

### 8. Billing & Limits
**1 topic (high engagement) | ~17 participants | 33 posts**

| Topic | Posts |
|-------|-------|
| GPT-5.5 BYOK not working | 33 |

Usage-limit handling also appears in Agent Features (overlay z-index, model fallback spawning extra agents).

---

## User Sentiment

| Segment | ~Share | Description |
|---------|--------|-------------|
| **Frustrated / blocked** | ~40% | Git broken, dev containers unsupported, can't disable Glass easily, perf unusable |
| **Cautiously optimistic** | ~25% | Staff responsiveness praised; WSL support shipped; workarounds exist |
| **Feature-hungry** | ~35% | Want LSP parity, plan mode visibility, extension sidebar, clearer migration path |

**Staff response pattern:** Most threads receive replies from deanrie, mohitjain, or Colin acknowledging "known bug/limitation." Users frequently follow up asking for ETAs. Several threads note issues are **Glass-specific** while the classic editor works fine—amplifying frustration.

---

## Actionable Insights (Priority Order)

1. **Fix Glass Git/SCM on Windows + WSL remote hosts** — highest volume, blocks daily work in org repos; staff already tracking Glass GitProvider cwd bug.

2. **Address memory/CPU in multi-agent sessions** — users literally disabling Glass; Brad_Hefta-Gaub's 89–100GB reports and Ron_Yan's CPU relief after disabling are strong signals.

3. **Ship Dev Container support or improve error messaging** — enterprise migration blocker; 22-post thread with explicit "hard blocker" language.

4. **Close LSP parity gap (Quick Fix, diagnostics, auto-import)** — daily-driver tooling; users deciding whether to invest in Glass long-term.

5. **Make Glass ↔ classic switching frictionless** — CLI routing (`--classic`), obvious disable path, consistent feature checklist so users know what they're giving up.

6. **Parity between web and Glass for cloud/self-hosted agents** — runner eligibility, cloud agent start, demo sharing.

7. **Fix billing/usage UI in Agents Window** — overlay z-index blocks AskQuestion; model fallback spawns unexpected agents.

---

## Recent Activity (June 1–3, 2026)

Notable new/updated threads in the last 72 hours:

- Agents unable to read terminal commands output
- Write tool and Web search hanging indefinitely (7 posts)
- Cursor keeps deleting half my code randomly (accepted answer)
- Quick Fix useless in Agents Window
- MCP elicitation not rendering on macOS
- Usage-limit handling breaks manual model selection
- Self-hosted runner not eligible in macOS app

Glass remains in active bug-report territory with 3.6.31 as the dominant version in new reports.

---

*Report generated by Cursor Automation on 2026-06-03.*
