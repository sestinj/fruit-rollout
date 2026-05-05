# Cursor Glass — Forum analysis (Discourse search: `glass`)

**Source:** https://forum.cursor.com/search?q=glass  
**Fetched:** 2026-05-05 (Discourse `search.json` first page: **50 topics**, **50 matching posts** in the result set).  
**Slack:** Delivery was attempted to multiple workspace channels; all returned *“The Cursor bot is not in this channel. Invite the bot to the channel to use it with automations.”* Re-invite the automation bot to the target channel and re-run, or paste this file manually.

---

## How to read the numbers

| Metric | Meaning |
|--------|--------|
| **Threads** | Topics on the first search results page that were bucketed under the theme (max 50 across all themes). |
| **Posts (thread total)** | Sum of Discourse `posts_count` for those threads (all-time replies in each thread, not only Glass users). |
| **Users (search sample)** | Distinct non-`system` `username` values among the **50 posts** returned by the search API for that theme’s threads — **undercounts** megathreads because only one post per thread may appear in the sample. |

Forum UI states **“50+ results”** for the query; this report is based on the **first page** of hits.

---

## Executive summary

Feedback clusters around **reliability** (slowness, freezes, crashes, reconnect loops, agent timeouts), **parity with the classic editor** (extensions/MCP/hooks, dev containers, WSL git UI, LSP and keybindings, “Add to Chat”), **voice and microphone behavior** (explicit staff distinction: Agents/Glass vs IDE code paths), and **Git-centric workflows** (worktrees, branch switcher, wrong branch, moving agents to cloud). Staff replies often **confirm known bugs** and suggest **workarounds** but frequently cite **no ETA**, which shows up as a recurring pain point.

---

## Actionable insights (for product / eng)

1. **Extension-host parity for Glass** — Treat dev container timeouts, WSL branch/changes UI, and remote hosts (WSL/SSH) as one “remote + Glass” initiative; multiple threads and staff acknowledgements.
2. **Glass vs editor documentation** — Short, discoverable notes on: voice (where it works), chat history location, marketplace/extensions after login, and “View > Agents” only in editor layout.
3. **Worktrees + cloud** — Users report having to abandon worktrees to use `/cloud`; explicit product gap, not just a bug.
4. **Voice stack** — Align IDE vs Glass/Agents audio paths; document mic **toggle vs hotkey hold** workaround until fixed.

---

## Themes (with quotes and counts)

### 1) Voice and microphone (Glass/Agents vs IDE)

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 2 | 21 | 1 |

**Representative quotes (staff):**

> “The Agents or Glass surface uses a different code path that does include the file. We've reported this internally as a regression.”  
> — Context: voice works in Agents Window but not in IDE; silent stream / no transcription.

> “I've logged a bug for the Glass team… Workaround for now: Use the mic button toggle mode…”  
> — Context: Agent window microphone via **hotkey** (`^m`) drops speech at boundary; click-to-mic not affected.

**Pain points:** inconsistent voice between surfaces; hotkey-specific bugs.

---

### 2) Performance, freezes, crashes, reconnects

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 8 | 113 | 7 |

**Topic signals (titles/excerpts):** “unusable”, “extremely slow”, macOS freeze threads, memory leak when setting up workspace (Glass + multi-root called out by staff), Agent execution timed out, send-message render error, constant “Reconnecting…”.

**Sentiment:** High frustration; often tied to paid plans (“Ultra”) in thread titles.

---

### 3) Git, worktrees, branch UI, cloud migration

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 7 | 37 | 7 |

**Representative quotes:**

> “In general Glass owns all git ops.”  
> — On wrong-branch / worktree behavior expectations.

> “Right now I have to abandon the worktree and switch to the main checkout to move an agent to the cloud, which defeats the point.”  
> — `/cloud` migration from git worktrees (user: gabe).

> “This is a known bug with the Glass branch switcher on remote extension hosts like WSL and SSH, and we don't have a fix timeline yet.”  
> — Staff (WSL branch list / “Link to master”).

**Feature requests / gaps:** branch selector discoverability; worktree option visibility; cloud migration from worktrees.

---

### 4) Extensions, marketplace, MCP, hooks, login state

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 4 | 20 | 4 |

**Signals:** After logout/login, extensions/rules/skills missing and marketplace empty; MCP tool descriptors disappear after update; plugin hooks not loading.

**Pain points:** “Strange mode” after auth; trust in extension/MCP stack in Glass builds.

---

### 5) Dev containers / remotes + Glass

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 2 | 21 | 2 |

**Representative quote (user excerpt):** Agent window fails in dev container with `ERROR_EXTENSION_HOST_TIMEOUT` while normal editor window works.

**Megathread:** “Dev container remotes don't work with Glass” (merged reports).

---

### 6) WSL + Glass (git panel / extension loading)

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 1 | 8 | 1 |

**Staff paraphrase:** On WSL host, Glass shows “No uncommitted changes on your local branch” / “View Changes to main” while the user actually has uncommitted changes.

---

### 7) Self-hosted and cloud agents (setup, model selection, UI glitches)

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 5 | 15 | 5 |

**Signals:** “undefined/undefined” in Agents window for self-hosted worker; stuck cloud setup checklist; “Cursor unusable” (Ultra) threads with `Layout: glass` in diagnostics.

**Staff quote:**

> “This is a known bug with cloud agents launched from the Cursor desktop (Glass) UI. A fix has been merged to our main branch, but hasn't landed in the 3.2.x release…”

---

### 8) Shortcuts, LSP, “Add to Chat” in Agent window

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 4 | 23 | 1 |

**Staff quote:**

> “We're already tracking this on our side along with other Glass and LSP issues like Go to Definition and keybindings. I can't share an ETA for a fix yet.”

**Includes:** Ctrl+Space in Agent window (Python and others); Cmd+Enter in Glass (closed topic); Ubuntu Wayland Ctrl+C/V (closed topic).

---

### 9) Chat history, layout, setup / dashboard UI

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 4 | 11 | 3 |

**Staff quote:**

> “The ‘View > Agents’ option… is available only in the editor layout. You're on the Glass layout… In Glass, your chat history is the list of conversations in the left sidebar…”

**Other:** Web dashboard setup environment won’t dismiss; Cursor 3 UI/UX suggestions (split panels).

---

### 10) In-app browser, Design mode, links, images

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 6 | 28 | 5 |

**Signals:** Whitelist custom domains for Cursor browser; open links in Cursor’s browser; Design mode iframe inspect; image format not supported; image editing 400 errors / regressions.

---

### 11) BYOK / provider errors (Gemini)

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 1 | 49 | 1 |

**Note:** Large thread (`posts_count` 49); not Glass-specific but frequently reported with `Layout: glass` in diagnostics.

---

### 12) Automations, Bugbot, GitHub flows

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 2 | 8 | 1 |

**Staff quote:**

> “The automation Open PR action uses a separate PR creation path from the normal Glass / Cloud Agent flow, and that automation path currently creates PRs as drafts by default.”

**Other:** Bugbot → Glass flow reported broken (closed topic in sample).

---

### 13) SDK — local agents and context

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 1 | 3 | 1 |

**Signal:** Local agents not retaining conversation context between `agent.send()` calls.

---

### 14) Model picker / reasoning UX

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 1 | 6 | 1 |

**Signal:** Preference for reasoning level selection vs many duplicate model entries.

---

### 15) Glass Files view — Markdown rendering

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 1 | 4 | 0 |

Topic in sample was **auto-closed** (no recent poster in search hit list).

---

### 16) Thread-scoped code review

| Threads | Posts (thread total) | Users (search sample) |
|--------:|---------------------:|----------------------:|
| 1 | 7 | 1 |

**Signal:** Request for code review behavior scoped to the agent thread.

---

## User sentiment (qualitative)

- **Negative:** Strong language on unusable performance, freezes, and auth/extension loss.  
- **Mixed:** Appreciation when staff confirm regressions and offer workarounds; frustration when **no ETA** is repeated.  
- **Constructive:** Detailed repros with `Layout: glass` version blocks — indicates engaged power users.

---

## Methodology notes

- Themes were **manually bucketed** from topic titles, tags, excerpts, and the 50 post blurbs in `search.json` (staff vs user not distinguished in counts).  
- For **exact engagement**, export more pages of search results or query Discourse with higher page size if the forum allows.

---

## Slack delivery failure (ops)

Channels attempted: `product`, `feedback`, `continue-bot-test-channel`, `general`, `auto-continuous-ai-feed`.  
**Error (all):** *The Cursor bot is not in this channel. Invite the bot to the channel to use it with automations.*

**Next step:** Invite the Cursor automation app to the desired channel, then re-send this digest or point the cron to an allowed channel.
