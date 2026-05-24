# Cursor Glass / Agents Window — Forum feedback digest

**Source:** [forum.cursor.com search: `glass`](https://forum.cursor.com/search?q=glass)  
**Collected:** 2026-05-24 (Discourse `search.json`, first 5 pages)  
**Scope note:** The query matches many threads because diagnostics include `Layout: glass`. This report prioritizes **Agents Window / Glass UI** topics (tag `agents-window` where present), staff replies, and titles/excerpts that describe product behavior—not unrelated hits that only mention the word “glass” in passing.

## Quantitative snapshot

| Metric | Value |
|--------|------:|
| Search result pages fetched | 5 |
| Posts in combined sample | 250 |
| Distinct posters (usernames) in sample | 129 |
| Distinct topics in sample | 249 |
| Topics tagged `agents-window` in sample | 133 |
| Combined `posts_count` on `agents-window` topics (forum-reported activity) | 643 |

## Executive summary

Users are **actively adopting Glass** (Agents Window) but report **reliability and parity gaps** versus the classic editor and the web app. **Crashes and renderer failures** (including staff-tracked tooltip/OOM patterns), **agent execution timeouts**, and **Git/SSH edge cases** dominate bug-style threads. **Feature requests** cluster around **defaulting to the classic editor**, **sidebar organization** (rename projects, grouping), **keyboard parity** (Enter to approve commands, Escape in embedded editors), and **first-class Git** without routing everything through the agent. **Sentiment** is mixed: appreciation for fast support responses appears alongside frustration about **discoverability** (two different Settings surfaces, simplified Glass UI vs VS Code expectations).

## Themes (with quotes and scale)

### 1. Default layout and editor recovery (classic vs Glass)

- **What users say:** Thread *“Set editor as default window”* (active through 2026-05-24) centers on wanting the familiar editor-first experience after Cursor 3 / Glass. Separate feature thread: *“Cursor 3 on Windows often reopens in Glass/Agents mode instead of the classic editor… Please add visible [layout controls]”* — excerpt stresses recovery via **File → Open Editor Window** and command palette steps **not surfaced in Cursor Settings → General**.
- **Staff signal:** `@kevinn` notes work on **themes for the Agents Window** (early beta), responding to Glass UX feedback in chat/font threads.
- **Scale (keyword-matched topics in this search batch):** ~12 topics; ~10 distinct sample posters touching those threads.

### 2. Crashes, renderer instability, and OOM

- **What users say:** *“Open Editor Window Crash”* — *“The Editor Window crashes after seconds when I try to open it”* (`Cmd+Shift+N`). *“Glass mode agent window crashes renderer process with Tooltip infinite render loop (v3.5.17)”* — severity called out in title; `@mohitjain` (staff): *“This is a known bug with the Glass mode agent window… Tooltip render cycle leading to renderer OOM, code 5”*. `@deanrie` references collecting **Crashpad minidumps** for *“Glass renderer crash”* diagnosis.
- **Scale:** ~33 topics matched crash/OOM/renderer language; ~18 distinct sample posters.

### 3. Git in Glass (provider bugs, workflow friction)

- **What users say:** *“Broken git changes in 3.4.x”* excerpt: git *“completely broken”* on 3.4.x for some users. `@deanrie` (staff) on org repos: *“The signature matches what we're already tracking: a Windows-s…”* (truncated). *“Git actions - Agents window”* — *“Adding a message to the thread to tell the agent to do something with git is so slow… Compare that to Codex”*. `@deanrie` on direct commits: *“We're looking into a direct non-agent commit flow… don't have an exact ETA for when it'll ship in the Glass UI yet… workaround, the SCM panel in the editor window”*.
- **Scale:** ~37 topics touched git/PR/worktree wording; ~25 distinct sample posters.

### 4. Agent execution timeouts and extension host

- **What users say:** *“The agent execution provider did not respond in time”* — excerpt cites `ERROR_EXTENSION_HOST_TIMEOUT` / *“Agent Execution Timed Out”*. Related: *“Cursor agent execution timeout (‘deadline_exceeded’)”* in Glass layout reports.
- **Staff signal:** `@deanrie` ties some timeouts to **untrusted workspace** and `cursor-agent-exec` not activating—*“you'll only see a timeout with no trust prompt”*.
- **Scale:** ~11 topics; ~7 distinct sample posters in the matched set.

### 5. Keyboard and shell approval parity

- **What users say:** *“Enter key does not approve shell commands in Agents Window (Glass UI); mouse click works”*. *“ESC key (exit vim insert mode) doesn't work in Glass”* — contrast with classic window where Escape works. `@rohitpaulk` still seeing issues after a fix attempt: *“Tried 3.3, still doesn't work”* (reply in ESC/vim thread).
- **Scale:** ~8 topics; ~8 distinct sample posters (high “unique user / topic” ratio = concentrated pain point).

### 6. Remote SSH and file sync in Agents Window

- **What users say:** *“Agents window ssh remote project files not sync”*. *“Cursor3+Remote ssh extension+degraded performance bug”* — TL;DR excerpt: under stress, Cursor may *“continue working reading local files instead of remote files”*. *“Unable to connect when ssh is running on other ports than 22”*.
- **Scale:** ~14 topics; ~9 distinct sample posters.

### 7. Cloud agents: desktop vs web parity

- **What users say:** *“Terminal for cloud agents not loading in Agents window (but is loading on https://cursor.com/agents/)”*. `@deanrie`: *“transport for the cloud agent tmux/WebSocket terminal can silently fail in the Electron window, even though it works in the browser”*. *“No option to share demo in cursor agents window on desktop (only web)”*. *“Agents Window in Cursor Desktop shows ‘Files are not available for self-hosted workers from the web’”*.
- **Scale:** ~14 topics; ~10 distinct sample posters.

### 8. Workspace integrity and Agents UI state

- **What users say:** *“Glass 3.4.17 — ‘Workspace folders changed to none’ + agent chat messages dropping mid-session”*. `@mohitjain`: *“on-disk transcript surviving… confirms the issue is in the UI rendering layer, not the agent process itself”*. *“File tree in Agent Window does not always refresh”*. *“Agent's Grep/Glob tools silently return zero results inside any Cursor-managed Worktree”*.
- **Scale:** ~23 topics; ~17 distinct sample posters.

### 9. Performance and visual polish

- **What users say:** *“Cursor UI slow when opening an existing chat”* — excerpt: ~20 seconds to switch chats. *“V3.5.17 - Chat font size seems to be bigger than code”*. *“Agents Window syntax highlighting is broken”* for some languages (e.g. Vue called out in excerpt).
- **Scale:** ~12 topics; ~10 distinct sample posters.

### 10. Plan mode and chat continuity

- **What users say:** *“Plan Mode: Was ‘build using a new agent’ removed?”* *“Cursor Agent keeps skipping questions in plan mode”*. Broader chat UX: *“The content of the file is newer…”* thread (plan-mode tag) describes disruptive overwrite prompts while iterating.
- **Scale:** ~11 topics; ~9 distinct sample posters.

### 11. Discovery: two Settings worlds and “missing” VS Code features

- **What users say:** `@Niki_Vankerk` quoting support: *“Your version info shows Layout: glass, which means you're currently in the Agents Window, Cursor 3's new agent-focused interface. This is intentionally simplified and doesn't support VS…”* (truncated). `@deanrie`: *“You've opened the wrong Settings window. Those are the glass/Agents window settings, so the option you need won't be there… Open Editor Window… Search…”*.
- **Scale:** ~15 topics; ~14 distinct sample posters.

### 12. PR / worktree quality-of-life

- **What users say:** *“Manually PR linking”* — *“there is an unlink PR option in the Glass interface… there isn’t complementary link PR command”*.
- **Scale:** Subset of Git theme; small but explicit feature gap.

---

## Sentiment (qualitative)

- **Negative / urgent:** crashes, timeouts, SSH/sync failures, web-vs-desktop parity—users frame these as **blockers** to daily work.
- **Constructive:** detailed repros with `Layout: glass` version blocks; appreciation when staff confirm **known issues** and logging.
- **Mixed / onboarding:** new users confused why **extensions or keybindings “vanished”**—often explained as Glass’s simplified surface vs editor window.

## Actionable insights (for product triage)

1. **Unify recovery paths in-product:** Make “open classic editor” and **layout defaults** discoverable without the command palette (surfaces repeatedly requested).
2. **Treat keyboard parity as P0-adjacent:** Enter-to-approve and Escape-for-Vim are **high-signal, multi-user** regressions for power users.
3. **Keep closing the Electron vs browser gap** for cloud agents (terminal transport, share/demo, self-hosted file visibility)—users routinely compare desktop to `cursor.com/agents`.
4. **Trust + agent exec:** When workspace trust blocks execution, **surface a prompt** instead of opaque timeouts (`cursor-agent-exec`).
5. **Git:** Prioritize **non-agent SCM actions** in Glass and Windows org-repo provider bugs—emotional comparison to Codex shows workflow competitiveness.
6. **Rendering stability:** Tooltip/OOM and “workspace folders → none” threads point at **UI layer** issues; continueCrashpad/minidump collection playbooks in forum responses.

## Slack delivery

**Not posted:** Slack workspace integration returned `account_inactive` at send time. Paste this file or regenerate from the same Discourse query when Slack is re-authorized.
