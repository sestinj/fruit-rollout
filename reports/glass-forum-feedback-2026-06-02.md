# Cursor Glass — Forum Feedback Report

**Source:** [forum.cursor.com/search?q=glass](https://forum.cursor.com/search?q=glass) (Discourse JSON, pages 1–3)  
**Report date:** 2026-06-02 (daily cron automation)  
**Sample:** **150 topics** | **80 topics** with activity since 2026-05-25  
**Peak activity:** 2026-05-28 → 2026-06-02 (June 2: MCP/worktree, sidebar, self-hosted runner, extension-host stalls)

---

## Executive summary

Glass (Agents Window) forum traffic remains **overwhelmingly bug- and friction-driven**. The largest buckets are **agent/chat UX** (55 topics), **Git/SCM** (23 topics), and **performance/crashes** (14 topics). Sentiment among power users is **mixed-to-frustrated**; staff (`@deanrie`, `@mohitjain`, `@Colin`, `@saad`) are responsive and label many issues as known, but **ETAs are rare** for git, performance, and Glass-specific regressions.

**New since last report (2026-06-01):**

- **Sidebar:** “Remove from Sidebar” deletes all worktrees/branches for a repo, not just the selected entry ([162210](https://forum.cursor.com/t/remove-from-sidebar-unexpectedly-removes-other-projects-from-the-sidebar/162210)).
- **Cloud/self-hosted:** macOS Glass app blocks new threads with self-hosted runners (“No matching self-hosted worker is eligible”) while web works ([162209](https://forum.cursor.com/t/self-hosted-runner-not-eligible-in-macos-app-works-in-web/162209)).
- **MCP:** `move_agent_to_root` hangs / fails in git worktrees on Glass 3.6.31 ([162230](https://forum.cursor.com/t/cursor-app-control-mcp-tool-move-agent-to-root-hangs-indefinitely-never-returns/162230), [159576](https://forum.cursor.com/t/move-agent-to-root-mcp-fails-in-git-worktrees/159576)).
- **Extension hosts:** Post-update window stalls persist on 3.6.31 (variant after 3.6.21 fix) ([160630](https://forum.cursor.com/t/bug-window-initialization-stalls-after-auto-update-extension-hosts-spawn-but-never-become-responsive/160630)).
- **Sandbox asymmetry:** `gh` blocked in Agents Window but works in repo window; workaround via `~/.cursor/sandbox.json` ([162146](https://forum.cursor.com/t/cursor-in-agents-window-cant-access-github-via-gh-while-it-can-in-the-repo-window/162146)).

**Top actionable themes for product/engineering:**

1. **Git & SCM in Glass** — Windows `getGitRoot` / empty Changes panel; WSL branch picker stuck on “Loading branches…”; inline diffs requiring restart.
2. **Performance & stability** — Runaway memory (89–100GB reports), high CPU/thermals, extension-host init after updates, renderer crashes (`RangeError` in `setCardContentReady`).
3. **Escape hatch / Editor default** — Users want IDE-first; CLI still routes to Glass; `--classic` bypass incomplete (staff acknowledged).
4. **Remote workflows** — Dev Containers still unsupported (WSL shipped but branch/git pain remains); self-hosted runners broken in macOS Glass.
5. **Agent UX & discoverability** — Plan Mode “Build in New Agent” hidden/missing in Glass; workspace trust prompt absent (silent timeouts); Archive vs Delete parity; usage-limit UI spawning agents.

---

## Overall sentiment

| Signal | Assessment |
|--------|------------|
| **Tone** | Mostly critical / workflow-blocking; praise is rare in Glass-tagged threads |
| **Power users** | Multitask agents, git, WSL/Dev Containers, and “turn off Glass” dominate |
| **Staff posture** | Active; many “known issue / on radar”; several **by-design** changes (secondary sidebar, Delete→Archive) |
| **Workarounds** | `cursor --classic`, Open Editor Window, `~/.cursor/sandbox.json`, Reload Window, downgrade to 3.3.x for git |

**Representative user quotes:**

> “When I right-click a project in the **Glass / Agents sidebar** and choose ‘Remove from Sidebar’… **other unrelated projects also disappear**” — **@j-r-b_oxyad** ([162210](https://forum.cursor.com/t/remove-from-sidebar-unexpectedly-removes-other-projects-from-the-sidebar/162210))

> “When using a self-hosted agent in **macOS app (Cursor Glass)**… stuck **‘Setting up environment’**… **‘No matching self-hosted worker is eligible’**” — **@chris.in_action** ([162209](https://forum.cursor.com/t/self-hosted-runner-not-eligible-in-macos-app-works-in-web/162209))

> “Once I update to 3.4.x **git changes are completely broken**… Not a single 3.4.x version works for me” — **@ORanuare** ([160777](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777)) — **20 posts**

> “**twice today I killed it at 100GB and 89GB**” — **@Brad_Hefta-Gaub** ([161852](https://forum.cursor.com/t/cursor-runaway-memory-usage/161852))

> “I also **can’t see** this feature when using the new **Glass layout mode**, and we **really DO need** this feature” (Plan → Build in New Agent) — **@Sergio_Agosti** ([161151](https://forum.cursor.com/t/plan-mode-was-build-using-a-new-agent-removed/161151))

> “Dev container support is a **hard blocker** for us to migrate to the new UI” — **@love_chaos** ([156214](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214)) — **22 posts**

**Staff quotes (direction / status):**

> “In the **Glass sidebar**, Remove from Sidebar **removes all worktrees and branches** linked to the same repo” — **@deanrie** ([162210](https://forum.cursor.com/t/remove-from-sidebar-unexpectedly-removes-other-projects-from-the-sidebar/162210))

> “We're **not planning to bring back** the old behavior” (secondary sidebar extensions) — **@deanrie** ([156491](https://forum.cursor.com/t/extension-no-longer-supported-in-second-sidebar/156491))

> “Agreed, it's annoying **our devs too**… when i open from a terminal it means i want to explore the codebase in an ide and its **always a dance** to get there **We're fixing**” — **@Colin** ([161894](https://forum.cursor.com/t/classic-and-cursor-editor-do-not-bypass-glass-cli-folder-routing-3-5-38/161894))

> “**WSL support in the Agents Window shipped** recently, and **Dev Containers is next**. No ETA yet” — **@mohitjain** ([156214](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214))

---

## Theme breakdown (150 topics)

| Theme | Topics | ~Reporting users* | Total posts (sum) | Staff “known”? |
|-------|--------|-------------------|-------------------|----------------|
| **Agent / chat / review UX** | 55 | 32 | 223 | Partial |
| **Other Glass-related** | 29 | 23 | 150 | Varied |
| **Git / branches / SCM** | 23 | 11 | 126 | Yes |
| **Performance / crashes** | 14 | 6 | 65 | Yes (rare ETA) |
| **Extensions / MCP / layout** | 12 | 7 | 93 | Mixed (some by design) |
| **WSL / SSH / Dev Containers / self-hosted** | 8 | 3 | 54 | WSL shipped; Dev Containers next |
| **Escape hatch / Editor default** | 5 | 3 | 58 | Partial (fix acknowledged) |
| **Automations / cloud** | 3 | 2 | 10 | New surface |

\*Unique non-staff usernames in search-result post snippets per bucket (undercounts vs full thread participation).

---

## Feature requests

| Request | Users / engagement | Quote |
|---------|-------------------|-------|
| [Set editor as default window](https://forum.cursor.com/t/set-editor-as-default-window/159979) | High engagement (prior cycles) | Users want IDE-first startup, not Agents Window |
| [Plan Mode: Build in New Agent](https://forum.cursor.com/t/plan-mode-was-build-using-a-new-agent-removed/161151) | **9 posts**, multiple users | “**really DO need** this feature” in Glass — **@Sergio_Agosti** |
| [Restore Delete alongside Archive](https://forum.cursor.com/t/restore-delete-option-alongside-archive-in-chat-history/154601) | **6 posts** | Glass vs legacy sidebar **Delete/Archive inconsistency** — **@JHWebpt** |
| [Chat-first without auto-focusing editor](https://forum.cursor.com/t/chat-first-mode-agent-work-without-auto-focusing-editor/161925) | 2 posts | Agent work without editor focus steal |
| [Hotkey: Toggle OpenAI API key in Agent Window](https://forum.cursor.com/t/hotkey-toggle-openai-api-key-in-agent-window/161905) | 1 topic | BYOK toggle missing in Glass |
| [Branch + worktree support](https://forum.cursor.com/t/cursor-glass-branch-worktree-support/156327) | Ongoing | Worktrees needed for parallel agents |

---

## Bugs reported (with quotes & user counts)

### 1. Git / SCM — **23 topics**, **~11 reporting users**, **126 posts**

| Topic | Engagement | Quote |
|-------|------------|-------|
| [Broken git changes in 3.4.x](https://forum.cursor.com/t/broken-git-changes-in-3-4-x/160777) | **20 posts** | “git changes are **completely broken**” — **@ORanuare** |
| [WSL branch list does not load](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) | **18 posts** | “**Loading branches…**” stuck — staff: Glass branch switcher on remote hosts |
| [Changes View stuck Initialize Repository](https://forum.cursor.com/t/changes-view-is-stuck-in-initialize-repository/162005) | 2 posts | Staff: “**known bug in the Glass layout**” (Windows) — **@deanrie** |
| [Cursor 3.6.6 Git not detected (Windows)](https://forum.cursor.com/t/cursor-3-6-6-on-windows-does-not-detect-newly-initialized-git-repositories-in-new-empty-projects/161630) | 2 posts | `getGitRoot returned empty` — **@mohitjain** confirms Glass git bug |
| [Inline diffs need restart](https://forum.cursor.com/t/inline-diffs-need-a-restart-to-show/161966) | 4 posts | Review/diff visibility regression in Glass |

### 2. Performance & stability — **14 topics**, **~6 users**, **65 posts**

| Topic | Quote |
|-------|-------|
| [Cursor Runaway memory usage](https://forum.cursor.com/t/cursor-runaway-memory-usage/161852) | “**100GB and 89GB**” — **@Brad_Hefta-Gaub**; staff: known with 5–10 agents over 4–5h |
| [Agent window makes my pc on fire](https://forum.cursor.com/t/agent-window-makes-my-pc-on-fire/161743) | High CPU cluster in Glass — **@deanrie** |
| [Laggy typing in agents window](https://forum.cursor.com/t/laggy-typing-in-agents-window/161639) | Input lag in Glass layout |
| [Window initialization stalls after auto-update](https://forum.cursor.com/t/bug-window-initialization-stalls-after-auto-update-extension-hosts-spawn-but-never-become-responsive/160630) | Ext hosts spawn but never respond; **recurred on 3.6.31** — **@sbsUtl** |
| [RangeError in setCardContentReady](https://forum.cursor.com/t/rangeerror-invalid-array-length-in-setcardcontentready-crashes-renderer-code-5-during-agent-loop/162101) | Renderer crash during agent loop (Jun 1) |

### 3. Remote & cloud — **8 topics**, **~3+ users**, **54 posts**

| Topic | Quote |
|-------|-------|
| [Dev container remotes don't work with Glass](https://forum.cursor.com/t/dev-container-remotes-dont-work-with-glass/156214) | **22 posts** — hard blocker for teams |
| [Self hosted runner not eligible (macOS Glass)](https://forum.cursor.com/t/self-hosted-runner-not-eligible-in-macos-app-works-in-web/162209) | New Jun 2 — works in web, not macOS app |
| [WSL branch list](https://forum.cursor.com/t/wsl-branch-list-does-not-load-cannot-use-link-to-master/159097) | WSL git context still broken for branch picker |

### 4. Agent / chat UX — **55 topics**, **~32 users**, **223 posts**

| Topic | Quote |
|-------|-------|
| [Can't start new agent chats](https://forum.cursor.com/t/cant-start-new-agent-chats/161701) | First submit errors → agent archived, **no error banner** |
| [Agent execution timed out during planning](https://forum.cursor.com/t/agent-execution-timed-out-during-agent-planning/162050) | Missing workspace trust prompt in Glass — **@mohitjain** |
| [Usage-limit handling breaks model selection](https://forum.cursor.com/t/usage-limit-handling-breaks-manual-model-selection-misleading-switched-to-composer-2-5-copy-fallback-fails-ui-spawns-agents/162142) | Misleading copy, UI jumps, spawns agents (Jun 1) |
| [Cursor Agent Delete → Archive](https://forum.cursor.com/t/cursor-agent-delete-feature-missing-in-latest-update/161619) | By design in Glass; users want Delete back |
| [Design Mode + Multitask borked](https://forum.cursor.com/t/design-mode-multitask-borked/161704) | Focus/text loss when parallel agents stream |
| [ESC / vim insert mode](https://forum.cursor.com/t/esc-key-exit-vim-insert-mode-doesnt-work-in-glass/157787) | Keybinding regression — bug reopened |

### 5. Extensions, MCP, sandbox — **12+ topics**, **~7 users**, **93 posts**

| Topic | Quote |
|-------|-------|
| [Extension no longer in second sidebar](https://forum.cursor.com/t/extension-no-longer-supported-in-second-sidebar/156491) | **14 posts** — no rollback planned |
| [gh blocked in Agents Window](https://forum.cursor.com/t/cursor-in-agents-window-cant-access-github-via-gh-while-it-can-in-the-repo-window/162146) | Sandbox blocks `api.github.com`; asymmetry vs repo window |
| [GPT-5.5 BYOK not working](https://forum.cursor.com/t/gpt-5-5-byok-not-working/160004) | **33 posts** — model name / BYOK regression |
| [MCP move_agent_to_root hangs](https://forum.cursor.com/t/cursor-app-control-mcp-tool-move-agent-to-root-hangs-indefinitely-never-returns/162230) | New Jun 2, Glass 3.6.31 |
| [Failed to load Java Extensions Pack](https://forum.cursor.com/t/failed-to-load-java-extensions-pack/161646) | **8 posts** — Glass + Java |

### 6. Escape hatch / layout — **5+ topics**, **~3 users**, **58+ posts**

| Topic | Quote |
|-------|-------|
| [--classic doesn't bypass CLI routing](https://forum.cursor.com/t/classic-and-cursor-editor-do-not-bypass-glass-cli-folder-routing-3-5-38/161894) | **@Colin**: fix in progress |
| [Remove from Sidebar over-deletes](https://forum.cursor.com/t/remove-from-sidebar-unexpectedly-removes-other-projects-from-the-sidebar/162210) | Jun 2 — known bug |
| [Explorer empty folder / Cmd+P works](https://forum.cursor.com/t/explorer-one-folder-expands-empty-cmd-p-still-finds-files-large-macos-workspace/161732) | Glass file tree cache bug |

---

## Common pain points (ranked)

1. **Git/Changes unusable on Windows** — org repos, empty panel, init stuck, new repos not detected.
2. **Can't use Glass for real dev environments** — Dev Containers, self-hosted runners (macOS), WSL branch picker.
3. **Resource hunger** — memory/CPU during heavy multitask agent sessions.
4. **Forced or confusing layout** — CLI opens Glass; hard to return to editor; 3.6.31 “huge agent window” reports.
5. **Silent or confusing agent failures** — trust prompt missing, first-submit archive, usage-limit UI.
6. **Feature discoverability in Glass** — Plan “Build in New Agent”, Review badge, secondary-sidebar extensions removed.
7. **Sandbox/tooling gaps** — `gh`, `required_permissions`, asymmetry vs classic Composer.

---

## Actionable insights

| Priority | Insight | Suggested action |
|----------|---------|------------------|
| **P0** | Windows Glass SCM (`getGitRoot` empty) blocks daily git workflow | Fix Glass SCM provider cwd/root detection; communicate workaround (Editor window SCM) |
| **P0** | Self-hosted runners broken in macOS Glass (Jun 2) | Parity with web runner eligibility; unblock “Setting up environment” |
| **P1** | Memory/CPU under 5–10 parallel agents | Cap/leak-fix agent session retention; surface memory guidance |
| **P1** | Dev Containers still top team blocker | Ship or narrow ETA; keep `--classic` / Open Editor Window prominent |
| **P1** | Extension-host init regressions on 3.6.31 | Track variant separately from 3.6.21 cleanup race |
| **P2** | Sidebar “Remove” deletes entire repo worktree set | Fix scope of removal; QA worktree-heavy users |
| **P2** | Plan Mode “Build in New Agent” invisible in Glass | Surface in Glass plan UI or document hidden flow |
| **P2** | Sandbox: `gh` / api.github.com | Align Agents Window sandbox with repo window or document `sandbox.json` |
| **P2** | CLI → Glass routing annoys users and staff | Ship `--classic` / editor-default routing fix (**@Colin** acknowledged) |
| **P3** | Delete→Archive, secondary sidebar | Expect continued forum noise; improve in-product explanation |

---

## Methodology

- Fetched `search.json?q=glass` pages 1–3 (150 unique topics).
- Classified topics by title keywords into primary buckets (topics may overlap conceptually).
- User counts = unique non-staff usernames in search-result post snippets per bucket (conservative lower bound).
- Validated quotes by fetching full topic JSON for high-engagement and Jun 1–2 threads.
- Versions cited in posts cluster around **3.5.33 – 3.6.31** with `Layout: glass`.

---

*Generated by Cursor automation (cron). Prior report: `glass-forum-feedback-2026-06-01.md`.*
