# Cursor Glass — Community forum analysis

**Source:** [forum.cursor.com search: `glass`](https://forum.cursor.com/search?q=glass)  
**Collected:** 2026-05-01 (Discourse `search.json` first page: ~50 topics + post blurbs; one megathread fetched in full for quotes.)  
**Slack:** Delivery was attempted to `#feedback`, `#continue-bot-test-channel`, and `#general`; the workspace automation bot is not a member of those channels, so the report could not be posted to Slack from this environment.

---

## Executive summary

Forum traffic for “glass” clusters around the **Agents Window (Glass) as a second shell** that often diverges from the classic editor: **Dev Containers / WSL / remotes**, **git branch and worktree behavior**, **cloud agents and automations**, **MCP/plugins**, and **stability** (timeouts, reconnects, lost chat). Cursor staff are visible with workarounds (`cursor --classic`, “Open Editor Window”) and “known issue / fix merged” updates. The highest-leverage product moves are **honest UX when a path cannot work** (no install loops), **remote parity for branch/git UI**, and **shipping fixes** already acknowledged for cloud agents from Glass.

---

## Method and counting

- **Topics in sample:** 50 (first search results page; forum reports “50+ results”).
- **“User counts” in themes:** Number of **distinct topics** in this sample whose title/excerpt matches the theme (not deduplicated unique humans across the entire forum). Where a megathread spans many users, **post count** is noted separately.
- **Quotes:** Taken from public JSON (`cooked` HTML stripped to text in notes) or exact blurbs from search results.

---

## Theme 1: Dev Containers, WSL, and remotes (Glass / Agents Window)

| Metric | Value |
|--------|--------|
| **Topics in sample** | 6 |
| **Flagship thread posts** | 17 (“Dev container remotes don’t work with Glass”) |

**Pain points**

- Dev Containers (and related remote flows) **do not behave like classic Cursor**; users hit **install → reload → same prompt** loops.
- **Agent Window** can hit `ERROR_EXTENSION_HOST_TIMEOUT` in Dev Container while the **normal Editor window works** (split-brain reliability).
- Team-classified **known limitation**: Dev Containers / WSL not fully supported in Glass yet; SSH support called out as earlier milestone.

**Representative quotes**

- OP (Keith / `keith-bcr`): *“I get ‘Extension Dev Containers is required to open the remote window…’ but after reloading I still get the same error.”*
- Staff (Mohit / `mohitjain`): *“The prompt you’re seeing loops because the extension can’t actually activate in the Glass environment, even after installation.”*
- User (`love_chaos`): *“Dev container support is a hard blocker for us to migrate to the new UI… until that’s supported we’re stuck on the current UI.”*
- User (`keith-bcr`, follow-up): *“may be useful to have the tooltip indicate that instead of prompting for an action that won’t fix it!”*
- Thread title / excerpt: *“Agent Window fails in Dev Container with ERROR_EXTENSION_HOST_TIMEOUT, while normal Editor Window works”*

**Sentiment**

- **Frustration / blocker:** Multiple “unusable” / team-migration-blocked narratives; appreciation when staff explains *why* the loop happens.

**Actionable insights**

1. Replace looping “install extension” prompts with **explicit limitation copy** and a **single primary action** (e.g. Open Editor Window / classic mode) when the Agents host cannot activate remotes.
2. Treat **editor vs Agents Window parity** for devcontainers as a release criterion or clearly scoped “unsupported” surface.
3. Publish **one public tracking artifact** (changelog section or pinned forum topic) for Dev Container in Glass—staff noted there wasn’t a dedicated public feature request to follow.

---

## Theme 2: Git, branches, and worktrees

| Metric | Value |
|--------|--------|
| **Topics in sample** | 13 |

**Pain points**

- **Wrong branch** shown in Glass/Agents UI vs terminal or actual repo state; confusing with worktrees.
- **Branch switcher** issues on **WSL/SSH** remote extension hosts; editor window may load branches correctly while Agents path does not.
- Discoverability: **worktree** workflows assumed to be “Glass-owned” git operations—users unsure how UI maps to their mental model.

**Representative quotes**

- Topic excerpt (*Agents/Glass UI reports wrong branch*): *“In the new UI, branch handling can be very confusing… the UI is stuck on the wrong branch”*
- Staff (`deanrie`): *“same bug with the Glass branch switcher on remote extension hosts (WSL/SSH) as in the OP, and the fact that the Editor window loads the same branches fine matches the root cause”*
- User (`alexandrosandre`): *“In general Glass owns all git ops.”* (context: expectations around worktrees and git ownership)
- Staff (`deanrie`, separate thread excerpt from search): *“The status bar in Glass UI or SCM sometimes shows a stale branch, often main, while the terminal and git status are correct.”*

**Sentiment**

- **Confusion** and loss of trust in UI as source of truth; **relief** when staff ties symptoms to a single root cause across threads.

**Actionable insights**

1. **Unify branch truth** across status bar, SCM, and Agents chrome for remote hosts; add tests for WSL/SSH extension host.
2. **Worktrees:** First-run or in-UI explanation of how Glass manages git vs classic, plus obvious entry to create/open worktrees.

---

## Theme 3: Cloud agents, SDK, model selection, automations

| Metric | Value |
|--------|--------|
| **Topics in sample** | 10 |

**Pain points**

- **Self-hosted cloud agent** created from **Cursor 3 desktop (Glass) UI** not respecting **selected model** (staff: known bug, fix merged, pending release train).
- **SDK** behavior (e.g. local agents not retaining conversation context between calls—per topic titles/excerpts in sample).
- **Automations** creating **draft PRs by default** on a path separate from normal Glass / cloud agent flow; prompt overrides unreliable.

**Representative quotes**

- Topic excerpt (*Self hosted cloud agents don't respect model selection*): model chosen in dropdown not honored when creating agent from desktop UI.
- Staff (`mohitjain`): *“This is a known bug with cloud agents launched from the Cursor desktop (Glass) UI. A fix has been merged to our main branch, but hasn't landed in the 3.2.x release you're on.”*
- Staff (`kevinn`): *“The automation Open PR action uses a separate PR creation path from the normal Glass / Cloud Agent flow, and that automation path currently creates PRs as drafts by default.”*

**Sentiment**

- **Positive** on self-hosted workers / remote use cases when things work (“loving self-hosted workers” in sample).
- **Negative** when desktop Glass path diverges from expectations for model or PR state.

**Actionable insights**

1. Land **model selection fix** in stable and call it out in **release notes**.
2. **Document** automation PR draft behavior; consider a **setting** for ready-for-review PRs if the separate code path is long-lived.

---

## Theme 4: Extensions, MCP, marketplace, plugins

| Metric | Value |
|--------|--------|
| **Topics in sample** | 8 |

**Pain points**

- MCP / plugin **auth** failures (e.g. Linear redirect URI), Supabase MCP, Atlassian tool descriptors disappearing after upgrade.
- **Marketplace** unusable in some cases (“too many projects” — button not clickable per topic excerpt).

**Actionable insights**

- Treat MCP OAuth and tool discovery as **SLO-critical**; ship **status posts** when regressions hit Glass-heavy releases.

---

## Theme 5: Stability, performance, reconnects, chat/history

| Metric | Value |
|--------|--------|
| **Topics in sample (tagged in slice)** | 6 explicit crash/timeout/slow threads |
| **Additional related unmatched topics** | Chat loss, frozen window, “loading Glass destroyed by workspace” (see forum search beyond strict keyword match) |

**Pain points**

- **Agent execution timeout**, extension host not responding, **“Reconnecting…”** chat failures, **Composer slowdowns**, **lost agent chat history**, frozen Cursor window.

**Representative quotes**

- Excerpt (*App continuously crashes: Agent Execution Timed Out*): agent execution did not respond in time; possible extension host issues.
- User (`Laurence_Laforest`, excerpt in search blurb): *“Does this stop you from using Cursor — Yes - Cursor is unusable”* (context: composer/Glass local agent project state).

**Sentiment**

- **High anxiety** when history or workspace state is lost; strongest negative language clusters here.

**Actionable insights**

1. **Recovery UX** for corrupted or stale `selectedComposerId` / workspace deletion cases.
2. Clear **differentiation** of extension host failures between Glass vs classic for diagnostics (copy Request ID—staff already ask for this in threads).

---

## Theme 6: LSP, IntelliSense, keybindings (Agents Window)

| Metric | Value |
|--------|--------|
| **Topics in sample** | 5 |

**Pain points**

- **Ctrl+Space** / completions differ between Editor and Agent Window (Python called out).
- **Add to Chat** broken on Windows (staff: recent builds had changes; request IDs solicited).
- **Ubuntu Wayland** Ctrl+C/Ctrl+V oddities in Glass.
- **Cmd+Enter** submit not honored vs Enter.

**Representative quote**

- Staff (`deanrie`): *“The same pattern shows up with TypeScript, C/C++, and other languages… tracking… along with other Glass and LSP issues like Go to Definition and keybindings.”*

**Actionable insights**

- Publish a **parity matrix** (Editor vs Agents Window) for LSP and keybindings until feature-complete.

---

## Theme 7: Design mode and in-app browser

| Metric | Value |
|--------|--------|
| **Topics in sample** | 4 |

**Pain points**

- **Design mode persists** across chats/directories; iframe/storybook **can’t drill inside** iframe; image format errors.

**Representative quote**

- User (`Greg_Christian`): *“In cursor glass, Design mode lingers across chats/directories.”*

**Actionable insights**

- Scope design mode **per chat/session**; document iframe limitations; broaden supported image formats where feasible.

---

## Theme 8: Markdown / Files view rendering in Glass

| Metric | Value |
|--------|--------|
| **Topics in sample** | 3 |

**Pain points**

- Markdown renders in IDE but **shows as raw markdown in Glass** Files view (tables/mermaid unreadable per topic framing).

**Actionable insight**

- **Rendering parity** with classic editor for `.md` in Glass file surfaces.

---

## Theme 9: Usage limits and billing-adjacent UX

| Metric | Value |
|--------|--------|
| **Topics in sample** | 3 |

**Pain points**

- **“Usage limit reached”** overlay can sit **above** agent **AskQuestion** multiple-choice UI, blocking interaction.

**Actionable insight**

- Never let billing/limit overlays **obscure** in-flight structured agent prompts—defer, stack, or allow dismiss without losing prompt state.

---

## Cross-cutting sentiment

| Aspect | Observation |
|--------|-------------|
| **Positive** | Self-hosted workers / remote agent workflows praised when stable. |
| **Negative** | “Unusable”, “hard blocker”, “stuck on old UI” tied to remotes, git truthiness, and data loss. |
| **Trust** | Staff explanations and merged-fix acknowledgements help; users still want **ETA**, **changelog visibility**, and **no false fixes**. |

---

## Recommended actions (prioritized)

1. **Dev Containers / remotes:** Stop dead-end install loops; primary CTA to classic/editor path until supported.
2. **Git / branches / remotes:** Fix Glass branch switcher on WSL/SSH; fix stale branch in status bar/SCM where acknowledged.
3. **Cloud agents from Glass:** Ship model-selection fix; verify in release notes.
4. **Automations:** Document draft PR behavior; evaluate user-facing toggle.
5. **Discoverability:** Glass ↔ classic layout toggle (`Ctrl+Shift+N` per staff) should be **discoverable** in-product, not forum-only lore.
6. **MCP/OAuth:** Fast path for redirect/discovery regressions with public incident or status.
7. **Stability:** Composer/agent history corruption paths—telemetry + recovery + fewer “unusable” dead ends.

---

*End of report.*
