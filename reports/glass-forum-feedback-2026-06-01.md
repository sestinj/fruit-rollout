# Cursor Glass — Forum Feedback Report

**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass)  
**Report date:** 2026-06-01 (cron automation)  
**Sample:** **150 topics** (Discourse JSON search, pages 1–3)  
**Activity window:** **67 topics** with activity since 2026-05-25; peak bump dates 2026-05-28 → 2026-06-01  

---

## Executive summary

Glass (Agents Window) forum traffic remains **heavily bug- and friction-driven**. The largest clusters are **Git/SCM** (24 topics), **escape-hatch / editor-default routing** (9 dedicated + overlap in “other”), and **remote workflows** (10 topics, WSL still painful). **Performance** reports are fewer in count but severe when they appear (100GB+ memory, thermal spikes). Sentiment is **mixed-to-frustrated** among power users; staff are active and mark many issues as known, but **ETAs are rarely given** for performance and git fixes.

**Notable since 2026-05-31:**

- **June 1 surge:** New/updated threads on usage-limit + model selection UI, post-update window/extension-host stalls, `RangeError` in `setCardContentReady`, and **3.6.31** users landing in “huge agent window” with hidden file tree ([topic 162124](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/162124)).
- **WSL:** Staff said WSL support **shipped** in Agents Window, but **June 1** reports still say “Agents Window (still) fails on WSL”; branch picker “Loading branches…” remains a top git-adjacent complaint ([159097](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097)).
- **Extensions:** Staff confirmed **no plan** to restore secondary-sidebar extension tabs in Glass — Claude/OpenAI extensions must use Activity Bar ([156491](https://forum.cursor.com/t/extension-no-longer-supported-in-second-sidebar/156491)).
- **Dev Containers:** Still **next** after WSL; workaround remains `--classic` / Open Editor Window ([156214](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214)).

**Top actionable themes:**

1. **Git & SCM in Glass** — Changes panel stuck on init (Windows), `GlassDiffService` / `getGitRoot` failures, branch switcher on WSL/SSH, inline diffs needing restart.
2. **Editor / Classic escape hatch** — Startup toggle helps some users; CLI `cursor .` routing, closing Agents vs Editor windows, and discoverability still pain points ([157666](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666), [161894](https://forum.cursor.com/t/classic-and-cursor-editor-do-not-bypass-glass-cli-folder-routing-3-5-38/161894)).
3. **Performance** — Long multitask sessions (5–10 agents, 4–5h) tied to runaway memory; CPU/thermals when Agents Window enabled.
4. **Remote & extensions** — Dev Containers blocker for teams; secondary sidebar extension layout intentionally removed.
5. **Agent UX polish** — Workspace trust prompt missing in Glass (timeouts), Review badge visibility, Archive vs Delete parity, silent failures on first agent submit.

---

## Overall sentiment

| Signal | Assessment |
|--------|------------|
| **Tone** | Mostly critical / workflow-blocking; praise is rare in search hits |
| **Power-user pain** | Multitask agents, WSL, and git workflows dominate |
| **Product direction** | Some users like “agent orchestrator” framing; others feel IDE was deprioritized |
| **Staff posture** | Active replies (`@deanrie`, `@mohitjain`, `@Colin`, `@kevinn`); many “known issue / on radar” |
| **Workarounds** | `cursor --classic`, Settings startup toggle, Open Editor Window (`Cmd+E` / `Ctrl+Shift+N`), Reload Window, downgrade to 3.3.x for git |

**Representative quotes:**

> “How can I stop Agents Window completely. **really annoying**” — **@Ron_Yan** ([157666](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666)) — **18 posts**, **~10+ participants**

> “I finally turned off Agents Window, and then Cursor’s **CPU consumption dropped significantly**! … the way to disable/turnoff a feature is **really not obvious**! Also the **performance penalty is too high**.” — **@Ron_Yan** (same thread)

> “This is a **HUGE bug** for me and warrants me switching to a **competitors product**.” — **@smtlaissezfaire** ([157666](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666))

> “Since the last update (3.6.31) my cursor editor is juste a **huge agent window**, the **file tree** of my current repo is **hidden** … The font is **horrendous**, the coloring of the theme is **horrendous**” — **@Louis_LANDIER** ([162124](https://forum.cursor.com/t/how-to-switch-back-to-the-editor-window-in-cursor-3-6-31/162124))

> “git changes are **completely broken**” on 3.4.x; works on 3.3.30 — **@ORanuare** ([160777](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777)) — **19 posts**

> “Dev container support is a **hard blocker** for us to migrate to the new UI” — **@love_chaos** ([156214](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214)) — **22 posts**

> “We're **not planning to bring back** the old behavior” (secondary sidebar extensions) — **@deanrie** (staff, [156491](https://forum.cursor.com/t/extension-no-longer-supported-in-second-sidebar/156491))

> “twice today I killed it at **100GB** and **89GB**” — **@Brad_Hefta-Gaub** ([161852](https://forum.cursor.com/t/cursor-runaway-memory-usage/161852))

> “Agreed, it's annoying **our devs too**” (CLI opens Glass instead of IDE) — **@Colin** (staff, [161894](https://forum.cursor.com/t/classic-and-cursor-editor-do-not-bypass-glass-cli-folder-routing-3-5-38/161894))

---

## Theme breakdown (150 topics, primary bucket)

| Theme | Topics | ~Reporting users* | Total posts (sum) | Staff “known”? |
|-------|--------|-------------------|-------------------|----------------|
| **Other Glass-related** | 53 | 38 | 239 | Varied |
| **Git / branches / SCM** | 24 | 15 | 128 | Yes |
| **Automations / cloud / MCP** | 14 | 11 | 50 | Mixed (new surface) |
| **Agent / chat / review UX** | 11 | 9 | 46 | Partial |
| **WSL / SSH / Dev Containers** | 10 | 5 | 62 | WSL shipped; Dev Containers next |
| **Models / billing / Composer** | 9 | 9 | 92 | Partial |
| **Crashes & startup / renderer** | 9 | 8 | 49 | Yes |
| **Escape hatch / Editor default** | 9 | 8 | 74 | Partial (toggle shipped; CLI fix acknowledged) |
| **Extensions & panel layout** | 7 | 7 | 33 | By design (no sidebar restore) |
| **Performance (CPU / memory / lag)** | 2 | 2 | 4 | Yes (no ETA) |
| **Windows / display** | 1 | 1 | 3 | Yes |
| **Feature requests (explicit)** | 1 | 1 | 2 | Some tracked elsewhere |

\*Unique non-staff usernames appearing in search-result post snippets per bucket.

---

## Feature requests

| Request | Users / engagement | Quote |
|---------|-------------------|-------|
| [Set editor as default window](https://forum.cursor.com/t/set-editor-as-default-window/159979) | **34 posts**, **1404 views** | “+1 same problem here, idk how I can get **Editor as default** startup window” |
| [Branch + worktree support](https://forum.cursor.com/t/cursor-glass-branch-worktree-support/156327) | **5+ participants** | “not having control over branching or being able to use **worktrees** really limits firing multiple agents” — **@ishaan** |
| [Restore Delete alongside Archive](https://forum.cursor.com/t/restore-delete-option-alongside-archive-in-chat-history/154601) | **5 posts** | Glass vs legacy sidebar **Delete/Archive inconsistency** — **@JHWebpt** |
| [Hotkey: Toggle OpenAI API key in Agent Window](https://forum.cursor.com/t/hotkey-toggle-openai-api-key-in-agent-window/161905) | 1 topic | BYOK toggle in Classic, missing in Agents Window |
| [Chat-first without auto-focusing editor](https://forum.cursor.com/t/chat-first-mode-agent-work-without-auto-focusing-editor/161925) | 1 topic | Agents without editor focus stealing |
| [View code / full IDE in Agents Window](https://forum.cursor.com/t/view-code-in-agents-window/161594) | 2 posts | Staff: preview/diff OK; symbols/search need Editor Window |
| Startup toggle / `--classic` | Settings + shortcut | Staff shipped “Open Agents Window on startup” toggle (May 26); `--classic` workaround widely shared |

---

## Bugs reported (with quotes & user counts)

### 1. Git / SCM — **24 topics**, **~15 reporting users**, **128 posts**

| Topic | Engagement | Quote |
|-------|------------|-------|
| [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777) | **19 posts**, 192 views | “git changes are **completely broken**” — **@ORanuare** |
| [Changes View stuck Initialize Repository](https://forum.cursor.com/t/changes-view-is-stuck-in-initialize-repository/162005) | **2 posts**, Jun 1 | Staff: “**known bug in the Glass layout**” (Windows) — **@deanrie** |
| [WSL branch list does not load](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) | **18 posts**, 192 views | “**Loading branches…** indefinitely” — **@Robert_Luo** |
| [Cursor 3.6.6 Git not detected (Windows)](https://forum.cursor.com/t/cursor-3-6-6-on-windows-does-not-detect-newly-initialized-git-repositories-in-new-empty-projects/161630) | 2 posts | `getGitRoot returned empty` — staff confirms Glass git bug |
| [Inline diffs need restart](https://forum.cursor.com/t/inline-diffs-need-a-restart-to-show/161966) | 3 posts, Jun 1 | Review/diff visibility regression |

### 2. Escape hatch / Classic vs Glass — **9+ topics**, **~8 users**, **74+ posts**

| Topic | Engagement | Quote |
|-------|------------|-------|
| [How can I turn off agents window](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666) | **18 posts**, **873 views** | “really annoying” / CPU drop after disable — **@Ron_Yan** |
| [--classic doesn't bypass CLI routing](https://forum.cursor.com/t/classic-and-cursor-editor-do-not-bypass-glass-cli-folder-routing-3-5-38/161894) | 2+ participants | **@Colin**: fix in progress |
| [How to switch back to editor (3.6.31)](https://forum.cursor.com/t/how-to-switch-back-to-the-editor-window-in-cursor-3-6-31/162124) | **5 posts**, Jun 1 | Hidden file tree, theme complaints — **@Louis_LANDIER** |

### 3. Performance — **2 topics**, **2 users**, **4 posts** (severity high)

| Topic | Quote |
|-------|-------|
| [Runaway memory](https://forum.cursor.com/t/cursor-runaway-memory-usage/161852) | “**100GB** and **89GB**” — **@Brad_Hefta-Gaub**; staff: known with 5–10 agents / 4–5h — **@mohitjain** |
| [Agent window makes PC “on fire”](https://forum.cursor.com/t/agent-window-makes-my-pc-on-fire/161743) | High CPU on radar, no ETA — **@deanrie** |

### 4. Remote (WSL / Dev Containers / SSH) — **10 topics**, **~5 users**, **62 posts**

| Topic | Quote |
|-------|-------|
| [Dev container remotes don't work](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214) | **22 posts**, 760 views; staff: **Dev Containers is next** |
| WSL branch picker / “still fails on WSL” (Jun 1) | Branch switcher + remote host gaps persist despite WSL “shipped” |

### 5. Crashes & stability — **9 topics**, **~8 users**, **49 posts**

| Topic | Quote |
|-------|-------|
| [Window init stalls after update](https://forum.cursor.com/t/bug-window-initialization-stalls-after-auto-update-extension-hosts-spawn-but-never-become-responsive/160630) | Extension hosts unresponsive post `doQuitAndInstall` — **6 posts**, Jun 1 |
| [RangeError setCardContentReady](https://forum.cursor.com/t/rangeerror-invalid-array-length-in-setcardcontentready-crashes-renderer-code-5-during-agent-loop/162101) | Renderer crash during agent loop — **3 posts**, Jun 1 |
| [Agent execution timed out](https://forum.cursor.com/t/agent-execution-timed-out-during-agent-planning/162050) | **Workspace trust** prompt missing in Glass — staff known issue |

### 6. Extensions & layout — **7 topics**, **7 users**, **33 posts**

| Topic | Quote |
|-------|-------|
| [Extension not in second sidebar](https://forum.cursor.com/t/extension-no-longer-supported-in-second-sidebar/156491) | **14 posts**, 673 views; staff: **intentional** Glass panel system |
| [Failed to load Java Extensions Pack](https://forum.cursor.com/t/failed-to-load-java-extensions-pack/161646) | **8 posts**, Jun 1 activity |

### 7. Models & billing — **9 topics**, **9 users**, **92 posts**

| Topic | Quote |
|-------|-------|
| [GPT-5.5 BYOK not working](https://forum.cursor.com/t/gpt-5-5-byok-not-working/160004) | **32 posts** — highest reply count in sample |
| [Usage-limit breaks model selection](https://forum.cursor.com/t/usage-limit-handling-breaks-manual-model-selection-misleading-switched-to-composer-2-5-copy-fallback-fails-ui-spawns-agents/162142) | New **Jun 1** — misleading “Switched to composer-2.5” copy |

---

## Common pain points (ranked by topic volume + engagement)

1. **Git broken or degraded in Glass** — empty Changes view, branch picker, new repos on Windows, inline diffs.
2. **Cannot stay in / return to Classic editor** — startup behavior, CLI routing, 3.6.31 layout confusion.
3. **Remote dev incomplete** — Dev Containers still blocked; WSL partially fixed but branch/UI issues remain.
4. **Extension workflow regression** — no Claude/OpenAI tabs beside chat; Java pack load failures.
5. **Performance tax** — memory and CPU when Agents Window enabled or under heavy multitask.
6. **Silent / confusing agent failures** — trust prompts, timeouts, usage-limit overlays, missing Review badge.
7. **Post-update instability** — extension hosts, renderer crashes, macOS crashes mid-session.

---

## Actionable insights for product & engineering

| Priority | Insight | Suggested action |
|----------|---------|------------------|
| **P0** | Git/SCM is the #1 tagged failure cluster (**24/150 topics**) | Fix `GlassDiffService` / `getGitRoot`, Windows init repo stuck state, WSL branch provider on remote hosts |
| **P0** | Escape hatch still opaque despite toggle | Surface “Open Editor by default” in onboarding; finish CLI `--classic` / `cursor editor` routing (**@Colin** acknowledged) |
| **P1** | Dev Containers = migration blocker for teams | Ship Dev Containers in Agents Window or communicate timeline; keep `--classic` documented |
| **P1** | Workspace trust missing in Glass → timeouts | Port workspace trust prompt from Editor; don’t archive agent silently on first-submit error |
| **P2** | Performance cluster lacks ETA | Publish mitigation (agent session limits, reload) or memory profiling fix target |
| **P2** | Extension sidebar decision is final — users angry | Document “Activity Bar + panels” migration; consider pinned panel for Claude/OpenAI |
| **P2** | Usage-limit UX (Jun 1) | Fix misleading model-switch copy; don’t spawn extra agents on fallback failure |

---

## Methodology

- Data pulled via Discourse API: `GET https://forum.cursor.com/search.json?q=glass&page={1,2,3}` on 2026-06-01.
- Themes assigned by primary keyword match on title + search excerpt (one bucket per topic).
- User counts = unique non-staff usernames in search-result post snippets per bucket (lower bound).
- High-engagement threads validated via individual topic pages where noted (views/posts).
