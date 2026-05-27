# Cursor Glass — Community forum feedback report

**Source:** [forum.cursor.com search: `glass`](https://forum.cursor.com/search?q=glass)  
**Collected:** 2026-05-27 (UTC)  
**Method:** Discourse `search.json?q=glass` first page (50 posts / 50 distinct topics). The forum UI states **“50+ results”** with additional pages available; counts below refer to this **sample of 50 topics** unless noted.

**Note:** In diagnostics threads, *Glass* corresponds to the **Agents Window** layout (`Layout: glass` in version blocks).

---

## Executive summary

Feedback clusters around **reliability** (git integration, file tree on SSH, agent execution timeouts), **Glass vs. editor boundaries** (missing IDE affordances, wrong workspace when opening editor, crashes), **multitask/subagent UX** (approval UI layout, stuck agents when prompts disappear), and **requests for parity** with classic VS Code workflows (dev containers, direct git/SCM, disabling Agents Window). Staff frequently acknowledge *known issues*, which suggests active tracking but also recurring user impact.

---

## Theme breakdown

For each theme: **topic count** = number of distinct forum threads in the 50-topic sample whose title or excerpt maps primarily to that theme. Some threads touch multiple themes; primary bucket used. **User engagement** is approximated by `posts_count` in the API where helpful (high-volume threads called out).

### 1. Git / source control in Glass

**Topics in sample:** 4  
**Examples:** *Cursor 3.6.6 on Windows does not detect newly initialized Git repositories…*; *Broken git changes in 3.4.x*; *Branch Swapping in Glass View*; *Git actions - Agents window* (slow vs. Codex-style direct flow).

**Pain points:** Changes panel / `getGitRoot` issues on Windows; org-repo-specific breakage; friction using agent-mediated git instead of normal SCM.

**Quote (staff):** “This is a known bug in the Glass layout's git integration. Your console warnings (`getGitRoot returned empty for known cwd`) confirm the exact issue — the Changes panel loses track…” — Mohit, on Windows new-repo detection thread.

**Quote (user):** “Am I the only one that cannot stand the git actions inside the Agents window? … Compare that to Codex that [expects direct flow]…” — *Git actions - Agents window* excerpt.

---

### 2. File tree refresh & SSH / remote sync

**Topics in sample:** 3  
**Examples:** *File tree in Agent Window does not refresh*; *Agents window ssh remote project files not sync* (overlaps with file tree root cause per staff).

**Pain points:** Tree stale after agent creates/modifies files; worse over SSH remote.

**Quote (staff):** “This is a known bug with the file tree in the Agent Window (Glass layout). When files are created or modified (especially over SSH remote connections), the file tree doesn't always refresh…”

---

### 3. Agent execution, timeouts, and workspace trust

**Topics in sample:** 4+ (includes high-reply threads)  
**Examples:** *Getting repeated "Agent Execution Timed Out" error*; *The agent execution provider did not respond in time…*; related staff notes on Glass + workspace trust.

**Pain points:** Repeated timeouts despite reinstall; `ERROR_EXTENSION_HOST_TIMEOUT`; agents apparently blocked with little visibility.

**Quote (staff):** “There's a specific variant of this issue where Glass silently blocks the agent from activating when a workspace isn't trusted, and the setting can reset between sessions.”

---

### 4. Multitask, subagents, approvals, Design Mode

**Topics in sample:** 4  
**Examples:** *Subagent Allow/Stop button layout shift causes accidental agent termination*; *Background subagent can get stuck when permission prompt disappears…*; *Design Mode + Multitask borked*.

**Pain points:** UI layout shift leading to accidental stop; lost permission UI strands background work; Design Mode focus/text reset when parallel agents stream.

**Quote (staff):** “This is a known issue with Design Mode in Glass when multitasking. Focus on the selected element gets lost and any partially typed text resets when a parallel agent is streaming. We're tracking it…”

---

### 5. Chat input, Review UI, starting new chats

**Topics in sample:** 4  
**Examples:** *Laggy typing in agents window*; *Lost button review in agent window*; *Can't start new agent chats*.

**Pain points:** Input lag vs. editor; Review badge missing; first message submit fails and bounces text back without clear error.

**Quote (staff):** “Yes, Agents window = Glass layout. Good to know the lag reproduces from a fresh start — useful data point.”

**Quote (staff):** “This is a known issue on the Glass layout side. If the first submit errors, the agent gets archived and the text goes back into the input box with no visible error banner.”

---

### 6. Glass vs. full editor (navigation, crashes, capability gaps)

**Topics in sample:** 5  
**Examples:** *View code in Agents Window*; *"Open Editor Window" on an agent focuses an unrelated workspace…*; *Open Editor Window Crash*.

**Pain points:** No full IDE inside Glass; constant context-switch; wrong workspace focus erodes trust; renderer/editor crashes.

**Quote (staff):** “What's not supported yet is a full IDE experience inside Glass, like symbol navigation, code search, or inline editing. For that, you need to switch to the Editor Window with Cmd+E or open a separate window…”

---

### 7. Dev Containers, SSH ports, cloud agents from Glass

**Topics in sample:** 5 (containers + SSH + cloud start + GitLab + demo share)  
**Examples:** *Dev container remotes don't work with Glass*; *Unable to connect when ssh is running on other ports than 22*; *Unable to start a cloud agent from the 'Agents Window' (but does work from cursor.com/agents)*; *Error when setting up GitLab cloud agent*; *No option to share demo in cursor agents window on desktop (only web)*.

**Pain points:** Extension gate for Dev Containers in Glass; nonstandard SSH ports; cloud agent entry inconsistent between desktop Glass and web.

**Quote (user):** “This is very annoying for us, as local dev in a container is super useful to keep everyone on the same toolset and not let the agents leak into the system!” — *Dev container remotes don't work with Glass*.

---

### 8. Composer / Explore / model selection

**Topics in sample:** 5  
**Examples:** *Explore Defaults to FAST*; *Explore agents ignoring model variant*; *Composer 2.5 Fast - Not working*; *Composer 2.5 Fast… intermittently can't use it [Enterprise]*; *GPT-5.5 BYOK not working* (appears in glass search due to layout metadata; primarily BYOK).

**Pain points:** Explore ignores non-fast preference; enterprise admin toggles vs. actual availability.

---

### 9. Onboarding, layout control, intentional product changes

**Topics in sample:** 4  
**Examples:** *How can I turn off agents window*; *Update Mode Forced to Change*; *Cursor Agent Delete Feature Missing in Latest Update* (Delete → Archive); *Just starting with Cursor and missing so many options*.

**Pain points:** Agents Window always opening; theme lost after update; discoverability of classic VS Code features from Glass.

**Quote (support excerpt):** “Your version info shows `Layout: glass`, which means you're currently in the Agents Window, Cursor 3's new agent-focused interface. This is intentionally simplified and doesn't support VS [Code parity features]…”

**Quote (staff):** “This isn't a bug, it's a change in the Glass layout. In the context menu, Delete is now Archive. This was done on purpose so you don't accidentally lose chat history.”

---

### 10. Transcript integrity & spurious agent behavior

**Topics in sample:** 3  
**Examples:** *Agent appears to inject fake user_query / Human transcript…*; *Cursor Agent automatically injects false "previous response was interrupted" continuation…*; *Cursor Agent reopening old chats automatically rewrites source files*.

**Pain points:** Trust in chat boundary; unexpected continuations; dangerous auto-write on reopen.

---

### 11. Installation, updates, platform stability (partially Glass-tagged)

**Topics in sample:** 4  
**Examples:** *Automatic update corrupts the installation*; *Network issues… after forced update*; *Cursor 3.0.16 crashes immediately on startup on Intel Mac*; *Failed to load Java Extensions Pack*.

**Pain points:** Update corruption on Windows; post-update networking; startup crashes; extension activation in Glass context.

---

### 12. Keyboard & shell approval

**Topics in sample:** 2  
**Examples:** *Enter key does not approve shell commands in Agents Window (Glass UI); mouse click works*; *ESC key (exit vim insert mode) doesn't work in Glass*.

**Quote (staff):** “We are already tracking this bug, and I've added your report.” — Enter key approval thread.

---

### 13. Miscellaneous / low-signal in Glass product sense

**Topics in sample:** 1 showcase thread (*ContextMesh* mentions “glassmorphic” UI — not Cursor Glass product). Excluded from Glass product counts above.

---

## User sentiment (qualitative)

| Signal | Observation |
|--------|-------------|
| **Negative** | Strong on regressions (git, remotes, timeouts), silent errors, forced layout/update. |
| **Neutral / informational** | Many threads include detailed `Layout: glass` diagnostics — users are learning to report correctly. |
| **Positive** | Limited in this slice; occasional appreciation for fast support replies in onboarding threads. |
| **Staff presence** | Frequent acknowledgments and workarounds (reload window, use editor SCM, Cmd+E) — reduces anxiety but also confirms known gaps. |

---

## Actionable insights

1. **Error visibility in Glass** — First-submit failures and workspace-trust blocks should surface explicit in-UI errors (not only archived agent + returned text), to cut duplicate reports and support load.
2. **Git + file tree on remotes** — Concentrated Windows/git-root and SSH tree staleness signatures; treat as one reliability epic where possible.
3. **Multitask safety** — Pin approval controls during layout transitions; ensure permission-dismissal never leaves subagents without a recoverable “needs attention” state.
4. **Editor handoff contract** — “Open editor for this agent” must open/bind the correct workspace; wrong focus is a high-severity trust bug.
5. **Parity and expectations** — In-product explanation of Glass simplification vs. editor, plus continued delivery on themes/fonts (staff noted Agents Window themes in internal beta).
6. **Cloud agent entry points** — Align desktop Agents Window with web (`cursor.com/agents`) behavior where users report divergence.

---

## Data limitations

- Counts are **per first search page** (50 topics). Additional results exist (`more_full_page_results: true` in API).
- Search matches **posts containing “glass”** (including layout strings), so a few threads are only weakly about Glass UX (e.g. BYOK) but appear in the corpus.
- **User counts** are proxied by **topic counts** in this digest, not unique human headcount (Discourse does not expose per-thread voter tallies in this export).

---

## Slack delivery

Automated Slack post was **not delivered**: `ListSlackChannels` returned `account_inactive`; `SendSlackMessage` to `general` failed (channel not found / bot access). Re-run posting after restoring the Slack integration or grant the bot access to the target channel.
