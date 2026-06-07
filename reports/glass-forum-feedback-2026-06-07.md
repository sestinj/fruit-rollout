# Cursor Glass — Forum Feedback Report

**Generated:** 2026-06-07  
**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass)  
**Coverage:** 50 most recent topic hits (May 30 – Jun 6, 2026)  
**Method:** Discourse search API + full thread fetch for top 30 threads by engagement

---

## Executive Summary

Glass (Agents Window layout) feedback on the forum is **predominantly bug reports** (not praise or feature brainstorming). Users are trying to adopt Glass as their primary agent surface but hit **parity gaps vs. the Editor layout**, especially around **remote development (WSL/SSH/dev containers)**, **Git/SCM**, and **extension host reliability**.

**Overall sentiment:** Frustrated but engaged. Users file detailed repros with version info (`Layout: glass`). Cursor staff (Dean Rie, Colin, Mohit Jain) respond quickly and often label issues as **known bugs/limitations** with fixes in flight (e.g. dev container loop fix in 3.7).

**Top actionable themes (by topic count):**

| Theme | Topics | Sentiment |
|-------|--------|-----------|
| Performance / crashes / hangs | 16 | High frustration — blocks daily work |
| Extensions / LSP parity | 9 | Mixed — some intentional design changes |
| Git / SCM / branch picker | 8 | High frustration — especially Windows + org repos |
| Remote / WSL / SSH / dev containers | 4 | Blocker for remote-first users |
| MCP integration | 4 | Breaks hybrid Editor ↔ Glass workflows |
| Model picker / billing UX | 4 | Anger at overlays blocking agent prompts |
| Multi-window / split UI | 4 | Polish issues in power-user layout |

---

## 1. Performance, Crashes & Hangs (16 topics)

**Pain point:** Glass feels unstable — extension hosts time out, tools hang, PTYs leak, windows stall after auto-update.

**Representative quotes:**

> "Once I update to 3.4.x git changes are completely broken. I got it working going back to 3.3.30. Not a single 3.4.x version works for me."  
> — **@ORanuare**, [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777) (20 replies)

> "The Write tool and Web search tool hang indefinitely with relatively small requests."  
> — **@MartyMeh**, [Write tool and Web search hanging indefinitely](https://forum.cursor.com/t/write-tool-and-web-search-hanging-indefinitely/162328) (11 replies)

> "After Cursor performs an in-app update + restart, the restored window comes back in a half-initialized state."  
> — **@sbsUtl**, [Window initialization stalls after auto-update](https://forum.cursor.com/t/bug-window-initialization-stalls-after-auto-update-extension-hosts-spawn-but-never-become-responsive/160630) (8 replies)

**Staff signal:** Dean Rie confirmed `ERROR_EXTENSION_HOST_TIMEOUT` for Write/Web search hangs; team tracking Glass SCM `getGitRoot` returning empty on Windows org repos.

**Actionable insights:**
- Prioritize extension-host health in Glass — many downstream bugs (tools hang, MCP fail, git empty).
- Post-update init stall is a trust-killer; consider blocking Glass restore until ext hosts are responsive.
- PTY leak → IDE crash thread needs visibility in release notes when fixed.

---

## 2. Git / SCM / Branch Picker (8 topics)

**Pain point:** Changes view empty, branch selector stuck on "Loading branches…", repo init loops — especially **WSL/SSH remote hosts** and **Windows**.

**Representative quotes:**

> "In a WSL project, the branch selector stays on 'Loading branches…' forever."  
> — **@Robert_Luo**, [WSL branch list does not load](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) (18 replies)

> "The Changes view can sometimes get stuck on Initialize Repository for a valid or newly created repo on Windows."  
> — Staff confirmation from **@deanrie** on [Changes View stuck](https://forum.cursor.com/t/changes-view-is-stuck-in-initialize-repository/162005)

> "In the Glass sidebar, Remove from Sidebar removes all worktrees and branches linked to the same repo, not just the selected entry."  
> — Reported in [Remove from Sidebar](https://forum.cursor.com/t/remove-from-sidebar-unexpectedly-removes-other-projects-from-the-sidebar/162210) (4 replies); staff: known bug.

**Staff signal:** Known Glass SCM provider bug on Windows — `getGitRoot` returns empty for some workspaces. Git context provider doesn't register on remote extension hosts (WSL/SSH).

**Actionable insights:**
- **#1 Glass blocker for enterprise users** on org repos + Windows.
- Branch picker + Changes view should share a single git-context registration path across local/remote/Glass.
- "Remove from Sidebar" over-deletes — high severity UX bug for multi-worktree users.

---

## 3. Remote / WSL / SSH / Dev Containers (4 topics, high engagement)

**Pain point:** Users expect Glass to work like Editor for remote workflows. It doesn't — dev container install loops, MCP breaks when switching windows, Agents Window fails on WSL.

**Representative quotes:**

> "I get 'Extension Dev Containers is required to open the remote window.' but after reloading I still get the same error."  
> — **@keith-bcr**, [Dev container remotes don't work with Glass](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214) (23 replies)

> "MCP works in Cursor IDE, but breaks after using the Cursor Agents window on the same WSL Remote workspace."  
> — [MCP breaks after switching IDE ↔ Agents window](https://forum.cursor.com/t/mcp-breaks-after-switching-between-cursor-ide-and-agents-window-on-the-same-wsl-remote-workspace/162587) (Jun 6)

> "When connecting over SSH from Windows to a remote Linux machine, the branch selector freezes and the list never loads."  
> — Staff (**@deanrie**) on [Unable to change Branch](https://forum.cursor.com/t/unable-to-change-branch-within-cursor/162359)

**Staff signal:**
- Mohit: Dev Containers/WSL "aren't fully supported in Glass yet" — extension can't activate, install prompt loops.
- Colin: **Fix for dev container install loop coming in Cursor 3.7.**
- Dean Rie: Glass doesn't resolve MCP config for remote workspaces (WSL/SSH) — Editor delegates to remote ext host correctly.

**Actionable insights:**
- Communicate remote-support roadmap clearly — users are attempting production remote workflows today.
- MCP config resolution parity between Editor and Glass is urgent for WSL users who split windows.
- Ship + announce 3.7 dev container fix prominently.

---

## 4. Extensions / LSP Parity (9 topics)

**Pain point:** Glass intentionally replaced the secondary sidebar; users lose Claude Code/OpenAI extension tabs, Quick Fix (Cmd+.), vim ESC, Plan Mode "build in new agent", and LSP features.

**Representative quotes:**

> "VS Code extension no longer shown in secondary sidebar, next to cursor chat tabs. Worked fine on 2.6.22."  
> — **@Bastien_Pape**, [Extension no longer supported in second sidebar](https://forum.cursor.com/t/extension-no-longer-supported-in-second-sidebar/156491) (14 replies)

> "When using planning mode… it was possible to plan and then select to build in a new agent… I can't find it in Cursor IDE and Glass."  
> — **@Waldemar_Neto**, [Plan Mode: build using a new agent removed?](https://forum.cursor.com/t/plan-mode-was-build-using-a-new-agent-removed/161151) (9 replies)

> "Quick Fix (Cmd + .)… is a lifesaver for auto-imports. In the Agents Window it does nothing."  
> — **@oliverkidd**, [Quick Fix useless in Agents Window](https://forum.cursor.com/t/quick-fix-cmd-useless-in-agents-window/162250)

**Staff signal:** Dean Rie — secondary sidebar **intentionally replaced** in Glass 2.7.0; extensions live in Activity Bar / Editor for now. No plan to restore old behavior. LSP parity timeline acknowledged but not committed.

**Actionable insights:**
- Publish a **Glass parity checklist** (what works, what doesn't, workarounds).
- Plan Mode "new agent" and Quick Fix are high-value regressions — consider restoring or documenting alternatives.
- Vim ESC in Glass terminal is a niche but vocal segment.

---

## 5. MCP Integration (4 topics)

**Pain point:** MCP tools hang, don't render elicitation UI, or break when switching between Editor and Agents Window on same remote workspace.

**Representative quotes:**

> "cursor-app-control → move_agent_to_root… hangs indefinitely (never returns)."  
> — **@kevin-reevers_cwgs**, [move_agent_to_root hangs](https://forum.cursor.com/t/cursor-app-control-mcp-tool-move-agent-to-root-hangs-indefinitely-never-returns/162230)

> "MCP elicitation does not render in the Cursor Agents window on macOS."  
> — [MCP elicitation thread](https://forum.cursor.com/t/mcp-elicitation-does-not-render-in-the-cursor-agents-window-on-macos/162243)

**Actionable insights:**
- MCP is critical for power users; Glass-specific MCP server resolution + UI rendering need dedicated QA matrix (local, WSL, SSH, worktrees).

---

## 6. Multi-Window / Split Layout UI (4 topics)

**Pain point:** Focus/defocus causes panel flicker; pinned skills disappear; drag-to-split behavior broken.

**Representative quotes:**

> "In the multi-window Agent layout, dragging the 'New Agent' entry from the left into a split opens a new… [panel closes/reopens on focus change]."  
> — **@OmryA**, [Multi-window split panel flicker](https://forum.cursor.com/t/multi-window-split-agent-right-side-panel-closes-reopens-on-window-focus-change/162434) (4 replies)

> "With 'Pin skill' enabled, skills show as buttons above the prompt input. In a multi-window… [they disappear on window defocus]."  
> — **@OmryA**, [Pinned skill buttons disappear](https://forum.cursor.com/t/multi-window-pinned-skill-buttons-above-prompt-disappear-on-window-defocus/162436)

**Staff signal:** Mohit — known issue on split/multi-window layout; team tracking.

**Actionable insights:**
- Split layout is a differentiator for power users — polish focus/state management before promoting multi-window workflows.

---

## 7. Chat UX / Streaming (3 topics)

**Pain point:** Chat doesn't stick to bottom during streaming; LaTeX double-renders; internal editing traces leak to UI.

**Representative quotes:**

> "While the agent is streaming, the chat can lose its 'stick to bottom' lock when a terminal or code block expands."  
> — Staff (**@mohitjain**) acknowledging known issue, [chat pinned to bottom](https://forum.cursor.com/t/agent-glass-window-chat-does-not-stay-pinned-to-bottom-while-agent-streams-output/162437) — fixes shipping.

> "Cursor shows its internal editing traces on the frontend when answering questions."  
> — **@Hansbrough**, [Editing traces leaking](https://forum.cursor.com/t/editing-traces-leaking/162573) (Jun 6)

**Actionable insights:**
- Streaming scroll lock — team already working; verify fix in latest nightly.
- Editing trace leak is embarrassing UX — treat as P0 polish.

---

## 8. Model Picker / Billing UX (4 topics)

**Pain point:** Usage-limit overlays block AskQuestion prompts; manual model selection overridden; Opus 4.8 snaps back to Composer 2.5.

**Representative quotes:**

> "When the Usage limit reached UI appears, it can render above the agent's AskQuestion multiple-choice prompt."  
> — **@JonEcho**, [Usage limit overlay blocks AskQuestion](https://forum.cursor.com/t/usage-limit-reached-overlay-blocks-askquestion-multiple-choice-prompts/157289) (15 replies)

> "If I choose any model (other than Auto) - Cursor doesn't work and sometimes the UI Jumps."  
> — **@saad**, [Usage-limit breaks manual model selection](https://forum.cursor.com/t/usage-limit-handling-breaks-manual-model-selection-misleading-switched-to-composer-2-5-copy-fallback-fails-ui-spawns-agents/162142)

> "Every time I select Claude Opus 4.8, Cursor immediately switches back to Composer 2.5."  
> — **@ralfzosel**, [Opus 4.8 switches back](https://forum.cursor.com/t/selecting-opus-4-8-switches-back-to-composer-2-5/162565) (Jun 6)

**Actionable insights:**
- Billing UX in Glass agent window needs z-index / dismissibility review — users can't answer agent questions.
- Model picker regressions erode trust in "manual model" selection.

---

## 9. Cloud Agents / Migration (3 topics)

**Pain point:** Can't move cloud agents to local machine; team plugins missing on first cloud run.

**Representative quotes:**

> "Cloud-origin agents have no 'Move to → Machine' option in Agents Window."  
> — [Cloud migration thread](https://forum.cursor.com/t/cloud-origin-agents-have-no-move-to-machine-option-in-agents-window-glass/162470) — staff: only shows when local agent for same repo exists.

> "Entire team plugin is unavailable to cloud agent the first time the agent is run after updating plugins."  
> — **@Kevin_Scott**, [Cloud env team plugins](https://forum.cursor.com/t/cloud-env-is-not-loading-team-plugins-at-all-on-the-first-run-after-plugin-rep/162405)

---

## 10. Feature Requests (from Glass search)

| Request | Topics | Quote |
|---------|--------|-------|
| Open links in Cursor browser by default | 1 (14 replies) | **@Eugen_Konkov**: "Menu should suggest to open link in Cursor browser… when I click links from files or Canvas" |
| Reopen closed canvases | 1 | **@Duc_Trung_Mai**: "After I create a canvas, then I close the canvas file, I don't know where to reopen the canvas." |
| Plan Mode → build in new agent | 1 (9 replies) | **@Waldemar_Neto**: "I can't find it in Cursor IDE and Glass, was it removed?" |
| Per-message Copy in Agent Chat | (agents-window search) | Users want old copy affordance back |

---

## 11. Drag-Drop & Attachments (3 topics)

> "Drag and drop for files and images into chat doesn't work reliably everywhere yet, unlike the regular editor layout."  
> — **@deanrie** (staff), [screenshot drag doesn't attach](https://forum.cursor.com/t/when-i-take-screenshot-using-cmd-shift-4-and-drag-the-image-it-does-not-attach/162357)

---

## User Sentiment Summary

| Sentiment | Approx. share | Notes |
|-----------|---------------|-------|
| Frustrated / blocked | ~60% | Git, remote, hangs — "stops me from using Cursor" common in bug templates |
| Constructive / detailed | ~30% | Long repros, logs, correlation IDs — users want Glass to work |
| Neutral / question | ~10% | "Is this by design?" (editing traces, layout differences) |

**Positive signals (limited):** Users appreciate staff responsiveness and detailed acknowledgments. Colin's 3.7 dev container fix announcement was well-received (+3 likes).

---

## Recommended Priorities (Product)

1. **Ship & communicate 3.7 fixes:** dev container loop, git SCM on Windows org repos, WSL branch picker.
2. **MCP + remote parity:** single config resolution path for Editor vs Glass on WSL/SSH.
3. **Extension host stability:** root cause for Write/Web hang, post-update init stall, MCP timeouts.
4. **Publish Glass parity doc:** secondary sidebar, Quick Fix, LSP, drag-drop, trust prompts.
5. **Billing overlay UX:** never block AskQuestion / agent input.
6. **Multi-window polish:** focus state for split panels and pinned skills.

---

## High-Engagement Threads (reference)

| Replies | Thread |
|--------:|--------|
| 23 | [Dev container remotes don't work with Glass](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214) |
| 20 | [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777) |
| 18 | [WSL branch list does not load](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) |
| 15 | [Usage limit overlay blocks AskQuestion](https://forum.cursor.com/t/usage-limit-reached-overlay-blocks-askquestion-multiple-choice-prompts/157289) |
| 14 | [Open links in Cursor's browser](https://forum.cursor.com/t/open-links-in-cursors-browser/159502) |
| 14 | [Extension no longer in second sidebar](https://forum.cursor.com/t/extension-no-longer-supported-in-second-sidebar/156491) |
| 11 | [Write tool / Web search hanging](https://forum.cursor.com/t/write-tool-and-web-search-hanging-indefinitely/162328) |
