# Cursor Glass — Forum Feedback Report
**Date:** June 10, 2026  
**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass) + `agents-window` tag  
**Scope:** 58 Glass-related topics (82 unique across combined searches), 53 active since June 1

---

## Executive Summary

Glass (Agents Window) feedback is **overwhelmingly bug reports and parity gaps**, not praise. Users want the agent-first layout but are blocked by **remote workspace failures (WSL/SSH/Dev Containers)**, **broken Git/Source Control**, **crashes/OOM with large diffs**, and **missing editor parity** (syntax highlighting, MCP, drag-and-drop, LSP). Cursor staff are actively triaging many threads; several fixes are shipping in **3.7** but users report regressions persisting on latest stable (**3.7.21**).

**Overall sentiment:** Cautiously interested in the product direction, frustrated with reliability — especially on Windows+WSL and remote workflows.

---

## Theme Breakdown

### 1. Remote / WSL / SSH / Dev Containers — 7 topics, ~10+ reporters
**Pain:** Glass does not reliably work with remote extension hosts. Branch picker stuck, workspace root wrong, dev container install loops, MCP breaks when switching windows.

| Topic | Posts | Users |
|-------|-------|-------|
| Dev container remotes don't work with Glass | 23 | 12 |
| Agents Window (still) fails on WSL | 12 | 3 |
| WSL branch list does not load | 20 | 10 |
| Cursor3+Remote ssh degraded performance | 5 | 2 |

**Quotes:**
- @mwjt42: *"It's so disappointing Windows+WSL is clearly not a priority. I would love to use this new setup."*
- @keith-bcr: *"SSH does work, its only dev containers that is failing."*
- @Nolan_Kaplan: *"WSL sessions imported from the editor window are all under 'ubuntu', while the ones opened in agents view are under 'Ubuntu' or wsl.localhost."*
- @deanrie (staff): *"Known bug with the Glass branch switcher on remote extension hosts (WSL/SSH)… git context provider doesn't register in time."*

**Actionable:** Prioritize Glass + remote extension host parity. Branch switcher and workspace root resolution are the #1 remote blockers. Dev container fix was promised for 3.7 — verify rollout and communicate status.

---

### 2. Git / Source Control / Branch / PR — 15 topics, ~28 reporters
**Pain:** Changes pane broken, wrong branch shown, can't open repos, PR workflow broken in Glass.

| Topic | Posts | Users |
|-------|-------|-------|
| Agents Window cannot open Git repository | 11 | 4 |
| Fresh install 3.7 — branch/changes not detected | 3 | 1 |
| PR workflow broken (Mark as Ready) | 3 | 1 |
| Need wrap lines in Changes view | 5 | 4 |

**Quotes:**
- @Hristo_Buyukliev: *"Looks slick, but the 'git diff' pane is completely broken… There are a bunch of changes [not shown]."*
- @codepower: *"Agents Window are unable to open the Git repository—this affects all projects. However, the Editor Window can open it."*
- @scolari: *"Exactly the same issue for me too… I don't get the summary in the chat to review. This needs fixing ASAP!"*
- @mohitjain (staff): *"Known issue with Source Control / Changes pane in Agents Window — fails to load a valid repo and shows wrong branch with 'Failed to load changes.'"*

**Actionable:** Git context provider timing in Glass is a recurring root cause. Fix Changes pane startup race; add wrap-lines in diff view (staff already tracking).

---

### 3. Crashes / OOM / Hangs / Performance — 14 topics, ~31 reporters
**Pain:** Renderer OOM with large uncommitted file counts, agent tools hanging, window init stalls after update.

| Topic | Posts | Users |
|-------|-------|-------|
| RangeError setCardContentReady → renderer crash | 5 | 3 |
| Write tool and Web search hanging indefinitely | 11 | 2 |
| Window init stalls after auto-update | 10 | 2 |
| Glass workspace folders → none + messages dropping | 7 | 3 |

**Quotes:**
- @bratmario: *"Trigger scales with uncommitted-file COUNT loaded by the Glass window… OOM JS stack event with 183 frames for renderer."*
- @MartyMeh: *"Write tool and Web search tool hang indefinitely with relatively small requests."*
- @zendesk_kk: *"Workspace folders silently drop to none mid-chat… agent chat messages dropping mid-session."*
- @dfel: *"This single issue is keeping me away from using the Agent window."* (re: syntax, but reflects performance/UX blocker pattern)

**Actionable:** Cap/lazy-load uncommitted changes in Glass. Investigate setCardContentReady array length bug. Post-update extension host race needs monitoring on 3.7.x.

---

### 4. MCP / Extensions / LSP Parity — 8 topics, ~23 reporters
**Pain:** Syntax highlighting broken, MCP config not resolved on remote, extensions don't work same as Editor.

| Topic | Posts | Users |
|-------|-------|-------|
| Agents Window syntax highlighting broken | 20 | 13 |
| MCP breaks switching IDE ↔ Agents on WSL | 2 | 1 |
| MCP Apps no user text inputs | 3 | 1 |
| Quick Fix useless in Agents Window | 4 | 1 |

**Quotes:**
- @munchkin: *"Syntax highlighting is completely broken for certain languages [in Agents Window]."*
- @dfel: *"I work in a big Vue project, and not having syntax highlighting is a really bad experience."*
- @deanrie: *"In Agents Window Glass file viewer, syntax highlighting based on file extensions doesn't apply."*
- @deanrie: *"Agents Window doesn't correctly resolve MCP config for remote workspaces yet (WSL and SSH)."*

**Actionable:** Extension/LSP parity is a adoption gate. Users explicitly run Editor + Glass side-by-side as workaround — document this until parity lands.

---

### 5. UI / Layout / Multi-window — 13 topics, ~15 reporters
**Pain:** Multi-window split re-layout on focus, drag-and-drop broken, sidebar issues, some users want to disable Glass.

| Topic | Posts | Users |
|-------|-------|-------|
| Multi-window split panel closes on focus | 4 | 2 |
| Pinned skill buttons disappear on defocus | 3 | 2 |
| Screenshot drag-to-chat broken | 2 | 1 |
| Permanently Disable Agents Window? | 3 | 1 |

**Quotes:**
- @OmryA: *"Right side panel closes and then reopens on window focus change, causing constant re-layout."*
- @Sehaj_8: *"Screenshot using cmd+shift+4 and drag… does not attach to agent chat."*
- @DougWare: *"I hate it, and if I accidentally open it, it closes the editor I actually use."*
- @deanrie: *"Drag and drop for files and images into chat doesn't work reliably everywhere yet in Glass."*

**Actionable:** Stabilize multi-window focus handling. Ship drag-and-drop parity. Consider clearer opt-out / coexistence docs for Editor-only users.

---

### 6. Cloud Agents Integration — 7 topics, ~8 reporters
**Pain:** Cloud agents invisible in Glass sidebar, branch choice ignored, terminal not loading, move-to-machine missing.

| Topic | Posts | Users |
|-------|-------|-------|
| Cloud Agents don't show in recent sidebar | 22 | 3 |
| Build in Cloud doesn't respect branch | 1 | 1 |
| Cloud agents in IDE but not Agents Window | 3 | 1 |
| Terminal for cloud agents not loading | 3 | 1 |

**Quotes:**
- @MishaTheMisha: *"Agents launched in Cloud via mobile app or Chrome do not appear in Cursor IDE's Agents sidebar."*
- @ryanw: *"I'm so frustrated. Just burned like $50-100… Build in Cloud doesn't respect branch choice."*
- @DavidClark314: *"Hit Build… changes view for just a second then bounces back to plan."*

**Actionable:** Unify cloud agent discovery across web/mobile/desktop Glass. Fix branch selection for cloud builds. High revenue impact (@ryanw).

---

### 7. Feature Requests — 11 topics, ~12 reporters
**Top asks:**
- Show workspace **display name** in agent history, not relative paths (@leeeco610, @Elling_Hofland — 7 posts, 3 users)
- **Wrap lines** in Changes/PR view (@alexandrosandre — staff tracking)
- **Per-message Copy** in agent chat (@FaizanM, @Tom_Coustols)
- **Commit history** view in Glass
- Sort workspaces by activity
- @sbsUtl: *"Seems like a simple quick win… willing to help if you open source the glass codebase"*

**Actionable:** Workspace naming in sidebar is a quick UX win with strong +1s. Per-message copy is a regression from old UI.

---

### 8. Chat / Agent UX — 17 topics, ~15 reporters
- Chat not pinned to bottom during agent streaming
- Context usage report missing/hidden
- 222 agent transcripts on disk but sidebar empty (@Jason_Lin)
- LaTeX rendering broken in agent chat
- "Add to Chat" from terminal not working (12 posts)

---

## User Sentiment

| Signal | Count (of 58 topics) |
|--------|---------------------|
| Clearly negative tone in title/excerpt | ~17 |
| Mixed (likes UI, reports bugs) | ~2 |
| Neutral/technical reports | ~39 |

**Patterns:**
- Users **want** Glass ("looks slick", "would love to use this setup") but **can't adopt** due to blockers
- **WSL/Windows** users feel deprioritized
- Staff responsiveness is appreciated (@mohitjain, @deanrie actively engaging)
- Frustration spikes when bugs cost money (cloud branch mismatch)

---

## Staff-Confirmed Known Issues (actively tracked)

1. Glass branch switcher stuck on WSL/SSH — no ETA on latest 3.7.21
2. Source Control / Changes pane startup failure
3. Syntax highlighting missing in Glass file viewer
4. MCP config not resolved for remote workspaces in Glass
5. Drag-and-drop to chat unreliable in Glass
6. Extension host isolation race when Editor + Glass run together
7. Dev container fix shipping in 3.7
8. Agent execution timeout on untrusted workspaces — fixed in 3.7

---

## Recommended Priorities

1. **P0 — Remote parity:** WSL/SSH branch picker, workspace root, dev containers, MCP on remote
2. **P0 — Git/Changes:** Fix Changes pane load race; repo open failures
3. **P1 — Stability:** OOM on large diffs; post-update extension host stall; message dropping
4. **P1 — Cloud:** Sidebar visibility; branch respect for Build in Cloud
5. **P2 — Parity UX:** Syntax highlighting, drag-and-drop, per-message copy, wrap lines
6. **P2 — Multi-window:** Focus/reflow bugs in split layout

---

*Generated by Cursor automation from public forum data.*
