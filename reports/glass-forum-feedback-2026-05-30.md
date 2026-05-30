# Cursor Glass — Forum Feedback Report

**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass)  
**Report date:** 2026-05-30 (cron automation)  
**Sample:** Latest **50 topics** (Discourse search; additional older results available)  
**Activity window:** Mostly 2026-05-23 → 2026-05-30; several long-running threads back to April 2026  

---

## Executive summary

Glass (Agents Window) forum traffic remains **heavily bug-driven**. Performance and git/SCM reliability are the loudest clusters; agent-workflow friction and remote-dev gaps follow. Sentiment is **mostly frustrated** among power users (multitask, long sessions, WSL/SSH), while staff responses frequently label issues as **known/tracked** (often without ETA).

**Notable since the 2026-05-29 report:**

- **Automations in Glass IDE** — page fails to load (`Unable to load automations`).
- **Inline diffs** — require Editor Window restart before diffs appear.
- **MCP `cursor-backend-control`** — declared but not registered at runtime (blocks programmatic Automations).
- **WSL branch switcher** — still stuck on “Loading branches…” (staff confirmed same known bug, May 30).

**Top actionable themes for product/engineering:**

1. **Performance** — runaway memory (100GB+ reports), high CPU/thermals, input lag.
2. **Git & SCM in Glass** — `getGitRoot returned empty`, broken Changes panel, branch switcher on WSL.
3. **Opt-out / Classic routing** — “How to turn off Agents Window” remains high engagement (18 posts); `--classic` / `cursor editor` still hijacked per staff acknowledgment.
4. **Remote workflows** — Dev Containers still blocked (WSL recently shipped); SSH file tree stale.
5. **New Automations surface** — load failures + MCP registration gap.

---

## Overall sentiment

| Signal | Assessment |
|--------|------------|
| **Tone** | Critical / blocking-workflow; few praise posts in this search slice |
| **Power-user pain** | Multitask + long sessions (5–10 agents, 4–5 hours) cited as memory-growth trigger |
| **Trust** | Workspace trust resets, fake `user_query` injection, chat messages dropping mid-session |
| **Staff posture** | Responsive; many “known issue” replies from `@deanrie`, `@mohitjain`, `@Colin` |
| **Workarounds** | `cursor --classic`, Open Editor Window (`Cmd+E`), Reload Window, downgrade to 2.6 |

**Representative frustration quotes:**

> “How can I stop Agents Window completely. really annoying” — **@Ron_Yan** ([topic 157666](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666)) — **18 posts**, **~10 participants**

> “twice today I killed it at **100GB** and **89GB**” — **@Brad_Hefta-Gaub** ([topic 161852](https://forum.cursor.com/t/cursor-runaway-memory-usage/161852)) — **2 participants**, 23 views

> “my pc temperature reached **85 degrees**… **20 ºC** is too much difference” — **@MarceloDiani** ([topic 161743](https://forum.cursor.com/t/agent-window-makes-my-pc-on-fire/161743))

> “CLI folder opens are **hijacked** by Glass/Agents routing even when using documented workarounds (–classic, cursor editor)” — **@Nathan_Reynolds** ([topic 161894](https://forum.cursor.com/t/classic-and-cursor-editor-do-not-bypass-glass-cli-folder-routing-3-5-38/161894)) — staff: “**Agreed, it's annoying our devs too**” — **@Colin**

> “I get how **draining** this is when it keeps dragging on” — **@deanrie** (staff, on long-running git thread [160777](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777))

---

## Theme breakdown (topic counts)

*Each count = distinct forum topics in the 50-topic sample where Glass/Agents Window is central. Topics may match multiple themes; counts below are primary categorization.*

| Theme | Topics | ~Forum posts | Staff “known issue”? |
|-------|--------|--------------|----------------------|
| **Agent workflow & chat UX** | 16 | ~53 | Partial (silent errors, Review badge, Archive vs Delete) |
| **Integrations (MCP, BYOK, models, Automations)** | 11 | ~56 | Mixed (BYOK thread very active: 31 posts) |
| **Git & SCM** | 9 | ~56 | Yes (`GlassDiffService`, branch switcher) |
| **Performance & stability** | 8 | ~39 | Yes (memory, CPU, lag, crashes, timeouts) |
| **Glass vs Classic / Editor window** | 7 | ~32 | Partial (routing fix acknowledged) |
| **UI, input & display** | 7 | ~22 | Mixed |
| **Remote / Dev Containers / WSL** | 3 | ~42 | WSL branch bug known; Dev Containers next |
| **File tree & explorer** | 3 | ~6 | Yes (stale/empty tree) |
| **Feature requests** | 5 | ~26 | Some intentional product choices (Archive) |

---

## Bugs reported (with quotes & user counts)

### 1. Performance & resource usage — **8 topics**, **~39 posts**

| Topic | Users / engagement | Quote |
|-------|-------------------|-------|
| [Cursor Runaway memory usage](https://forum.cursor.com/t/cursor-runaway-memory-usage/161852) | 2 participants, 23 views | “twice today I killed it at **100GB** and **89GB**” — **@Brad_Hefta-Gaub** |
| [Agent window makes my pc on fire](https://forum.cursor.com/t/agent-window-makes-my-pc-on-fire/161743) | 2 participants, 26 views | “temperature reached **85 degrees**” vs 65 after turning off Agents Window — **@MarceloDiani** |
| [Laggy typing in agents window](https://forum.cursor.com/t/laggy-typing-in-agents-window/161639) | 4 posts | Staff: “Agents window = Glass layout” |
| [Getting repeated Agent Execution Timed Out](https://forum.cursor.com/t/getting-repeated-agent-execution-timed-out-error/161576) | 7 posts | Blocks all agent work; trust-workspace variant noted by staff |
| [Open Editor Window Crash](https://forum.cursor.com/t/open-editor-window-crash/161420) | 4 posts | Glass renderer crash on Editor transition |
| [Cursor 3.0.16 crashes on Intel Mac](https://forum.cursor.com/t/cursor-3-0-16-crashes-immediately-on-startup-on-intel-mac-running-macos-14-8-7/161482) | 16 posts | Startup crash; downgrade to 2.6 suggested |
| [Unwanted selfdeleting of Cursor APP](https://forum.cursor.com/t/unwanted-selfdeleting-of-cursor-app/161968) | 2 posts (new May 30) | App disappears briefly when closing Agents view |

**Staff:** Memory growth on “5–10 agents over 4–5 hours” is a **known usage pattern** — **@mohitjain** on memory thread.

---

### 2. Git & SCM — **9 topics**, **~56 posts**

| Topic | Users / engagement | Quote / signal |
|-------|-------------------|----------------|
| [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777) | 18 posts, 11 replies | `[GlassDiffService] getGitRoot returned empty for known cwd` — staff **@deanrie** |
| [WSL branch list does not load](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) | **10 participants**, 187 views | “stays on **Loading branches…** indefinitely” — **@Robert_Luo** |
| [Cursor 3.6.6 — new Git repos not detected](https://forum.cursor.com/t/cursor-3-6-6-on-windows-does-not-detect-newly-initialized-git-repositories-in-new-empty-projects/161630) | 2 posts | Same `getGitRoot` empty signature — staff **@mohitjain** |
| [Revert changes not actually reverting](https://forum.cursor.com/t/revert-changes-not-actually-reverting/161833) | 2 posts | Glass layout |
| [Status bar comma-separated branches](https://forum.cursor.com/t/status-bar-shows-comma-separated-git-branches-from-multiple-repos-in-multi-root-workspace/161885) | 1 post | Multi-root confusion |
| [Branch Swapping in Glass View](https://forum.cursor.com/t/branch-swapping-in-glass-view/156186) | 7 posts | Cannot change branch without `git checkout` |

---

### 3. Remote / Dev Containers / WSL — **3 topics**, **~42 posts**

| Topic | Users / engagement | Quote / status |
|-------|-------------------|----------------|
| [Dev container remotes don't work with Glass](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214) | 22 posts, 7 replies | “Extension ‘Dev Containers’ is required…” loop — **@Evgenij_Zhukov** et al. |
| [Agents window SSH remote files not sync](https://forum.cursor.com/t/agents-window-ssh-remote-project-files-not-sync/161438) | 2 posts | Known file-tree refresh bug — **@mohitjain** |
| WSL branch thread (above) | 10 participants | Git context provider not registering on remote host — **@deanrie** May 30 |

**Staff update:** “**WSL support in the Agents Window shipped recently**, and **Dev Containers is next**. No ETA yet.” — **@mohitjain**

---

### 4. File tree & explorer — **3 topics**, **~6 posts**

| Topic | Quote |
|-------|-------|
| [Explorer: one folder expands empty](https://forum.cursor.com/t/explorer-one-folder-expands-empty-cmd-p-still-finds-files-large-macos-workspace/161732) | “caches an **empty folder listing** after a burst of FS events” — staff **@deanrie** |
| [File panel (cmd+g) not opening subfolders](https://forum.cursor.com/t/cursor-agents-window-file-panel-cmd-g-randomly-not-opening-subfolders/161882) | 1 post |
| SSH sync thread (above) | Tree doesn’t refresh after agent edits |

---

### 5. Agent workflow & chat UX — **16 topics**, **~53 posts**

| Topic | Posts | Issue |
|-------|-------|-------|
| [Can't start new agent chats](https://forum.cursor.com/t/cant-start-new-agent-chats/161701) | 3 | First submit errors → agent archived, **no error banner** |
| [Lost button Review in agent window](https://forum.cursor.com/t/lost-button-review-in-agent-window/161700) | 9 | Review badge missing in Glass 3.5.x |
| [Design Mode + Multitask borked](https://forum.cursor.com/t/design-mode-multitask-borked/161704) | 3 | Focus/text reset when parallel agent streams |
| [Background subagent permission prompt](https://forum.cursor.com/t/background-subagent-can-get-stuck-when-permission-prompt-disappears-and-the-agent-list-does-not-show-that-attention-is-required/161781) | 5 | Stuck agents, no attention indicator |
| [Subagent Allow/Stop layout shift](https://forum.cursor.com/t/subagent-allow-stop-button-layout-shift-causes-accidental-agent-termination/161707) | 2 | Accidental termination |
| [Agent injects fake user_query](https://forum.cursor.com/t/agent-appears-to-inject-fake-user_query-human-transcript-and-treat-it-as-my-input/161669) | 4 | Trust/safety concern |
| [Glass workspace folders changed to none](https://forum.cursor.com/t/glass-3-4-17-workspace-folders-changed-to-none-agent-chat-messages-dropping-mid-session-macos-apple-silicon/161190) | 3 | Messages dropping mid-session |
| [Unable to start cloud agent from Agents Window](https://forum.cursor.com/t/unable-to-start-a-cloud-agent-from-the-agents-window-but-does-work-from-cursor-com-agents/161554) | 5 | Works on cursor.com/agents only |

---

### 6. Glass vs Classic / Editor window — **7 topics**, **~32 posts**

| Topic | Posts | Quote |
|-------|-------|-------|
| [How can I turn off agents window](https://forum.cursor.com/t/how-can-i-turn-off-agents-window/157666) | **18** | “stop Agents Window completely. **really annoying**” — **@Ron_Yan** |
| [--classic does not bypass Glass CLI routing](https://forum.cursor.com/t/classic-and-cursor-editor-do-not-bypass-glass-cli-folder-routing-3-5-38/161894) | 2 | Staff **@Colin**: “**annoying our devs too**… We're fixing it” |
| [View code in Agents Window](https://forum.cursor.com/t/view-code-in-agents-window/161594) | 2 | Staff: no full IDE in Glass yet — use Editor Window |
| [Inline diffs need restart](https://forum.cursor.com/t/inline-diffs-need-a-restart-to-show/161966) | 2 (new) | Diffs invisible until Editor restart |
| [Chat-first mode without auto-focusing editor](https://forum.cursor.com/t/chat-first-mode-agent-work-without-auto-focusing-editor/161925) | 1 | Feature-oriented |
| [Open Editor Window wrong workspace](https://forum.cursor.com/t/open-editor-window-on-an-agent-focuses-an-unrelated-workspace-instead-of-opening-one-for-that-agent/161593) | 3 | Workspace focus bug |

---

### 7. Integrations — **11 topics**, **~56 posts**

| Topic | Posts | Issue |
|-------|-------|-------|
| [GPT-5.5 BYOK not working](https://forum.cursor.com/t/gpt-5-5-byok-not-working/160004) | **31** | Highest-engagement thread in sample |
| [Automations page doesn't load](https://forum.cursor.com/t/automations-page-doesnt-load/161919) | 3 (new) | “**Unable to load automations**” — **@aldo** |
| [cursor-backend-control not registered](https://forum.cursor.com/t/cursor-backend-control-is-declared-but-not-registered-at-runtime/161965) | 3 (new) | Blocking MCP for Automations API |
| [Composer 2.5 Fast not working](https://forum.cursor.com/t/composer-2-5-fast-not-working/161545) | 3 | |
| [Explore defaults to FAST](https://forum.cursor.com/t/explore-defaults-to-fast/161658) | 5 | Model variant ignored |
| [Failed to load Java Extensions Pack](https://forum.cursor.com/t/failed-to-load-java-extensions-pack/161646) | 2 | |

**Staff on Automations:** “brand-new feature, so some early rough edges are possible” — **@deanrie**

---

## Feature requests

| Request | Topics | Users signal | Staff response |
|---------|--------|--------------|----------------|
| **Disable / opt out of Agents Window by default** | 1 (18 posts) | **~10 users** frustrated | Workarounds: classic, New Window from taskbar |
| **Restore Delete alongside Archive** | 1 (5 posts) | **@JHWebpt** + others | Delete → Archive intentional in Glass; parity requested across views |
| **Full IDE inside Glass** (symbols, search, inline edit) | 1 | — | Not supported; use Editor Window |
| **Chat-first without editor focus steal** | 1 | 1 post | — |
| **Hotkey: toggle BYOK API key visibility** | 1 | 1 post | — |

---

## Actionable insights (prioritized)

| Priority | Insight | Evidence |
|----------|---------|----------|
| **P0** | Fix memory leak on long multitask Glass sessions | 100GB+ reports; staff acknowledges pattern |
| **P0** | Stabilize Glass git provider (`getGitRoot` empty) | 9 topics; org repos, Windows new repos, Changes panel |
| **P1** | Ship Dev Containers in Agents Window | 22-post thread; WSL done, Dev Containers “next” |
| **P1** | Fix `--classic` / `cursor editor` CLI routing | Internal + user pain; fix in progress per **@Colin** |
| **P1** | Automations page reliability + register `cursor-backend-control` MCP | 2 new May 30 threads; blocking programmatic use |
| **P2** | Show visible errors when first agent submit fails | Silent archive + text returned to input |
| **P2** | File tree refresh after agent edits / SSH | Empty folder cache; SSH sync |
| **P2** | WSL branch switcher on remote extension hosts | 10 participants; staff +1 May 30 |
| **P3** | UX parity: Delete in Glass view, Review badge visibility | Archive change confused users; Review badge intermittent |

---

## Methodology

- Pulled [Discourse search JSON](https://forum.cursor.com/search.json?q=glass) (`50` topics, sorted by latest post).
- Fetched OP text and participant counts for high-engagement threads via `/t/{slug}/{id}.json`.
- Excluded unrelated matches (e.g. “glassmorphic” UI showcase) where not about Cursor Glass layout.
- User counts = `participants` array length from topic JSON where available; otherwise `reply_count + 1` (OP) as lower bound.

---

*Generated by Cursor automation `glass-forum-feedback-report` cron (2026-05-30).*
