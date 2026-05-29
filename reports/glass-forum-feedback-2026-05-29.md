# Cursor Glass — Forum Feedback Report

**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass)  
**Report date:** 2026-05-29 (cron automation)  
**Sample:** Latest **50 topics** (Discourse reports additional older results via `more_full_page_results`)  
**Activity window:** Mostly 2026-05-23 → 2026-05-29; a few longer-running threads back to March 2026  

---

## Executive summary

Glass (Agents Window) forum traffic is **heavily bug-driven** in this sample: performance/resource usage, file-tree/git reliability, and agent-workflow friction dominate. Sentiment skews **frustrated** among power users running multitask/long sessions, while staff responses frequently label issues as **known/tracked** (often with no ETA).

**Top actionable themes for product/engineering:**

1. **Performance** — runaway memory (100GB reports), high CPU/thermals, input lag in agent chat.
2. **Remote/dev workflows** — Dev Containers still blocked in Glass (WSL recently shipped); SSH file tree stale.
3. **Opt-out / Classic routing** — users cannot reliably return to classic editor via CLI; “How to turn off Agents Window” is a high-engagement thread (18 posts).
4. **Agent UX polish** — silent failures, missing Review badge, Archive-vs-Delete confusion, multitask/Design Mode regressions.
5. **New Automations surface** — early load failures in Glass IDE.

---

## Overall sentiment

| Signal | Assessment |
|--------|------------|
| **Tone** | Mostly critical / blocking-workflow; fewer praise posts in this search slice |
| **Power-user pain** | Multitask + long sessions (5–10 agents, 4–5 hours) called out as trigger for memory growth |
| **Trust** | Workspace trust resets, fake `user_query` injection reports, chat messages dropping mid-session |
| **Staff posture** | Responsive; many threads get “known issue” acknowledgments from `@deanrie`, `@mohitjain`, `@Colin` |
| **Workarounds offered** | `cursor --classic`, Open Editor Window (`Cmd+E`), downgrade to 2.6, Reload Window |

**Representative frustration quotes:**

> “How can I stop Agents Window completely. really annoying” — **@Ron_Yan** ([topic 157666](https://forum.cursor.com/t/157666)) — thread: **18 posts**, **10+ users** engaged

> “twice today I killed it at **100GB** and **89GB**” — **@Brad_Hefta-Gaub** ([topic 161852](https://forum.cursor.com/t/161852))

> “my pc temperature reached **85 degrees**… **20 ºC** is too much difference” — **@MarceloDiani** ([topic 161743](https://forum.cursor.com/t/161743))

> “CLI folder opens are **hijacked** by Glass/Agents routing even when using documented workarounds (–classic, cursor editor)” — **@Nathan_Reynolds** ([topic 161894](https://forum.cursor.com/t/161894)) — staff: “**Agreed, it's annoying our devs too**” — **@Colin**

---

## Theme breakdown (topic counts)

*Each count = distinct forum topics in the 50-topic sample where Glass/Agents Window is central.*

| Theme | Topics | Forum engagement (posts) | Staff “known issue”? |
|-------|--------|--------------------------|----------------------|
| **Performance & stability** | 6 | ~35 | Yes (memory, CPU, lag, crashes) |
| **Agent workflow & chat UX** | 9 | ~41 | Partial |
| **Git & SCM** | 5 | ~26 | Yes (Glass git provider) |
| **File tree & explorer** | 4 | ~8 | Yes (stale/empty tree) |
| **Glass vs Classic / opt-out** | 3 | ~23 | Partial (routing fix in progress) |
| **UI, input & display** | 5 | ~15 | Mixed |
| **Models, BYOK & Explore** | 5 | ~42 | Mixed (BYOK thread very active) |
| **Remote / Dev Containers** | 1 | **22** | WSL shipped; Dev Containers next |
| **Cloud agents & integrations** | 2 | ~8 | — |
| **Automations (new)** | 1 | 2 | “Brand-new feature” |
| **Feature gaps** | 3 | ~10 | Some intentional (Archive) |
| **Multi-root / shell cwd** | 2 | ~6 | — |
| **Misc** (extensions, network, bugbot) | 4 | ~16 | — |

*1 showcase post matched “glassmorphic” but is unrelated to Cursor Glass (excluded from theme totals).*

---

## Bugs reported (with quotes & links)

### 1. Performance & resource usage — **6 topics**

| Topic | Reporter signal |
|-------|-----------------|
| [Cursor Runaway memory usage](https://forum.cursor.com/t/161852) | **@Brad_Hefta-Gaub** — 100GB/89GB/94GB RAM |
| [Agent window makes my pc on fire](https://forum.cursor.com/t/161743) | **@MarceloDiani** — +20°C vs classic |
| [Laggy typing in agents window](https://forum.cursor.com/t/161639) | Input lag only in Agents view |
| [Getting repeated Agent Execution Timed Out](https://forum.cursor.com/t/161576) | Blocks all agent work (7 posts) |
| [Open Editor Window Crash](https://forum.cursor.com/t/161420) | Glass ↔ Editor transition crashes |
| [Cursor 3.0.16 crashes on Intel Mac](https://forum.cursor.com/t/161482) | Startup crash; downgrade discussed (16 posts) |

**Staff (@mohitjain):** “known issue with the Glass (Agents Window) layout during long sessions with heavy agent use. Running **5-10 agents over 4-5 hours** is exactly the usage pattern where memory grows…”

**Staff (@deanrie):** High CPU in Agent Window is “part of a cluster of **known performance bugs** in this mode.”

---

### 2. File tree & explorer — **4 topics**

| Topic | Issue |
|-------|-------|
| [Explorer: empty folder; Cmd+P works](https://forum.cursor.com/t/161732) | Stale cache after FS burst / agent edits |
| [Cmd+G subfolders won't open](https://forum.cursor.com/t/161882) | Random failure in file panel |
| [SSH remote files not sync](https://forum.cursor.com/t/161438) | Tree doesn't refresh after agent edits |
| [Agent Mode Save dialog for .aab](https://forum.cursor.com/t/161781) | macOS spurious save prompt |

**Staff (@deanrie):** “known bug with the **Glass file tree**. The tree sometimes caches an **empty folder listing** after a burst of FS events.”

**Staff (@mohitjain):** “known bug with the file tree in the Agent Window (Glass layout)… especially over **SSH remote** connections.”

---

### 3. Git & changes panel — **5 topics**

| Topic | Issue |
|-------|-------|
| [Broken git changes in 3.4.x](https://forum.cursor.com/t/160777) | **14 posts** — org repos, Windows |
| [Revert changes not actually reverting](https://forum.cursor.com/t/161833) | Checkpoints/plan docs |
| [Git not detected on new Windows repos](https://forum.cursor.com/t/161630) | `getGitRoot returned empty` |
| [Status bar multi-repo branches](https://forum.cursor.com/t/161885) | Comma-separated branch list |
| [Branch Swapping in Glass View](https://forum.cursor.com/t/156186) | Can't change branch (closed) |

**Staff (@mohitjain):** “known bug in the **Glass layout's git integration**… Changes panel loses track…”

---

### 4. Agent workflow & reliability — **9 topics**

| Topic | Users / posts | Summary |
|-------|---------------|---------|
| [Can't start new agent chats](https://forum.cursor.com/t/161701) | 3 posts | First submit errors → agent archived, **no error banner** |
| [Lost Review button](https://forum.cursor.com/t/161700) | **9 posts** | Review badge missing in Glass 3.5.x |
| [Fake user_query injection](https://forum.cursor.com/t/161669) | 4 posts | Role-boundary / context concern |
| [Subagent Allow/Stop layout shift](https://forum.cursor.com/t/161707) | 2 posts | Accidental termination |
| [Background subagent stuck](https://forum.cursor.com/t/161539) | 5 posts | Permission prompt disappears |
| [Reopening old chats rewrites files](https://forum.cursor.com/t/161518) | 2 posts | Legacy .NET solution |
| [Workspace folders → none](https://forum.cursor.com/t/161190) | 3 posts | Messages drop mid-session |
| [Design Mode + Multitask](https://forum.cursor.com/t/161704) | 3 posts | Focus/text reset when parallel agent streams |
| [GPT-5.5 BYOK not working](https://forum.cursor.com/t/160004) | **31 posts** | High-engagement; Glass nightly reports |

**Staff (@deanrie) on new chats:** “If the first submit errors, the agent gets **archived** and the text goes back into the input box with **no visible error banner**.”

---

### 5. Remote / Dev Containers — **1 topic, 22 posts**

[Dev container remotes don't work with Glass](https://forum.cursor.com/t/156214) — **@keith-bcr** and others:

> “I am trying to use cursor glass on remote servers with dev containers… ‘Extension Dev Containers is required’… after reloading I still get the same error.”

**Staff (@mohitjain, May 28):** “**WSL support** in the Agents Window shipped recently, and **Dev Containers is next**. No ETA yet… workaround remains `cursor --classic` or Open Editor Window.”

---

### 6. Glass vs Classic routing & opt-out — **3 topics**

| Topic | Posts | Quote |
|-------|-------|-------|
| [How can I turn off agents window](https://forum.cursor.com/t/157666) | **18** | “really annoying” — @Ron_Yan |
| [--classic does not bypass routing](https://forum.cursor.com/t/161894) | 2 | Breaks `cursor .` workflow — @Nathan_Reynolds |
| [Open Editor Window wrong workspace](https://forum.cursor.com/t/161593) | 3 | Focuses unrelated workspace |

**Staff (@Colin):** “when i open from a terminal it means i want to explore the codebase in an ide and its always a **dance** to get there We're fixing i…”

---

### 7. UI, input & accessibility — **5 topics**

- [Glass UI window offset @ 150% scaling (Windows)](https://forum.cursor.com/t/157682) — closed
- [ESC / vim insert mode doesn't work](https://forum.cursor.com/t/157787) — user: “Tried 3.3, **still doesn't work**”
- [Enter doesn't approve shell commands](https://forum.cursor.com/t/161359) — tracked
- [Update Mode forced to Agents Window](https://forum.cursor.com/t/161574) — **9 posts**, lost dark theme
- [Automations page doesn't load](https://forum.cursor.com/t/161919) — **new today**

> “Every time I open the automations page… **Unable to load automations**” — **@aldo**

**Staff (@deanrie):** “Automations in Glass IDE is a **brand-new feature**, so some early rough edges are possible.”

---

## Feature requests — **7 topics**

| Request | Topic | Support |
|---------|-------|---------|
| **Restore Delete** (not just Archive) | [154601](https://forum.cursor.com/t/154601) | 5 posts; @JHWebpt expects parity across views |
| **Toggle OpenAI key hotkey** in Agent Window | [161905](https://forum.cursor.com/t/161905) | BYOK + keybindings tags |
| **View / edit code in Agents Window** | [161594](https://forum.cursor.com/t/161594) | Staff: diff/preview yes; full IDE needs Editor Window |
| **Share demo from desktop** | [161369](https://forum.cursor.com/t/161369) | Web-only today |
| **Branch swapping** in Glass | [156186](https://forum.cursor.com/t/156186) | Feature category, closed |
| **Turn off Agents Window** | [157666](https://forum.cursor.com/t/157666) | Highest engagement “request-like” thread |

**Staff on Archive vs Delete (@deanrie):** “Delete is now **Archive**… done on purpose so you don't accidentally lose chat history.” — users still push back.

**Staff on in-Glass coding (@deanrie):** “What's **not supported yet** is a full IDE experience inside Glass, like symbol navigation, code search, or inline editing.”

---

## Common pain points (ranked)

1. **Cannot escape Glass easily** — startup lock-in, CLI routing, no clear permanent opt-out (18-post thread).
2. **Performance tax for agent-heavy workflows** — RAM, CPU, typing lag; staff confirms known cluster.
3. **File tree lies** — empty folders, SSH desync; Quick Open works → confusing UX.
4. **Glass git layer unreliable** — especially Windows, multi-root, new repos, org repos.
5. **Silent / confusing agent failures** — timeouts, trust workspace, missing Review badge, archived-on-error.
6. **Professional remote setup gap** — Dev Containers still missing (despite WSL progress).
7. **Product change without parity** — Archive-only in Glass agent view vs classic sidebar.
8. **BYOK / model picker issues** — long-running BYOK thread; Explore defaulting to FAST (accepted answer on one).

---

## Actionable insights

### Ship / fix soon (high user pain × staff acknowledged)

- Memory leak mitigation for **multitask / 4–5 hour** sessions.
- File tree invalidation (FS events, SSH, post-agent edits).
- Glass git provider: `getGitRoot` / Changes panel on Windows + multi-root.
- **CLI `--classic` / `cursor editor`** must reliably open classic editor (staff already aligned).
- Visible error surfaces when agent submit fails (don't archive silently).

### Communicate / document

- Clear **opt-out** or “default to Classic” setting (forum demand is sustained).
- Dev Containers roadmap: WSL done → Dev Containers next (set expectations).
- Archive vs Delete: explain recovery path; consider **permanent delete** in Glass view per [154601](https://forum.cursor.com/t/154601).

### Monitor

- Automations page load failures (new feature, Day 1 reports).
- Design Mode + Multitask interaction bugs.
- BYOK regressions ([160004](https://forum.cursor.com/t/160004), 31 posts).

### Positive / neutral signals

- Staff use Glass internally (“I use glass most of the time” — @Colin).
- Several threads have **`linear-linked`** tags → engineering tracking exists.
- WSL in Agents Window shipped (reduces one major blocker).

---

## Methodology notes

- Data pulled via Discourse `search.json?q=glass` API (same index as web search).
- User counts = **topic count** per theme (minimum one OP per topic); high-reply threads noted separately.
- False positive excluded: ContextMesh “glassmorphic” showcase ([161365](https://forum.cursor.com/t/161365)).
- Tag-specific search `tag:glass` returns only 1 older Linux model-picker topic — most Glass discussion uses `agents-window` / `layout` tags instead.

---

*Generated by Cursor automation `glass-forum-feedback-report` on branch `cursor/glass-forum-feedback-report-333e`.*
