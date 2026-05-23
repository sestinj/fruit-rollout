# Cursor Glass (Agents Window) — Forum feedback synthesis

**Source:** [Cursor Community Forum search: `glass`](https://forum.cursor.com/search?q=glass)  
**Snapshot:** 2026-05-23 (results sorted by “Latest Post”; forum indicates **50+** matching topics)  
**Note:** Many hits include `Layout: glass` in diagnostics for bugs that may affect both layouts; below emphasizes themes clearly tied to the Glass / Agents Window experience.

---

## Executive summary

Users are actively adopting the Glass (Agents Window) layout while reporting **concentrated pain in four areas**: (1) **keyboard and terminal ergonomics** (approve commands, Vim ESC), (2) **Git/SCM behavior** in Glass (wrong CWD, empty SCM, Windows-specific regressions), (3) **reliability** (renderer crashes, dropped UI messages, agent/execution timeouts, cloud terminal transport), and (4) **discoverability** (Glass vs Editor settings, default layout on launch, missing VS Code–style options). Official replies often acknowledge **known bugs** and point to **workarounds** (open Editor window for settings, use classic SCM). Sentiment is **mixed**: frustration with regressions and opacity is common; some threads note **responsive support** and **upcoming features** (e.g. Agents Window themes in beta).

---

## Method: “user counts”

Per theme, **thread count** = number of **distinct forum topics** in this search sample that substantively match the theme (not reply counts or unique posters; the public search page does not expose those aggregates).

---

## 1. Bugs reported (Glass-specific or strongly implicated)

| Theme | Threads (sample) | Representative quotes |
|--------|------------------|------------------------|
| **Shell approval / keyboard** | **1** | *“Enter key does not approve shell commands in Agents Window (Glass UI); mouse click works”* — staff: *“We are already tracking this bug, and I've added your report.”* |
| **Vim ESC in Glass** | **1** | *“ESC key (exit vim insert mode) doesn’t work in Glass”* — follow-up: *“Tried 3.3, still doesn't work”* |
| **Tooltip / renderer crash** | **1** | Staff on *“Glass mode agent window crashes renderer process with Tooltip infinite render loop”*: *“This is a known bug with the Glass mode agent window… Tooltip render cycle leading to renderer OOM, code 5”* |
| **Workspace / chat UI** | **1** | Topic *“Glass 3.4.17 — ‘Workspace folders changed to none’ + agent chat messages dropping mid-session”* — staff: *“These are known bugs… on-disk transcript surviving… confirms the issue is in the UI rendering layer”* |
| **Cloud agent terminal (desktop)** | **1** | *“Terminal for cloud agents not loading in Agents window (but is loading on https://cursor.com/agents/)”* — staff: *“This is a known bug in the desktop client (Glass). The transport for the cloud agent tmux/WebSocket terminal can silently fail in the Electron window”* |
| **Git without CWD / empty SCM** | **2** | *“This is a confirmed bug. The Glass layout's git integration spawns certain commands without properly setting the working directory”* (paraphrased across *GitProvider* and *stopped recognising git* threads) |
| **Windows Glass SCM regression** | **1** | Staff on *“Broken git changes in 3.4.x”*: *“That points to a Windows-specific path in the Glass SCM provider”* |
| **Shell `working_directory` ignored (multi-root)** | **2** | Titles describe *“silently ignored”* / wrong root — high user impact, multi-repo workflows |
| **Agent execution timeout / trust** | **1** | Staff on *“deadline_exceeded”*: *“This looks like a known pattern on the Glass layout. If the workspace isn't trusted, cursor-agent-exec won't activate and you'll only see a timeout with no trust prompt.”* |
| **False “response interrupted” injection** | **1** | Topic *“Cursor Agent automatically injects false ‘previous response was interrupted’ continuation after completed response”* (Glass in diagnostics) |
| **File tree not refreshing** | **1** | *“File tree in Agent Window does not refresh”* |

**Subtotal (non-exhaustive, sample):** ~**14** distinct threads in the fetched page strongly tied to bugs/Glass reliability.

---

## 2. Feature requests

| Theme | Threads (sample) | Representative quotes / signals |
|--------|------------------|----------------------------------|
| **Visible default layout / Editor vs Glass** | **2+** | *“On launch, open the classic editor by default (not Glass / Agents-only UI). Provide visible settings (not only command palette) for: Default interface: Editor vs Agents / Glass”* (*Cursor 3 on Windows often reopens in Glass…*); related *“Set editor as default window”* |
| **Agents Window themes / typography** | **1** | Staff on chat font thread: *“we are working to bring themes to the Agents Window! It's currently in early beta”* |
| **Rename project / sidebar grouping** | **2** | *“I'll pass the request to rename the project name to the Glass team as a separate ticket”*; *“Custom grouping in the Glass sidebar”* merged into workspace rename/grouping topic |
| **Git actions without agent** | **1** | *“We're looking into a direct non-agent commit flow… don't have an exact ETA for when it'll ship in the Glass UI yet”* |
| **Share demo on desktop** | **1** | *“No option to share demo in cursor agents window on desktop (only web)”* |
| **Link PR (parity with unlink)** | **1** | Feature request text: *“there is an unlink PR option… there isn't complementary link PR command”* |
| **Worktree mode shortcut** | **1** | *“Glass: no shortcut to switch to worktree mode”* (topic closed; still a signal) |

---

## 3. User sentiment

| Sentiment | Evidence (quotes) | Threads |
|------------|-------------------|---------|
| **Frustrated / confused by simplification** | Support explaining Glass: *“Agents Window, Cursor 3's new agent-focused interface. This is intentionally simplified and doesn't support VS…”* (*Just starting with Cursor and missing so many options*) | **1+** |
| **Relief / positive on support** | *“OK, Cursor support is quick!”* (same onboarding thread) | **1** |
| **Skeptical / still broken after fix claims** | Vim ESC: *“Tried 3.3, still doesn't work”* | **1** |
| **Trust in staff acknowledgment** | Multiple threads with staff labeling issues *“known bug”* / *“confirmed bug”* — reduces mystery but underscores recurring defects | several |

Overall: **pragmatic engagement** (detailed version blocks with `Layout: glass`) alongside **fatigue** on navigation, Git, and stability.

---

## 4. Common pain points (cross-cutting)

| Pain point | Threads (sample) | Notes |
|------------|------------------|--------|
| **Glass vs Editor: wrong settings surface** | **1** | *“You've opened the wrong Settings window. Those are the glass/Agents window settings, so the option you need won't be there.”* |
| **Parity gaps (web vs desktop, PR link/unlink)** | **2** | Share demo, link PR |
| **Multi-root / multi-clone correctness** | **3** | Shell CWD + Git CWD issues |
| **Performance / UX** | **1** | *“Cursor UI slow when opening an existing chat”* |
| **Enterprise / model access** | **1** | Composer Fast intermittent — explicitly *“Happens across IDE, Glass, and cloud envs”* (not Glass-only but frequent in Glass-tagged reports) |

---

## 5. Actionable insights (for product / support)

1. **Trust + agent exec:** When users see opaque timeouts in Glass, proactively surface **workspace trust** and `cursor-agent-exec` activation state (staff already tied this to *deadline_exceeded*).
2. **Keyboard parity:** Treat **Enter-to-approve** and **ESC-to-Vim** as **P0 ergonomics** for terminal-heavy users; these are highly visible and emotionally charged.
3. **Git/SCM:** Prioritize **correct working directory** for all Glass-spawned git invocations and **Windows Glass SCM** path; empty SCM and “not a git repository” are **trust killers** for the layout.
4. **Discoverability:** Ship **visible** Settings for **default layout (Editor vs Agents/Glass)** and primary chrome; reduce reliance on Command Palette (*File → Open Editor Window* is a recurring rescue hatch).
5. **Cloud agents in desktop:** Keep **terminal transport** fix on the radar; browser works / desktop spinner is a sharp parity gap.
6. **Theming:** Communicate **Agents Window themes** rollout as font/zoom complaints tie directly to Glass readability.

---

## 6. Slack delivery status (automation)

Slack API from this environment returned **`account_inactive`** when listing channels, and a trial post to `general` failed (**channel not found** / access). This markdown file is the durable deliverable for the same content.
