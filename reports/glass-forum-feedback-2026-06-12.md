# Cursor Glass Forum Feedback Report

**Generated:** 2026-06-12  
**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass)  
**Scope:** 50 matching topics (33 posted since Jun 5, 2026) · 48 unique reporters

---

## Executive Summary

Glass/Agents Window feedback is **predominantly negative**. The recurring pattern is: *works in the classic editor, broken in Glass*. Users report git/workspace binding failures, remote dev gaps (WSL/SSH/dev containers), chat UX friction on long sessions, and performance/stability issues. Staff (primarily `@deanrie`, `@kevinn`, `@mohitjain`) are actively responding and acknowledging many issues as known bugs or regressions.

**Highest-engagement thread:** [WSL branch list does not load](https://forum.cursor.com/t/159097) — **25 replies**, still open.

---

## Themes

### 1. Workspace & Git Integrity — 10 topics, 10 users

| User | Quote | Thread |
|------|-------|--------|
| @zendesk_kk | "Workspace folders silently drop to none mid-chat… agent chat messages dropping mid-session" | [Glass 3.4.17 workspace bug](https://forum.cursor.com/t/161190) |
| @Dan_Webb | Changes pane permanently "Failed to load changes" — review component runs git with dead cwd | [Failed to load changes](https://forum.cursor.com/t/162978) |
| @wang_lao | Explorer shows empty folder after directory rename + .gitignore change (files exist on disk) | [Explorer cache bug](https://forum.cursor.com/t/162983) |
| @Robert_Luo | WSL branch list does not load, cannot use "Link to master" | [WSL branches — 25 replies](https://forum.cursor.com/t/159097) |
| @raz-drift | Archived filter regression: can't view archived + active agents together | [Archived regression](https://forum.cursor.com/t/162995) |

**Staff response (archived regression):** "This is a regression… We've reproduced it and logged it with the team." — @kevinn

**Staff response (explorer):** "Known bug. The file tree in the Agents Window Glass can sometimes cache an empty or outdated directory listing after a spike of file system events." — @deanrie

---

### 2. Memory, Performance & Stability — 8 topics, 8 users

| User | Quote | Thread |
|------|-------|--------|
| @oneadam007 | Critical memory leak in Cursor sandbox Python process after MCP/tool failure | [Sandbox memory leak](https://forum.cursor.com/t/163031) |
| @sbsUtl | Window initialization stalls after auto-update — extension hosts spawn but never become responsive | [Post-update stall](https://forum.cursor.com/t/160630) |
| @162101 | RangeError crash during agent-loop; trigger scales with uncommitted-file COUNT | [Renderer crash](https://forum.cursor.com/t/162101) |
| @162897 | OOM — memory and CPU spike immediately on launch | [OOM on launch](https://forum.cursor.com/t/162897) |
| @162433 | PTYs are never closed, eventually causes IDE crash | [PTY leak](https://forum.cursor.com/t/162433) |

**Staff response (post-update):** "Known bug. Extension hosts occasionally fail to initialize after startup (particularly after in-app updates)." — @deanrie

---

### 3. Chat & Agent UX — 6 topics, 5 users

| User | Quote | Thread |
|------|-------|--------|
| @Richard_Roe | "No find/search in chat — Cmd+F often doesn't work… re-asking and burning credits" | [No chat search](https://forum.cursor.com/t/163076) |
| @Yang_Yichen | "Model's reply often stops after only a few lines… message doesn't actually send" — marks Cursor unusable | [Conversation cuts off](https://forum.cursor.com/t/163100) |
| @raz-drift | Archived moved into Status filter — exclusive view hides active agents | [Archived regression](https://forum.cursor.com/t/162995) |
| @leeeco610 | "Simple quick win" — show workspace display name in chat history sidebar, not relative paths | [Display name FR](https://forum.cursor.com/t/158419) |
| @mohitjain | Chat does not stay pinned to bottom while agent streams output | [Scroll pinning](https://forum.cursor.com/t/162437) |

**Staff response (stream cuts):** "Known class of bugs… unstable or proxied connection that drops a long-lived stream mid-way." — @deanrie

---

### 4. Remote Dev (WSL / SSH / Dev Containers) — 4+ topics, 4+ users

| User | Quote | Thread |
|------|-------|--------|
| @Robert_Luo | Branch picker stuck on "Loading branches…" on WSL | [WSL branches — 25 replies](https://forum.cursor.com/t/159097) |
| @Minghe_Huang | Remote-SSH: "agent execution provider did not respond in time" | [SSH agent failure](https://forum.cursor.com/t/162771) |
| @manhmaluc | MCP breaks after switching between Cursor IDE and Agents window on WSL | [MCP on WSL](https://forum.cursor.com/t/162587) |
| @keith-bcr | Dev container remotes don't work with Glass — install loop | [Dev containers](https://forum.cursor.com/t/156214) |

**Staff response (WSL branches):** "Known bug with the Glass branch switcher on remote extension hosts like Remote-SSH and WSL." — @deanrie

**Staff response (MCP/WSL):** "Known limitation. Agents Window (Glass) doesn't correctly resolve the MCP config for remote workspaces yet (WSL and SSH)." — @deanrie

---

### 5. Terminal Workflow — 2 topics, 2 users

| User | Quote | Thread |
|------|-------|--------|
| @high_byte | "Please make the terminal in Agents Window a first-class citizen!… CMD+K does not work… cannot window split" | [Terminal FR](https://forum.cursor.com/t/163044) |
| @sergey-ltk | Background shell for /loop dies before first sleep interval fires | [/loop shell dies](https://forum.cursor.com/t/162544) |

**Staff response:** "Intentional change… Cmd+K disabled on purpose… window splitting in the Glass terminal isn't supported. Glass tiling is built around agent chats, not terminals." — @deanrie

---

### 6. Model Selection & Billing — 6 topics, 6 users

| User | Quote | Thread |
|------|-------|--------|
| @Dev4YM | SDK reports composer-2.5 but Usage Dashboard bills composer-2.5-fast — "wastes a lot" | [SDK billing mismatch](https://forum.cursor.com/t/163046) |
| @Sergio_Agosti | Usage Summary set to "Always" doesn't show in Glass | [Usage summary bug](https://forum.cursor.com/t/162948) |
| @162565 | Selecting Opus 4.8 switches back to Composer 2.5 | [Model reverts](https://forum.cursor.com/t/162565) |
| @162732 | Composer 2.5 preset spawns Opus 4.8 Max subagents | [Subagent model mismatch](https://forum.cursor.com/t/162732) |

---

### 7. Agent Execution & Safety — 3 topics, 3 users

| User | Quote | Thread |
|------|-------|--------|
| @b1ncer | "Serious Agent safety issue… acting uncontrollably after prompts are stopped, modifying files and even committing code" | [Runaway agent](https://forum.cursor.com/t/162740) |
| @Sufyan_Zeroual | Agent execution timeout (deadline_exceeded) on Glass | [Execution timeout](https://forum.cursor.com/t/161124) |

---

### 8. Cloud Agents & Automations — 3 topics, 3 users

| User | Quote | Thread |
|------|-------|--------|
| @Thomas_Valadez | Automations/Web Agents unable to access GitHub Org repositories | [Org repo access](https://forum.cursor.com/t/162962) |
| @ryanw | "Build in Cloud" doesn't respect branch choice | [Branch choice bug](https://forum.cursor.com/t/162932) |
| @jbescoyez | Cloud-origin agents have no "Move to → Machine" option | [No local handoff](https://forum.cursor.com/t/162470) |

---

### 9. Editor Parity & Polish — 7 topics, 7 users

Notable: syntax highlighting broken in Agents Window file viewer (20-reply thread), Cursor Tab ~3s delay after 3.7 update, markdown preview corrupts formatting, Design Mode lasso bug.

---

### 10. Multi-Window Layout — 2 topics, 1 user (@OmryA)

Pinned skill buttons disappear on window defocus; right panel closes/reopens on focus change causing constant re-layout.

---

## Feature Requests (Explicit)

1. **Terminal as first-class citizen** — @high_byte (2 posts)
2. **In-chat search + Q&A visual separation** — @Richard_Roe
3. **Workspace display names in agent sidebar** — @leeeco610 ("simple quick win with a lot of value")
4. **View archived + active agents together** — @raz-drift (regression from prior behavior)

---

## User Sentiment

| Sentiment | Count | Notes |
|-----------|-------|-------|
| Strongly negative / blocking | ~12 | "unusable", "critical", "regression", "completely unusable" |
| Frustrated but constructive | ~25 | Detailed repro steps, workarounds documented |
| Neutral / informational | ~8 | Version info, connectivity questions |
| Positive | ~2 | Cloud handoff workaround "worked well"; staff transparency appreciated |

**Common frustration phrase:** "Works in editor window, broken in Glass/Agents window."

---

## Actionable Insights

### P0 — Fix before promoting Glass as default

1. **Workspace/git binding** — "Failed to load changes", workspace folders → none, stale explorer after FS events. Users rely on Reload Window workaround. Undermines Glass as primary workspace.
2. **Remote dev parity** — WSL branch picker (25-reply thread), MCP on WSL/SSH, dev containers. Glass is unusable for remote-first workflows.

### P1 — High-impact UX

3. **Chat UX for long sessions** — In-chat search, clear Q&A separation, fix stream truncation. Users re-ask questions and burn credits.
4. **Memory/performance** — OOM on launch, PTY leaks, sandbox Python leak post-MCP failure, renderer crashes scaling with uncommitted file count.

### P2 — Regressions & transparency

5. **Archived filter regression** — Staff reproduced; restore independent archived toggle.
6. **Billing/model transparency** — SDK composer-2.5 vs composer-2.5-fast billing; Opus selection reverting; Usage Summary ignored in Glass.
7. **Terminal workflow gap** — Either invest in terminal parity or clearly communicate editor-window fallback path.

### P3 — Polish

8. **Multi-window focus bugs** — Layout shifts on defocus affect split-agent power users.
9. **Syntax highlighting in Glass file viewer** — 20-reply thread, extension-based highlighting not applying.

---

## Staff-Acknowledged Known Issues (sample)

- Archived filter regression — reproduced (@kevinn)
- Explorer cache after FS events — known bug (@deanrie)
- WSL/SSH branch picker — known bug (@deanrie)
- MCP on remote in Glass — known limitation (@deanrie)
- Terminal Cmd+K/splitting — by design (@deanrie)
- Cloud agent plan→build loop — known bug (@deanrie)
- Post-update extension host stall — known bug (@deanrie)
- Agent execution timeout on untrusted workspace — fix in 3.7 (@deanrie)
