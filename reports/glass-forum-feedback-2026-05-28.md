# Cursor Glass — Community Forum Feedback Report

**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass) (sorted by latest post)  
**Collected:** 2026-05-28 (cron automation)  
**Scope:** 100 unique topics across search pages 1–2 (~50 results/page); all had activity since mid-May 2026.

---

## Executive summary

Glass (Agents Window / `layout: glass`) feedback on the forum is **heavily bug- and workflow-friction oriented**. Users are not broadly rejecting the concept, but many are blocked on **remote/dev-container workflows**, **performance**, **git/file-tree correctness**, and **inability to return to the classic editor** as the default experience.

Cursor staff (`@deanrie`, `@mohitjain`, others) frequently label issues as **known** with workarounds (`cursor --classic`, Open Editor Window, reload window) but **often no public ETA** — which drives repeat threads and frustration.

**Sentiment (approximate):** Of 100 topic titles, **~35** use explicit failure language (“can’t”, “unable”, “broken”, “crash”, “not working”, “missing”). High-engagement threads (9–16 replies) cluster around **BYOK/models**, **opting out of Glass**, **git**, and **stability on older Mac hardware**.

---

## Theme breakdown

Counts are **unique topics** whose title/excerpt matches the theme (a topic may appear in one primary theme below). **Users** ≈ original posters (one per topic). **Replies** = community `reply_count` sum for threads in that theme.

| Theme | Topics | ~Users reporting | Community replies | Sentiment |
|-------|--------|------------------|-------------------|-----------|
| Remote / SSH / Dev Containers / WSL | 8 | 8 | 18 | Blocked; workaround-dependent |
| Opt-out / classic editor as default | 3 | 3 | 20 | Strong negative (“annoying”) |
| Performance (CPU, lag, crashes) | 7 | 7 | 15 | Strong negative |
| Git integration | 13 | 13 | 14 | Frustrated; partial workarounds |
| Models / Composer / BYOK / Explore | 10 | 10 | 28 | Mixed; enterprise impact |
| Agent reliability & timeouts | 6 | 6 | 5 | Blocking work |
| File tree / Explorer | 5 | 5 | 0 | Confusing UX (tree empty, Cmd+P works) |
| Chat history (Archive vs Delete) | 2 | 2 | 1 | Confused by intentional change |
| UI polish (review badge, design mode, scaling) | 5 | 5 | 7 | Annoyance / accidental actions |
| Keyboard / shell / terminal | 9 | 9 | 12 | Power-user friction |

**Additional high-volume “other” threads (39 topics):** subagent permission UI, cloud agents from desktop, plan mode behavior, overwrite dialogs, usage-limit overlays, MCP/TCC prompts, etc.

---

## 1. Feature requests

### Return classic editor / disable Agents Window (3 topics, 20 replies)

Users want Glass **off by default** or a durable way to stay in the traditional IDE.

> *"after I enabled Agents Window, it will always start, and old UI editor window doesn't show up by default… How can I stop Agents Window completely. really annoying"*  
> — **@Ron_Yan**, [How can I turn off agents window](https://forum.cursor.com/t/157666) (9 replies)

Related: **Set editor as default window** (11 replies), **Cursor 3 on Windows often reopens in Glass/Agents mode** (0 replies).

**Ask:** Persistent default to editor layout; clearer settings; don’t force Glass on upgrade/relaunch.

### Restore permanent Delete for chats (2 topics, 1 reply)

Archive replaced Delete in Glass; users want parity with sidebar and true deletion.

> *"I would expect that both views offer the same functionality."* (re: delete still in agents sidebar but removed in glass agent-specific view)  
> — **@JHWebpt**, [Restore Delete option alongside Archive in chat history](https://forum.cursor.com/t/154601)

Staff: intentional — Delete → Archive to prevent accidental history loss (**@deanrie**).

### Full IDE inside Glass / themes (ongoing)

> *"What's not supported yet is a full IDE experience inside Glass, like symbol navigation, code search, or inline editing."*  
> — **@deanrie** (staff), [View code in Agents Window](https://forum.cursor.com/t/161594)

> *"we are working to bring themes to the Agents Window! It's currently in early beta"*  
> — **@kevinn** (staff), chat font size thread

### Remote & containers (8 topics, 18 replies) — capability gap

> *"WSL support in the Agents Window shipped recently, and Dev Containers is next. No ETA yet"*  
> — **@mohitjain** (staff), [Dev container remotes don't work with Glass](https://forum.cursor.com/t/156214) (7 replies, 22 posts total)

> *"I am trying to use cursor glass on remote servers with dev containers… after reloading I still get the same error."*  
> — **@keith-bcr**, same thread

**Ask:** Dev Containers in Glass; SSH edge cases (non-22 ports); file sync over SSH remote.

---

## 2. Bugs reported (staff-acknowledged cluster)

### Performance — CPU, heat, lag, crashes (7 topics, 15 replies)

> *"Using Agent Window my pc temperature reached 85 degrees. After I turned it off, my pc temperature decreased to 65… 20 ºC is too much difference."*  
> — **@MarceloDiani**, [Agent window makes my pc on fire 🔥](https://forum.cursor.com/t/161743)

> *"High CPU usage in the Agent Window (Glass) is on our radar. It's part of a cluster of known performance bugs in this mode."*  
> — **@deanrie** (staff), same thread

> *"When typing in the chat input in Agents view, the input is lagging… There's no lag in the editor view."*  
> — **@bl84**, [Laggy typing in agents window](https://forum.cursor.com/t/161639)

Also: Intel Mac startup crashes (11 replies), Open Editor Window renderer crash, corrupted auto-update.

### File tree / Explorer (5 topics, 0 replies on recent dupes)

> *"Explorer shows project folder as expanded but lists no children. Quick Open (Cmd+P) finds and opens files… after… agent update"*  
> — **@wjia**, [Explorer: one folder expands empty](https://forum.cursor.com/t/161732)

> *"known bug with the Glass file tree… caches an empty folder listing after a burst of FS events"*  
> — **@deanrie** (staff)

> *"file tree in the Agent Window (Glass layout)… doesn't always refresh… especially over SSH"*  
> — **@mohitjain** (staff), SSH sync thread

### Git integration (13 topics, 14 replies)

> *"known bug in the Glass layout's git integration… Changes panel loses track"*  
> — **@mohitjain**, [Cursor 3.6.6… does not detect newly initialized Git repositories](https://forum.cursor.com/t/161630)

**Broken git changes in 3.4.x** — 10 replies, Windows/org-repo pattern per staff.

### Agent reliability (6 topics, 5 replies)

- Can't start new chats — first submit errors, agent archived, **no visible error** (staff: known Glass layout issue).
- **Agent Execution Timed Out** — variant when workspace not trusted; setting resets between sessions (**@mohitjain**).
- Workspace folders → none; messages dropping mid-session.
- Fake `user_query` / transcript injection reported.

### UI / interaction bugs (5+ topics)

- **Review badge** sometimes missing in Glass 3.5.x (staff: known, reload workaround).
- **Design Mode + multitask** — focus/text loss when parallel agent streams (staff: known).
- **Subagent Allow/Stop layout shift** — accidental termination.
- **Enter** doesn't approve shell commands in Glass (staff: tracking).
- **ESC / vim** — reported still broken after claimed fix.
- **Glass UI window offset** at 150% Windows scaling (closed topic).

---

## 3. User sentiment

| Signal | Estimate | Notes |
|--------|----------|-------|
| Negative / blocked | ~35–40% of threads | Explicit failure language in titles |
| Workaround acceptance | Moderate | Users use `--classic`, Editor Window, reload |
| Staff responsiveness | Positive tone in replies | Fast triage, many “known issue” labels |
| ETA frustration | Recurring | “No ETA yet” on performance, review badge, dev containers |
| Enterprise | Elevated | BYOK / Composer Fast admin toggles ineffective intermittently |

**Representative frustration (opt-out):** Ron_Yan thread above.  
**Representative frustration (performance):** MarceloDiani (85°C vs 65°C).  
**Representative patience:** Glass 3.4.17 workspace bug reporter waiting without demanding hotfix.

---

## 4. Common pain points (ranked by impact × volume)

1. **Forced or sticky Glass layout** — hard to disable; editor not default (20+ replies on opt-out cluster).
2. **Remote / Dev Containers / WSL gaps** — core professional workflows blocked (7+ reply flagship thread).
3. **Performance** — CPU, heat, typing lag, crashes (cluster acknowledged by staff).
4. **Git + file tree out of sync with disk** — especially after agent edits or SSH.
5. **Silent / confusing agent failures** — timeouts, trust workspace, archived chats without error UI.
6. **Model/BYOK reliability** — GPT-5.5 BYOK (16 replies), Composer Fast enterprise (admin on, users blocked).
7. **UX regressions** — Archive vs Delete, review badge, design mode multitasking, keyboard shortcuts.

---

## 5. Actionable insights for product/engineering

| Priority | Action | Rationale |
|----------|--------|-----------|
| P0 | Ship **Dev Containers** in Glass or communicate timeline | Longest-running thread; staff already promised “next” after WSL |
| P0 | **Performance** cluster: profile Agent Window idle + typing path | Multiple 0-reply new reports + staff “on our radar” |
| P1 | **Persistent “Editor as default”** + stop relaunching into Glass | 20 replies, emotionally charged |
| P1 | Fix **file tree cache invalidation** after agent FS bursts | Clear repro; staff confirmed root cause |
| P1 | **Visible error surfaces** when agent submit fails / trust blocks | Users think chat was archived randomly |
| P2 | **Git root detection** for new repos + Windows org repos | Console signature already identified |
| P2 | Unify **Delete/Archive** UX across Glass and sidebar | Confusion despite intentional design |
| P2 | **Review badge** visibility + **Design Mode** multitask state | Known; no ETA fuels repeat reports |
| P3 | Keyboard: Enter to approve shell, ESC/vim in terminal | Power users; staff tracking |

**Comms opportunity:** Pin a single **Glass status / known issues** thread listing workarounds (`cursor --classic`, Cmd+E, reload) and what’s shipping (WSL ✅, Dev Containers in progress, themes beta).

---

## 6. Top threads by engagement (for follow-up)

| Replies | Title |
|--------:|-------|
| 16 | [GPT-5.5 BYOK not working](https://forum.cursor.com/t/160004) |
| 11 | [Set editor as default window](https://forum.cursor.com/t/159979) |
| 11 | [Cursor 3.0.16 crashes on Intel Mac macOS 14.8.7](https://forum.cursor.com/t/161482) |
| 10 | [Broken git changes in 3.4.x](https://forum.cursor.com/t/160777) |
| 9 | [How can I turn off agents window](https://forum.cursor.com/t/157666) |
| 9 | [Slash command suggestions disappear](https://forum.cursor.com/t/159078) |
| 7 | [Dev container remotes don't work with Glass](https://forum.cursor.com/t/156214) |
| 7 | [Auto/Composer 2.5 emitting few tokens](https://forum.cursor.com/t/161401) |

---

## Methodology note

- Data pulled via Discourse `search.json?q=glass` pages 1–2, deduplicated by `topic_id` (100 topics).
- User counts approximate **distinct thread openers** per theme.
- Quotes extracted from public topic JSON/HTML (`cooked` fields) and search result blurbs.
- Staff replies counted separately; they are not included in “users reporting” figures.
