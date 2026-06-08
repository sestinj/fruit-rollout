# Cursor Glass — Forum Feedback Report
**Date:** June 8, 2026  
**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass) + `tag:agents-window`  
**Scope:** 79 unique topics, ~400+ posts (Apr–Jun 2026)

---

## Executive Summary

Glass (Agents Window) feedback is **heavily bug-driven**, with remote/dev-container support as the top migration blocker. Users appreciate staff responsiveness but frustration is high where Glass lacks Editor parity. Several fixes are shipping in **Cursor 3.7** (dev containers, untrusted workspace timeouts, MCP remote config).

**Overall sentiment:** Mixed-to-negative among power users blocked on remote workflows; cautiously positive where staff confirm fixes and workarounds exist.

---

## Theme Breakdown

### 1. Remote / Dev Containers / WSL (10 topics, ~70 posts, 19+ unique reporters)

**Pain point:** Glass cannot reliably open dev containers or WSL workspaces. Users get an infinite "Install Dev Containers extension" prompt loop. SSH works; dev containers do not.

**User sentiment:** Strong blocker language — teams refusing to migrate.

**Quotes:**
- @love_chaos: *"Dev container support is a hard blocker for us to migrate to the new UI. Our team relies on dev containers heavily… until that's supported we're stuck on the current UI."*
- @mwjt42: *"It's so disappointing Windows+WSL is clearly not a priority. I would love to use this new setup."*
- @keith-bcr: *"SSH does work, its only dev containers that is failing."*

**Staff status:** Fix for dev container install loop coming in **3.7** (@Colin). WSL still tracked. Misleading install prompt flagged for UX fix.

---

### 2. Git / SCM / Changes Panel (4 topics, ~40 posts, 9+ reporters)

**Pain point:** Changes/Diff panel empty or spinner forever in Glass, especially on **org-owned repos** (Windows). Editor layout SCM works fine.

**Quotes:**
- @ORanuare: *"Once I update to 3.4.x git changes are completely broken… Not a single 3.4.x version worked."*
- @scolari: *"Exactly the same issue for me too, which is super annoying, as it also means I don't get the summary in the chat to review. This needs fixing ASAP!"*
- @hansp27: *"I only have personal repos, and any one I open shows the same empty screen in the source control tab in the agents window."*

**Staff status:** Known Windows-only Glass SCM bug (`getGitRoot` returns empty). Actively tracked, no ETA.

---

### 3. Cloud Agents Sync / Visibility (5 topics, ~46 posts, 7+ reporters)

**Pain point:** Agents created on web/mobile don't appear in Glass sidebar. "Move to Machine" missing for cloud-origin agents.

**Quotes:**
- @MishaTheMisha: *"Agents launched in Cloud via the Cursor mobile app or via Chrome browser do not appear in Cursor IDE's Agents sidebar."*
- @harryfear: *"Web created agent sessions don't sync into macOS Cursor."*
- @fgbins: *"Cloud Desktop in Cursor Desktop app keeps loading and now i cannot access the terminal."*

**Staff status:** Pagination fix shipped (3.2.x) but partial — some sessions still don't sync. Under investigation.

---

### 4. Syntax Highlighting / LSP (1 topic, 19 posts, 12+ reporters)

**Pain point:** Extension grammars not registered in Glass file viewer — Vue, Twig, Elixir, Terraform, OpenTofu all render as plain grey text. No Cmd+click navigation.

**Quotes:**
- @dfel: *"This single issue is keeping me away from using the Agent window. I work in a big Vue project, and not having the syntax highlighting is a really bad experience."*
- @Egor1: *"Not having syntax highlighting is a really bad experience. Not to mention the inability to navigate functions via Cmd+click."*
- @raz-drift (Jun 8): *"OpenTofu .tofu files have no syntax highlighting in the Agents Window's Files/Changes view."*

**Staff status:** Known bug, cases added to tracker. **No ETA.** Users told to use Editor Window for LSP work.

---

### 5. MCP in Glass (5 topics, ~16 posts, 5+ reporters)

**Pain point:** MCP config not resolved for remote workspaces (WSL/SSH). MCP apps lose focus; `move_agent_to_root` hangs; MCP Apps don't support text inputs.

**Quotes:**
- @deanrie (staff): *"Agents Window (Glass) doesn't correctly resolve the MCP config for remote workspaces yet (WSL and SSH)."*
- @Cameron_Yick: *"MCP apps lose focus as soon as you start typing inside them, the focus is transferred to the message box."*

**Staff status:** Remote MCP resolution tracked; no ETA.

---

### 6. Chat / Streaming UI (2 topics, ~13 posts, 6+ reporters)

**Pain point:** Chat loses "stick to bottom" during agent streaming; Write/Web search tools hang; messages drop mid-session ("workspace folders changed to none").

**Quotes:**
- @OmryA: *"When an agent session is producing output, the view does not stick to the bottom — new output lands below the fold."*
- @MartyMeh: *"The Write tool and Web search tool hang indefinitely with relatively small requests."*

**Staff status:** 3.6.x fixes targeted message-rendering/Changes tab. Stick-to-bottom actively being worked on. Workspace-folder-drop still occurring on 3.6.31 per @OmryA (Jun 8).

---

### 7. Agent Timeout / Execution (6 topics, ~21 posts, 5+ reporters)

**Pain point:** `deadline_exceeded`, agent execution provider failures, extension host timeouts, background shell loops dying.

**Quotes:**
- @Sufyan_Zeroual: *"The Cursor AI agent fails to execute requests and times out with 'deadline_exceeded'."*
- @Evgenij_Zhukov: *"Agent Window fails in Dev Container with ERROR_EXTENSION_HOST_TIMEOUT, while normal Editor Window works."*

**Staff status:** Untrusted workspace timeout fix in **3.7**. Extension host init actively worked on.

---

### 8. UI Preferences / Forced Agents Window (2 topics, ~23 posts, 5+ reporters)

**Feature request / pain point:** Users want default Editor view; secondary sidebar removed; extensions (Claude Code, OpenAI) moved to panel system.

**Quotes:**
- @Nibz: *"Can't we at least have a setting to chose our default view? I've tried it, but I just don't have any need for it."*
- @deanrie (staff): *"We're not planning to bring back the old behavior… the secondary sidebar was intentionally replaced with the new panel system."*

**Workaround:** `cursor . --classic` for Editor-first launch.

---

### 9. Usage Limit Overlay (1 topic, 15 posts, 6+ reporters)

**Pain point:** "Usage limit reached" banner blocks AskQuestion multiple-choice prompts in Glass (not Editor).

**Quotes:**
- @JonEcho: *"It didn't happen in editor view. It's specific to the new Agents window."*
- @Sports_Meta: *"The persistent 'Usage limit reached' bar sits directly above the chat composer in Agent view. It cannot be dismissed."*

**Staff status:** Priority bumped (@Colin). Still open on latest versions.

---

### 10. Drag-Drop / Attachments (2 topics, ~15 posts, 3+ reporters)

**Pain point:** Drag-drop files/images into chat unreliable; "Add to Chat" missing in Agent mode on Windows.

**Quotes:**
- @deanrie (staff): *"Drag and drop for files and images into chat doesn't work reliably everywhere yet, unlike the regular editor layout."*
- @Sehaj_8: *"When I take screenshot using cmd + shift + 4 and drag the image it does not attached to the chat."*

---

### 11. Multi-Window / Split Layout (3 topics, ~11 posts, 4+ reporters)

**Pain point:** Split-agent panels close/reopen on focus; pinned Skills missing in split; review view expand broken.

**Quotes:**
- @OmryA: *"Dragging the 'New Agent' entry from the left into a split opens a new panel that immediately closes/reopens."*

---

### 12. Build / Plan Mode (1 topic, 9 posts, 2+ reporters)

**Pain point:** "Build using new agent" option missing in Glass; Build button bounces back to plan.

**Quotes:**
- @Waldemar_Neto: *"When using planning mode… it was possible to plan and then select to build in a new agent… I can't see this feature when using the new Glass layout mode."*

---

### 13. Extension / Settings Parity (5 topics, ~24 posts, 4+ reporters)

**Feature requests:** Open links in Cursor browser setting only in Glass settings; context usage report missing in Agents view; design mode lasso bug.

**Quotes:**
- @Aleksej_Furi: *"Context usage report function was added… but can't access it — there's just no link in agents window settings."*
- @nmoreau: *"For my scenario it makes total sense to expose this in the IDE."*

---

## Actionable Insights

| Priority | Action | Rationale |
|----------|--------|-----------|
| **P0** | Ship dev container + WSL fixes (3.7) | #1 migration blocker; explicit "hard blocker" language from teams |
| **P0** | Fix Glass SCM on Windows org repos | Blocks daily workflow; users downgrading to 3.3.30 |
| **P1** | Extension grammar / LSP registration in Glass | 12+ users on single thread; keeping users on Editor |
| **P1** | Remote MCP config resolution | Breaks MCP-dependent workflows on WSL/SSH |
| **P1** | Cloud agent sidebar sync completeness | Cross-surface agent workflow broken |
| **P2** | Stick-to-bottom + message drop fixes | Active work; still reproducing on 3.6.31 |
| **P2** | Usage limit overlay z-index in Glass | Blocks AskQuestion UX for paying users |
| **P2** | Replace misleading dev container install prompt | Quick UX win; reduces support load |
| **P3** | Default view preference setting | Recurring FR; `--classic` workaround exists |
| **P3** | Drag-drop parity with Editor | Known limitation; no ETA |

---

## Staff Engagement

High — @deanrie, @Colin, @mohitjain, @kevinn respond quickly with known-issue status, workarounds, and version-specific fix guidance. Users appreciate transparency but want ETAs on LSP and SCM.

---

## Recent Activity (Jun 1–8, 2026)

15+ topics updated in the last week, including:
- Syntax highlighting (Terraform/OpenTofu added Jun 8)
- Workspace folders dropping to none (still reproducing)
- Remote-SSH extension prompt loop (macOS 26)
- Cloud agent "Move to Machine" missing
- MCP text input support
