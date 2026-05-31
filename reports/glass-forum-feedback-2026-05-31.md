# Cursor Glass — Forum Feedback Report

**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass)  
**Report date:** 2026-05-31 (cron automation)  
**Sample:** **150 topics** (Discourse JSON search, 3 pages; `more_full_page_results` still available)  
**Activity window:** **66 topics** with posts since 2026-05-24; peak activity 2026-05-26 → 2026-05-31  

---

## Executive summary

Glass (Agents Window) forum traffic remains **overwhelmingly bug- and friction-driven**. Git/SCM reliability and escape-hatch routing (Classic editor, `--classic`, CLI) are the largest theme clusters in this sample. Performance (memory/CPU/lag) and remote-dev gaps (WSL branch picker, Dev Containers, SSH file sync) remain acute. Sentiment is **mixed-to-frustrated** among power users, with pockets of praise for the agent-orchestrator direction.

**Notable since the 2026-05-30 report:**

- **Expanded sample** (150 vs 50 topics) reinforces git/SCM as the #1 tagged cluster (**25 topics**).
- **New May 31 threads:** Changes panel stuck on “Initialize Repository” after `git init` on Windows; Claude models failing in Agent mode with `tools[0]: missing field type` (may be config-related per staff).
- **Staff update (May 28):** WSL support in Agents Window **shipped**; **Dev Containers is next** (no ETA) — [topic 156214](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214).
- **Colin acknowledged** CLI `cursor .` routing to Glass instead of Classic is “annoying our devs too” and is being fixed.

**Top actionable themes for product/engineering:**

1. **Git & SCM in Glass** — Changes panel, branch switcher (especially WSL), `getGitRoot` / `GlassDiffService` failures, worktree visibility.
2. **Classic / Editor escape hatch** — Turn off Agents Window, `--classic` / `cursor editor` not bypassing Glass routing from terminal.
3. **Performance** — Runaway memory (100GB+), thermals, laggy chat input under multitask.
4. **Remote workflows** — WSL branch list still broken for many; Dev Containers still a team blocker; SSH file tree stale.
5. **Agent UX polish** — Review badge missing, copy-agent-response, side-by-side chats, Archive vs Delete parity.

---

## Overall sentiment

| Signal | Assessment |
|--------|------------|
| **Tone** | Mostly critical / workflow-blocking; praise is rare in search results |
| **Power-user pain** | Multitask, 5–10 agents over 4–5 hours cited as memory-growth pattern |
| **Product direction** | Some users frame Glass as “agent orchestrator” (positive); others feel IDE deprioritized |
| **Staff posture** | Active replies from `@deanrie`, `@mohitjain`, `@Colin`, `@kevinn`; many issues marked known/tracked |
| **Workarounds** | `cursor --classic`, Open Editor Window (`Cmd+E` / `Ctrl+Shift+N`), Reload Window, downgrade |

**Representative quotes:**

> “How can I stop Agents Window completely. really annoying” — **@Ron_Yan** ([topic 157666](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666)) — **18 posts**, **~10 participants**

> “Okay. Thank you! I finally turned off Agents Window, and then Cursor’s CPU consumption dropped significantly! … the way to disable/turnoff a feature is really not obvious! Also the performance penalty is too high.” — **@Ron_Yan** (same thread)

> “CLI folder opens are **hijacked** by Glass/Agents routing even when using documented workarounds (–classic, cursor editor)” — **@Nathan_Reynolds** ([topic 161894](https://forum.cursor.com/t/classic-and-cursor-editor-do-not-bypass-glass-cli-folder-routing-3-5-38/161894))

> “Agreed, it's annoying our devs too. I use glass most of the time but when i open from a terminal it means i want to explore the codebase in an ide and its always a dance to get there” — **@Colin** (staff, same thread)

> “twice today I killed it at **100GB** and **89GB**” — **@Brad_Hefta-Gaub** ([topic 161852](https://forum.cursor.com/t/cursor-runaway-memory-usage/161852)) — **2 participants**

> “Dev container support is a **hard blocker** for us to migrate to the new UI” — **@love_chaos** ([topic 156214](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214)) — **22 posts**, **~8+ participants**

> “I really like the cursor glass experience for an agent first workflow, but not having control over branching or being able to use worktrees really limits firing multiple agents” — **@ishaan** ([topic 156327](https://forum.cursor.com/t/cursor-glass-branch-worktree-support/156327)) — **5 participants**

> “Agree, I think it has **bad onboarding**… Cursor Glass is just like an **agent orchestrator**” — **@Naufaldi_Rafif** ([topic 155327](https://forum.cursor.com/t/what-is-cursor-glass/155327))

---

## Theme breakdown (topic counts)

*Primary categorization of **150** search topics. A topic appears in one primary bucket.*

| Theme | Topics | Total posts (sum) | Staff “known issue”? |
|-------|--------|-------------------|----------------------|
| **Git / branches / worktrees** | 25 | ~114 | Yes (Changes panel, branch switcher, `GlassDiffService`) |
| **Escape hatch / Classic routing** | 21 | ~80 | Partial (CLI routing fix acknowledged) |
| **WSL / SSH / Dev Containers / remote** | 11 | ~64 | WSL shipped; Dev Containers next; branch picker still broken |
| **Cloud agents / automations / MCP** | 9 | ~40 | Mixed (new Automations surface, MCP registration) |
| **Feature requests (agent UX)** | 6 | ~20 | Some in active development (worktrees) |
| **Review / diffs / checkpoints** | 5 | ~42 | Yes (Review badge, inline diffs) |
| **Performance (CPU / memory / lag)** | 4 | ~13 | Yes (memory cluster, CPU/thermals) |
| **Clipboard / keyboard / display** | 3 | ~6 | Yes (Windows clipboard urgent) |
| **Onboarding / forced migration** | 1 | ~2 | Partial |
| **Other Glass-related bugs** | 65 | ~404 | Varied |

---

## Feature requests

| Request | Users / engagement | Quote |
|---------|-------------------|-------|
| [Branch + worktree support](https://forum.cursor.com/t/cursor-glass-branch-worktree-support/156327) | **5 participants**, 199 views | “not having control over branching or being able to use worktrees really limits firing multiple agents” — **@ishaan**; staff: “**actively worked on**” — **@kevinn** |
| [Copy agent response (three-dot menu)](https://forum.cursor.com/t/cursor-glass-branch-worktree-support/156327) | +2 in thread | “quickly **copy a agent response** … option in classic … isnt available in glass” — **@Adrian11** |
| [Side-by-side agent chats](https://forum.cursor.com/t/cursor-glass-branch-worktree-support/156327) | +1 in thread | “**two agent chats showcased side by side** for parallel work” — **@Adrian11** |
| [Restore Delete alongside Archive](https://forum.cursor.com/t/restore-delete-option-alongside-archive-in-chat-history/154601) | **5 posts** | Users want permanent delete, not only Archive — **@JHWebpt** noted Glass vs legacy sidebar inconsistency |
| [Hotkey: Toggle OpenAI API key in Agent Window](https://forum.cursor.com/t/hotkey-toggle-openai-api-key-in-agent-window/161905) | 1 topic | BYOK toggle exists in Classic but missing in Agents Window |
| [Chat-first without auto-focusing editor](https://forum.cursor.com/t/chat-first-mode-agent-work-without-auto-focusing-editor/161925) | 1 topic | Non-developer workflow: wants agents without editor focus stealing |
| [View code / IDE features in Agents Window](https://forum.cursor.com/t/view-code-in-agents-window/161594) | 2 posts | Staff: file preview/diff supported; full IDE (symbols, search) requires Editor Window |

---

## Bugs reported (with quotes & user counts)

### 1. Git / SCM — **25 topics**, **~114 posts**

| Topic | Users / engagement | Quote |
|-------|-------------------|-------|
| [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777) | **19 posts**, 12 replies, 188 views | “git changes are **completely broken**” on 3.4.x; works on 3.3.30 — **@ORanuare** |
| [Changes View stuck Initialize Repository](https://forum.cursor.com/t/changes-view-is-stuck-in-initialize-repository/162005) | **2 participants**, May 31 | Staff: “**known bug in the Glass layout**” on Windows — **@deanrie** |
| [WSL branch list does not load](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) | **18 posts**, **~10 participants**, 190 views | “stays on **Loading branches…** indefinitely” — **@Robert_Luo**; staff: known Glass branch switcher on WSL/SSH |
| [Cursor 3.6.6 Git not detected (Windows)](https://forum.cursor.com/t/cursor-3-6-6-on-windows-does-not-detect-newly-initialized-git-repositories-in-new-empty-projects/161630) | 2 posts | `getGitRoot returned empty` — **@mohitjain** confirms Glass git integration bug |

### 2. Escape hatch / Classic vs Glass — **21 topics**, **~80 posts**

| Topic | Users / engagement | Quote |
|-------|-------------------|-------|
| [How can I turn off agents window](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666) | **18 posts**, **~10 participants** | “really annoying” — **@Ron_Yan**; CPU dropped after disabling |
| [--classic doesn't bypass CLI routing](https://forum.cursor.com/t/classic-and-cursor-editor-do-not-bypass-glass-cli-folder-routing-3-5-38/161894) | 2 participants | Staff fix in progress — **@Colin** |
| [Update Mode Forced to Change](https://forum.cursor.com/t/update-mode-forced-to-change/161574) | **9 posts**, 6 replies | Opened to Agents Window unexpectedly; dark theme lost |

### 3. Performance & stability — **4+8 topics** (primary + related in “Other”)

| Topic | Users / engagement | Quote |
|-------|-------------------|-------|
| [Cursor Runaway memory usage](https://forum.cursor.com/t/cursor-runaway-memory-usage/161852) | 2 participants | **100GB / 89GB** — **@Brad_Hefta-Gaub**; staff: known with 5–10 agents over 4–5h — **@mohitjain** |
| [Agent window makes my pc on fire](https://forum.cursor.com/t/agent-window-makes-my-pc-on-fire/161743) | 2 participants | **85°C** vs 65°C after disabling Agents Window — **@MarceloDiani** |
| [Laggy typing in agents window](https://forum.cursor.com/t/laggy-typing-in-agents-window/161639) | 4 posts, 2 replies | Input lag only in Agents view — staff confirms Glass = Agents window |

### 4. Remote / WSL / Dev Containers — **11 topics**, **~64 posts**

| Topic | Users / engagement | Quote |
|-------|-------------------|-------|
| [Dev container remotes don't work with Glass](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214) | **22 posts**, 7 replies | “**hard blocker**” for team migration — **@love_chaos**; WSL shipped, Dev Containers next — **@mohitjain** (May 28) |
| [Agents window SSH files not sync](https://forum.cursor.com/t/agents-window-ssh-remote-project-files-not-sync/161438) | 2 posts | File tree doesn’t refresh after agent edits over SSH |
| [Glass Alpha bugs (WSL, MCP, clipboard)](https://forum.cursor.com/t/glass-alpha-bugs-list-feedback/155365) | **19 posts**, consolidated | WSL, MCP discovery, **Ctrl+/** broken, copy/paste on Windows — **@nerdimite** |

### 5. UI / Review / clipboard — **8+ topics**

| Topic | Users / engagement | Quote |
|-------|-------------------|-------|
| [Lost Review button](https://forum.cursor.com/t/lost-button-review-in-agent-window/161700) | **9 posts**, 7 replies | Review badge missing despite `M` markers — staff: known Glass 3.5.x cluster |
| [Glass windows don't copy/paste](https://forum.cursor.com/t/glass-windows-dont-copy-past-data/155571) | Multi-platform threads | Staff: **Urgent** priority on Windows — **@mohitjain** |
| [Inline diffs need restart](https://forum.cursor.com/t/inline-diffs-need-a-restart-to-show/161966) | May 30 | Diffs not visible until Editor Window reopened |
| [File panel subfolders won't open](https://forum.cursor.com/t/cursor-agents-window-file-panel-cmd-g-randomly-not-opening-subfolders/161882) | 2 posts | Known Glass file tree cache bug — **@deanrie** |

### 6. Automations & MCP (new surface) — **9 topics**

| Topic | Users / engagement | Quote |
|-------|-------------------|-------|
| [Automations page doesn't load](https://forum.cursor.com/t/automations-page-doesnt-load/161919) | 3 posts, accepted answer | “**Unable to load automations**” in Glass IDE |
| [cursor-backend-control not registered](https://forum.cursor.com/t/cursor-backend-control-is-declared-but-not-registered-at-runtime/161965) | 4 posts, May 30 | Blocking programmatic Automations; `cursor-app-control` works |

---

## Common pain points (ranked by topic volume + engagement)

1. **Git/SCM untrustworthy in Glass** — empty Changes panel, infinite spinners, branch picker stuck on WSL, init repo stuck.
2. **Can't reliably get back to Classic IDE** — startup defaults, window-close behavior, CLI routing.
3. **Performance tax** — memory, CPU, typing lag during multitask.
4. **Remote dev parity** — Dev Containers still blocked for teams; SSH/WSL file tree and branches lag Classic.
5. **Missing agent workflow affordances** — Review button, copy response, worktrees, side-by-side chats.
6. **Onboarding / discoverability** — “What is Glass?”, theme separation, `--classic` not obvious.

---

## Positive signals (lower volume)

| Signal | Quote / source |
|--------|----------------|
| Agent orchestrator framing | “Cursor Glass is just like an **agent orchestrator**” — **@Naufaldi_Rafif** ([155327](https://forum.cursor.com/t/what-is-cursor-glass/155327)) |
| Prefer Glass over Classic | “I do really **prefer the glass experience** over the classic overall” — **@Adrian11** ([156327](https://forum.cursor.com/t/cursor-glass-branch-worktree-support/156327)) |
| Parallel agents | “Managing agents in parallel is easier, the focus stays on the model chat” — community demo posts in [155327](https://forum.cursor.com/t/what-is-cursor-glass/155327) |
| Staff shipping WSL | “**WSL support in the Agents Window shipped recently**, and Dev Containers is next” — **@mohitjain** ([156214](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214)) |

---

## Actionable insights

| Priority | Insight | Suggested action |
|----------|---------|------------------|
| **P0** | Git/SCM is the highest-volume complaint cluster | Stabilize `GlassDiffService` / git context provider on Windows + WSL; fix Initialize Repository stuck state |
| **P0** | CLI → Glass hijack breaks terminal workflows | Ship Colin’s routing fix; document interim `Open Editor Window` path |
| **P1** | Performance under multitask erodes trust | Memory caps / agent session cleanup; surface “high memory” warning |
| **P1** | Dev Containers blocker for teams | Accelerate parity post-WSL; improve extension prompt copy (don’t suggest installs that won’t work) |
| **P2** | Worktrees + branch visibility | Deliver on [156327](https://forum.cursor.com/t/cursor-glass-branch-worktree-support/156327) promise; show active branch in Glass chrome |
| **P2** | Agent UX gaps vs Classic | Restore copy-response, Review badge reliability, optional side-by-side layout |
| **P3** | Onboarding | Link “Learn more” to Glass docs; first-run theme + Classic/Glass switcher |

---

## Methodology

- Data pulled via Discourse API: `GET https://forum.cursor.com/search.json?q=glass` (pages 1–3, **150 topics**).
- HTML search page blocks bots; JSON API used for reproducibility.
- User counts = `participants` from topic metadata or reply/post counts where noted.
- Prior report: [2026-05-30](glass-forum-feedback-2026-05-30.md) on branch `cursor/glass-forum-feedback-report-ed1c`.
