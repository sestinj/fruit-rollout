# Cursor Glass / Agents Window — Forum feedback digest

**Source:** Discourse search API for `https://forum.cursor.com/search?q=glass` (`search.json?q=glass`), first result page (50 posts, 39 threads, ~32 distinct usernames in the sample).  
**Fetched:** 2026-05-20 (posts dated roughly 2026-05-13 through 2026-05-20 in this crawl).  
**Note:** Many posts are bug-report templates that include `Layout: glass` in environment metadata; theme assignment below prioritizes **title, excerpt, and staff/user blurbs**, not metadata alone.

**Slack delivery:** Posting to Slack was attempted but the workspace integration returned `account_inactive` / channel lookup errors. This file is the canonical report for redistribution.

---

## Executive summary

Users are actively discussing **Cursor 3’s Glass / Agents Window** alongside **cloud agents**, **Remote SSH**, and **Git**. Sentiment ranges from **strong frustration with layout defaults and discoverability** to **appreciation when staff confirm known issues** and share workarounds. The highest‑leverage product themes are: **(1)** making classic editor vs Glass predictable and discoverable in settings, **(2)** fixing Git/SCM correctness in Glass (working directory / repo detection), **(3)** closing parity gaps for SSH and cloud terminal transport in Electron vs web, and **(4)** eliminating silent failure modes (trust, agent execution timeouts).

---

## Theme 1 — Default layout, discoverability, and “classic” vs Glass

| | |
|--|--|
| **Sentiment** | Mixed to negative: confusion and friction; some users want VS Code–like clarity. |
| **Type** | Feature requests + product feedback; some confirmed “known issues” from staff. |
| **Volume signal** | High: includes long‑running threads (e.g. “Set editor as default window” shows **20 posts** in forum metadata). At least **3 distinct posters** in this sample on layout‑tagged threads; many more across full threads not fully captured on page 1. |

**Representative quotes**

- *“Confusing experience—especially for users who expect VS Code–style layout controls. Expected behavior: On launch, open the classic editor by default (not Glass / Agents-only UI). Provide visible settings … for: Default interface: Editor vs Agents / Glass…”* — `Sidney_Santos` (topic: Windows reopening in Glass instead of classic editor).

- *“The Open Agents Window on startup toggle doesn't cover every case where Glass forces it to open.”* — `deanrie` (staff), acknowledging startup behavior gaps; suggests workarounds such as `cursor . --classic` on Linux.

**Pain points / requests**

- Reopening in Glass/Agents instead of the familiar three‑column editor layout; recovery paths buried in Command Palette / “Open Editor Window.”
- Desire for **visible** settings for default interface and sidebar placement, not only palette commands.

**Actionable insights**

- Ship or surface **first‑class UI** for “default to editor vs agents” and persist it across all launch paths staff admit are not covered today.
- Reduce support load: **detect** when a user is “stuck” in Glass and offer a one‑click switch to classic editor.

---

## Theme 2 — Git / SCM / commit history in Glass

| | |
|--|--|
| **Sentiment** | Negative when broken; users blocked on day‑to‑day workflows. |
| **Type** | Bugs (several confirmed by staff/engineering). |
| **Volume signal** | Multiple dedicated threads; staff confirm root cause in logs. **≥5 distinct usernames** in this sample discussing Git/SCM/diff/history in Glass contexts. |

**Representative quotes**

- *“This is a confirmed bug. The Glass layout's git integration spawns certain commands without properly setting the working directory, which is why git can't find the repo…”* — `mohitjain` (staff).

- *“[GlassDiffService] getGitRoot returned empty for known cwd (cwd= < empty > ) … I'll pass this to the Glass team.”* — `deanrie`, on org‑vs‑personal repo behavior narrowing the issue.

- *“There isn't a full commit history view in the Agents Window Glass yet. It's a known gap.”* — `deanrie`.

**Pain points**

- SCM panel empty or “initialize repository” for valid repos (including “sister clone” setups).
- Missing commit history / SCM depth vs classic editor.

**Actionable insights**

- Treat **CWD / git-dir propagation** for all Glass‑spawned git processes as a **P0** correctness issue (staff already framed it as confirmed).
- Prioritize **SCM parity** (history, diff context) on the Glass roadmap; until then, improve **in‑UI discovery** of workarounds (“Open in Editor” for git operations).

---

## Theme 3 — Remote SSH, WSL, Dev Containers vs Glass

| | |
|--|--|
| **Sentiment** | Frustrated; partial relief when workarounds exist. |
| **Type** | Bugs + known limitations. |
| **Volume signal** | Several threads in sample; **≥4 distinct posters** mentioning SSH/Glass/terminal/diff together. |

**Representative quotes**

- *“Known limitation. Glass Agent Window doesn't yet have full parity with local usage when connected via Remote SSH. Some tabs in the right panel like Terminal and Diff/Review…”* — `deanrie`.

- *“Try switching to the editor layout… SSH connections should work in the editor layout.”* — `mohitjain`, when workspace load fails in Glass.

- *“Dev container remotes don't work with Glass. Known issue in Glass remote restoration.”* — `deanrie`.

**Pain points**

- Terminal/diff/review unavailable or flaky under SSH in Agents Window vs classic.
- Dev Containers extension required / broken combinations with Glass.

**Actionable insights**

- Message **parity gaps** clearly in‑product when Remote SSH is active (not only in forums).
- Track **Electron vs web** code paths separately for remote restoration (see cloud terminal theme).

---

## Theme 4 — Cloud agents: terminal in desktop, setup hangs, self‑hosted

| | |
|--|--|
| **Sentiment** | Strong negative when desktop diverges from web. |
| **Type** | Bugs (staff acknowledge “known bug in the desktop client (Glass)”). |
| **Volume signal** | **≥4 distinct posters** in sample on cloud terminal / setup / self‑hosted file access. |

**Representative quotes**

- *“Stuck on a spinner… This is a known bug in the desktop client (Glass). The transport for the cloud agent tmux/WebSocket terminal can silently fail in the Electron window, even though it works in the browser.”* — `deanrie`.

- *“Files are not available for self-hosted workers from the web”* — topic title/excerpt (`Yanxi_Chen`).

**Pain points**

- Terminal works on `https://cursor.com/agents` but not in desktop Agents window for the same session.
- Cloud agent environment stuck on “setting up environment.”

**Actionable insights**

- **Unify or harden** the desktop WebSocket/tmux transport with automated regression tests against the web implementation.
- For self‑hosted workers, align **capability messaging** with actual file browser support to avoid dead‑end UX.

---

## Theme 5 — Trust, silent failures, and agent execution timeouts

| | |
|--|--|
| **Sentiment** | Very negative when failures are silent. |
| **Type** | Bugs + support diagnosis. |
| **Volume signal** | Smaller in this page but **high severity**; **≥2 distinct posters** with clear trust/timeout narratives. |

**Representative quotes**

- *“If the workspace isn't trusted, cursor-agent-exec won't activate and you'll only see a timeout with no trust prompt.”* — `deanrie`.

- *“When you open a folder that hasn't been previously ‘trusted,’ Glass silently blocks the agent from starting (unlike the clas…”* — `mohitjain` (blurb truncated in search).

**Pain points**

- `deadline_exceeded` / “agent execution provider did not respond in time” with unclear cause.
- No trust prompt in Glass for some paths.

**Actionable insights**

- **Never silent‑fail** trust: always surface the same trust UX as classic layout.
- Tie timeout telemetry to **trust state** and **MCP/extension host** health for faster triage.

---

## Theme 6 — Keybindings, slash menu, skills/commands

| | |
|--|--|
| **Sentiment** | Annoyance; power users hit edge cases. |
| **Type** | Bugs + documentation gaps. |
| **Volume signal** | **≥5 distinct posters** across slash/skills/keybinding threads in sample. |

**Representative quotes**

- *“Known bug with the slash menu in Glass. Custom skills and commands can intermittently drop out of the / menu and stay missing until you restart.”* — `mohitjain`.

- *“Add a second entry targeting the Glass command: … `"command": "glass.cycleModelParameter"` …”* — `mohitjain` (Glass uses different command IDs than classic).

**Pain points**

- macOS default shortcut conflicts (e.g. Help menu).
- Skills/commands not appearing until restart or new repo.

**Actionable insights**

- Fix slash menu **hydration/caching** so custom skills do not disappear mid‑session.
- Publish a **Glass vs classic command ID map** for keybindings until full parity.

---

## Theme 7 — Feature requests (PR linking, Glass↔IDE, grouping, transcripts, plan build)

| | |
|--|--|
| **Sentiment** | Constructive / wishlist. |
| **Type** | Feature requests. |
| **Volume signal** | **≥6 distinct posters** in sample with explicit requests. |

**Representative quotes**

- *“There is an unlink PR option in the Glass interface… there isn’t complementary link PR command.”* — `Avigad_Shmuel`.

- *“We need a quick and easy way to just swap between Glass and IDE…”* — topic by `Wilson_N`.

- *“We've logged a request to add this option in Glass”* (building selected todos from plan in Agents window) — `deanrie`.

- *“There is no documented or supported way to…”* re‑associate transcripts when paths change — `Adam032` (conversation storage / `glass.localAgentProjects.v1`).

**Actionable insights**

- **Symmetry** for PR link/unlink in Glass.
- **Fast toggle** Glass ↔ full editor, especially with worktrees.
- **Supported migration path** for agent transcripts when project folders move.

---

## Theme 8 — Performance: hangs, duplicates, memory, reload loops

| | |
|--|--|
| **Sentiment** | Negative; productivity loss. |
| **Type** | Bugs. |
| **Volume signal** | **≥8 distinct posters** in sample touching hangs, duplicates, memory, or reload. |

**Representative quotes**

- *“Cursor Agent window sometimes returns duplicated responses”* — topic excerpt (`b1ncer`).

- *“Remote extension host memory grows unboundedly over long agent chats; RPC reply handlers leak”* — topic title (`jmb1884`).

- *“I constantly have to reload the agents window because I get ‘Agent Execution Timed Out’”* — `Nikolay_Miladinov` thread excerpt.

**Actionable insights**

- Investigate **duplicate rendering** and **RPC handler leaks** as separate hotfix tracks.
- When agent execution times out, **preserve terminal/session state** where possible or warn before reload‑wipe.

---

## Theme 9 — Model effort / usage display mismatches

| | |
|--|--|
| **Sentiment** | Distrust (“am I being charged for xhigh?”). |
| **Type** | Bug / billing clarity. |
| **Volume signal** | **≥3 distinct posters** in sample. |

**Representative quote**

- *“Defaults to effort: xhigh… Glass has a hydration gap for the model badge, so it can show the wrong variant…”* — `deanrie` on cloud agent/dashboard mismatch thread.

**Actionable insights**

- Fix **badge hydration** so displayed model/effort always matches the runner and billing views.

---

## Theme 10 — Markdown / file opening / IME

| | |
|--|--|
| **Sentiment** | Frustrated (esp. CJK users). |
| **Type** | Bugs. |
| **Volume signal** | **≥2 distinct posters** with clear file/MD/IME issues in sample. |

**Representative quotes**

- *“When editing Markdown files in the Agent window, Chinese text does not work well.”* — topic excerpt.

- *“When I click code files… it opens the agents window and does not present the file.”* — `SeanCorc` thread excerpt.

**Actionable insights**

- Route **external file open** to editor when appropriate; continue **IME fixes** in Glass markdown surfaces.

---

## Cross‑cutting sentiment

- **Positive:** Staff (`deanrie`, `mohitjain`) frequently acknowledge **known issues**, link workarounds, and route items to internal teams — this reduces anxiety when visible in‑app too.
- **Negative:** Regressions vs Cursor 2 / classic VS Code workflows (“why change what worked”), **silent failures**, and **Electron vs web** discrepancies.
- **Neutral/pragmatic:** Users adopt `cursor . --classic`, editor layout toggles, and duplicate keybinding entries as **temporary** fixes.

---

## Suggested prioritization (product)

1. **Correctness:** Trust prompts + Git CWD + agent execution reliability (no silent failures).  
2. **Parity:** SSH terminal/diff + cloud terminal transport in desktop Glass.  
3. **Discoverability:** Default layout, visible settings, and in‑app “switch to classic editor.”  
4. **Polish:** Slash/skills menu, model badge hydration, duplicate responses, memory leaks.

---

## Appendix: How this digest was produced

- HTML `search?q=glass` returns a crawler block page in this environment; **`Accept: application/json`** to `search.json?q=glass` returns structured posts/topics used here.
- **User counts** are **approximate** for the first search page only; full threads have additional participants.
- To refresh: `curl -sL -H 'Accept: application/json' 'https://forum.cursor.com/search.json?q=glass' | jq .`
