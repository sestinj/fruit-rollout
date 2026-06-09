# Cursor Glass — Forum Feedback Report

**Date:** June 9, 2026  
**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass)  
**Scope:** 50 topics (latest activity through Jun 9, 2026)  
**Product:** Glass = Cursor's Agents Window layout (`Layout: glass`)

---

## Executive Summary

Glass adoption is growing, but forum feedback clusters around **remote development parity** (WSL, SSH, dev containers), **git/SCM reliability**, **MCP integration**, and **UI stability**. Cursor staff (@deanrie, @Colin, @mohitjain) are actively responding and several fixes are targeted for **Cursor 3.7**, but many users still treat Glass as secondary to the classic Editor window.

**Overall sentiment:** Mixed-to-frustrated. Power users want Glass as their primary workspace; blockers on remote workflows and git are the loudest pain points. Users appreciate staff responsiveness but want clearer ETAs and workarounds documented in-product.

---

## Theme Breakdown

### 1. Remote Workspace / Dev Containers / SSH / WSL
**6 topics · ~45 posts · ~15+ unique reporters**

The dominant theme. Staff refer to a shared root cause: the **"Glass root workspace problem"** — Glass doesn't correctly resolve workspace context for remote connection types.

| Topic | Posts | Issue |
|-------|-------|-------|
| [Dev container remotes don't work with Glass](https://forum.cursor.com/t/156214) | 23 | Dev Containers install loop; fix promised in 3.7 |
| [MCP breaks after switching IDE ↔ Agents window on WSL](https://forum.cursor.com/t/162587) | 2 | MCP config resolves from local host, not remote |
| [Unable to change Branch within Cursor](https://forum.cursor.com/t/162359) | 2 | Branch selector freezes over SSH (Windows → Linux) |
| [Remote-SSH extension prompt loop on macOS 26](https://forum.cursor.com/t/160607) | 6 | Same bug class as Glass root workspace |
| [Unable Agent window on remote container](https://forum.cursor.com/t/156847) | 4 | Dev container install loop |
| [Agents unable to read terminal output](https://forum.cursor.com/t/162344) | 2 | Terminal/sandbox on Windows |

**Key quotes:**
> "This is a known limitation in Glass Alpha. Remote connection types like Dev Containers and WSL aren't fully supported in Glass yet." — @mohitjain ([topic 156214](https://forum.cursor.com/t/156214))

> "Agents Window (Glass) doesn't correctly resolve the MCP config for remote workspaces yet (WSL and SSH)." — @deanrie ([topic 162587](https://forum.cursor.com/t/162587))

> "Thanks Mohit may be useful to have the tooltip indicate that instead of prompting for an action that won't fix it!" — @keith-bcr ([topic 156214](https://forum.cursor.com/t/156214))

**Staff status:** Dev container fix in 3.7; WSL/SSH root workspace still tracked, no ETA.

---

### 2. Git / SCM / Changes Panel
**2 topics · ~23 posts · ~10+ reporters**

High-impact, org-blocking regressions in the Glass SCM provider.

| Topic | Posts | Issue |
|-------|-------|-------|
| [Broken git changes in 3.4.x](https://forum.cursor.com/t/160777) | 20 | Empty Changes panel; spinner forever |
| [PR workflow broken (Mark as Ready)](https://forum.cursor.com/t/162393) | 3 | GitHub PR actions fail in Glass |

**Key quotes:**
> "Once I update to 3.4.x git changes are completely broken… Not a single 3.4.x version works for me." — @ORanuare ([topic 160777](https://forum.cursor.com/t/160777))

> "This looks like a Windows-only bug in the Glass SCM provider. For some workspaces it doesn't pick up the cwd, so getGitRoot returns empty." — @deanrie ([topic 160777](https://forum.cursor.com/t/160777))

**Staff status:** Known regression; passed to Glass team.

---

### 3. MCP Integration Gaps
**5 topics · ~15 posts · ~8 reporters**

MCP is critical for agent power users; Glass lags Editor on remote MCP resolution and UI rendering.

| Topic | Posts | Issue |
|-------|-------|-------|
| [MCP breaks on WSL when switching windows](https://forum.cursor.com/t/162587) | 2 | Stale per-workspace MCP binding |
| [MCP elicitation does not render](https://forum.cursor.com/t/162243) | 2 | User input prompts invisible |
| [move_agent_to_root hangs](https://forum.cursor.com/t/162230) | 3 | MCP tool never returns |
| [move_agent_to_root fails in worktrees](https://forum.cursor.com/t/159576) | 5 | Git worktree edge case |
| [MCP Apps don't support user text inputs](https://forum.cursor.com/t/162670) | 3 | Missing input UI |

**Key quote:**
> "You laid everything out really well, down to cache locations and workarounds." — @deanrie acknowledging detailed user report ([topic 162587](https://forum.cursor.com/t/162587))

---

### 4. Chat & Message Reliability
**6 topics · ~20 posts · ~12 reporters**

Users lose trust when chat state desyncs mid-session.

| Topic | Posts | Issue |
|-------|-------|-------|
| [Workspace folders → none + messages dropping](https://forum.cursor.com/t/161190) | 7 | macOS; UI rendering vs agent process |
| [Chat doesn't stay pinned to bottom](https://forum.cursor.com/t/162437) | 3 | Scroll lock lost during streaming |
| [Chat-window "Something went wrong"](https://forum.cursor.com/t/162769) | 1 | AgentPanel failure on open |
| [Agent execution timeout](https://forum.cursor.com/t/161124) | 3 | deadline_exceeded |
| [Agent Execution Timed out (Nightly)](https://forum.cursor.com/t/162490) | 2 | Untrusted workspace |
| [PING timed out errors](https://forum.cursor.com/t/162558) | 4 | Connection failures |

**Key quotes:**
> "Three connected symptoms… Workspace folders silently drop to none mid-chat… Agent chat messages stop arriving." — @zendesk_kk ([topic 161190](https://forum.cursor.com/t/161190))

> "You're right that the on-disk transcript surviving is the key diagnostic clue — it confirms the issue is in the UI rendering layer, not the agent process itself." — @mohitjain ([topic 161190](https://forum.cursor.com/t/161190))

> "While the agent is streaming, the chat can lose its 'stick to bottom' lock when a terminal or code block expands." — @mohitjain ([topic 162437](https://forum.cursor.com/t/162437))

**Staff status:** Message rendering fixes shipped in 3.6.x; workspace-folder bug still open. Agent timeout fix in 3.7.

---

### 5. Extension / LSP / Syntax Parity
**3 topics · ~27 posts · ~8 reporters**

Glass file viewer doesn't load extension grammars; blocks language-specific workflows.

| Topic | Posts | Issue |
|-------|-------|-------|
| [Syntax highlighting broken in Agents Window](https://forum.cursor.com/t/156630) | 20 | Vue, Terraform, etc. |
| [Quick Fix useless in Agents Window](https://forum.cursor.com/t/162250) | 4 | No LSP in Glass |
| [Markdown preview corrupts formatting](https://forum.cursor.com/t/162540) | 2 | Bold/code order |

**Key quotes:**
> "This single issue is keeping me away from using the Agent window. I work in a big Vue project." — @dfel ([topic 156630](https://forum.cursor.com/t/156630))

> "Syntax highlighting from extensions… doesn't always load correctly in the Agents Window." — @deanrie ([topic 156630](https://forum.cursor.com/t/156630))

---

### 6. Multi-Window & Layout UX
**4 topics · ~27 posts · ~6 reporters**

Split-window and overlay polish issues affect daily-driver adoption.

| Topic | Posts | Issue |
|-------|-------|-------|
| [Usage limit overlay blocks AskQuestion](https://forum.cursor.com/t/157289) | 15 | Glass-specific; Editor handles correctly |
| [Pinned skills disappear on defocus](https://forum.cursor.com/t/162436) | 3 | Layout shift |
| [Split panel closes on focus change](https://forum.cursor.com/t/162434) | 4 | Constant re-layout |
| [Remove from Sidebar removes wrong projects](https://forum.cursor.com/t/162210) | 5 | Removes all worktrees for repo |

**Key quote:**
> "It didn't happen in editor view. It's specific to the new Agents window." — @JonEcho on usage-limit overlay ([topic 157289](https://forum.cursor.com/t/157289))

---

### 7. Agent Behavior & Safety
**4 topics · ~20 posts · ~8 reporters**

Serious trust issues when agents act after user stops them.

| Topic | Posts | Issue |
|-------|-------|-------|
| [Agent uncontrollable after stop; commits code](https://forum.cursor.com/t/162740) | 2 | Safety/refund request |
| [Composer spawning wrong subagents](https://forum.cursor.com/t/162732) | 4 | Opus 4.8 despite Composer 2.5 preset |
| [Cursor keeps deleting half my code](https://forum.cursor.com/t/162296) | 11 | Checkpoint/undo issues |
| [Usage-limit breaks model selection](https://forum.cursor.com/t/162142) | 4 | Spawns agents, misleading copy |

**Key quote:**
> "Even after a prompt has already been stopped, the Agent may start running again on its own, continue modifying files… and in some cases even commit code." — @b1ncer ([topic 162740](https://forum.cursor.com/t/162740))

> "I have already submitted a refund request… the product is completely unusable for me." — @b1ncer ([topic 162740](https://forum.cursor.com/t/162740))

---

### 8. Performance, Hangs & Crashes
**5 topics · ~25 posts · ~10 reporters**

| Topic | Posts | Issue |
|-------|-------|-------|
| [Write tool & Web search hanging](https://forum.cursor.com/t/162328) | 11 | Extension host timeout |
| [PTYs never closed → IDE crash](https://forum.cursor.com/t/162433) | 2 | Resource leak |
| [Tab suggestions 3s delay](https://forum.cursor.com/t/162794) | 2 | Post-3.7 regression |
| [Window init stalls after update](https://forum.cursor.com/t/160630) | 8 | Extension host unresponsive |
| [Background shell dies before /loop ticks](https://forum.cursor.com/t/162544) | 4 | Monitored loops |

**Key quote:**
> "The agent execution provider did not respond in time. This may indicate the extension host…" — @heaneyben ([topic 162328](https://forum.cursor.com/t/162328))

---

### 9. Feature Requests & Community Contributions
**6 topics · ~35 posts · ~10 reporters**

| Topic | Posts | Request |
|-------|-------|---------|
| [Show workspace display name in sidebar](https://forum.cursor.com/t/158419) | 7 | Basename instead of truncated paths |
| [Nightly cursor should run nightly agents](https://forum.cursor.com/t/161522) | 8 | Version parity |
| [Cloud agents: Move to Machine handoff](https://forum.cursor.com/t/162470) | 4 | Local handoff missing |
| [How to open previously created canvases](https://forum.cursor.com/t/162242) | 4 | Canvas discoverability |
| [Screenshot drag-drop to chat](https://forum.cursor.com/t/162357) | 2 | macOS cmd+shift+4 |
| [Open links in Cursor's browser](https://forum.cursor.com/t/159502) | 14 | Browser setting visibility |

**Key quotes:**
> "Seems like a simple quick win with a lot of value… you are willing to open source the glass codebase" — @sbsUtl ([topic 158419](https://forum.cursor.com/t/158419))

> "Four different workspaces show the same truncated label… impossible to tell which project is which." — @deanrie summarizing request ([topic 158419](https://forum.cursor.com/t/158419))

---

### 10. Cloud Agents & Plugins
**4 topics · ~12 posts**

| Topic | Issue |
|-------|-------|
| [Cloud agent planning can't build plan](https://forum.cursor.com/t/158655) | Build button bounces back to plan |
| [Cloud env not loading team plugins](https://forum.cursor.com/t/162405) | First run after repo change |
| [Self-hosted runner not eligible in macOS app](https://forum.cursor.com/t/162209) | Pool mode workaround |

---

## User Sentiment Summary

| Sentiment | Indicators | Est. users |
|-----------|------------|------------|
| **Frustrated / blocked** | Git broken, remote dev loops, agent safety, refund requests | ~15–20 |
| **Cautiously optimistic** | Acknowledges 3.7 fixes, waits for resolution | ~10–15 |
| **Constructive** | Detailed repro steps, workarounds, offers to contribute | ~8–10 |
| **Blocked from adoption** | "Keeping me away from Agent window" (syntax), classic-mode workaround | ~5–8 |

Staff tone is empathetic and technical; users value transparency but fatigue from "known limitation" without ETAs.

---

## Actionable Insights (Priority Order)

1. **Ship & loudly communicate Cursor 3.7 fixes** — dev container loop, agent execution timeouts, partial message rendering. Users on 3.6.31 still hit fixed bugs.

2. **Unify "Glass root workspace" fix** — Single underlying issue drives WSL MCP, SSH branch picker, Remote-SSH loops, and dev containers. Fixing this unlocks the largest complaint cluster.

3. **Windows Glass SCM provider** — `getGitRoot` empty cwd is org-blocking. 20-post thread with downgrade-to-3.3.30 workaround.

4. **In-product limitation callouts** — When Dev Containers/WSL aren't supported, don't show install prompts that loop. @keith-bcr's feedback is directly actionable.

5. **MCP remote parity** — Document Editor↔Glass switching workaround; fix stale MCP binding for WSL/SSH.

6. **Extension/LSP roadmap for Glass** — Syntax highlighting and Quick Fix gaps prevent Vue/enterprise adoption. @dfel represents a segment that won't switch windows.

7. **Multi-window & overlay polish** — Usage-limit overlay and split-panel focus bugs are Glass-specific regressions vs Editor.

8. **Agent safety post-stop** — @b1ncer's refund thread is high-severity; needs triage visibility beyond bug reports.

9. **Low-effort UX wins** — Workspace basename in sidebar (7-post feature request); community willing to contribute if Glass were open-source.

---

## Methodology

- Fetched Discourse search API: `search.json?q=glass` → 50 topics, sorted by latest post
- Read full post content for top 10 threads by engagement
- User counts are estimated from topic `posts_count`, `reply_count`, and unique reporters in sampled threads
- Tagged `glass` search captures topics mentioning Glass layout in version info or discussion, not only `tag:glass` (1 closed topic)
