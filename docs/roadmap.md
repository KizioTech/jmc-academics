# Roadmap

**Status: DRAFT v0.1 (18 December 2026).** This turns the blueprint's phases (section 17) and the 12 steps in `START-HERE.md` into milestones with gates. It does not replace either. If they disagree, the blueprint's decisions win, and this file gets corrected.

There are no calendar dates on purpose. This is a one-person project and the real constraint is how many working sessions you have. Sizes (**S** / **M** / **L**) are the ones used in `START-HERE.md`.

## 1. How to use this roadmap

- Work on **one milestone at a time**. A milestone ends at its **gate**: a short list of things that must be true before the next one starts.
- If a gate fails, fix it before moving on. Do not carry a failing gate forward.
- Anything that is not in the current milestone goes into `docs/ideas.md`, not into the code.
- At the end of each milestone, write three lines in `docs/decisions.md`: what was decided, what surprised you, what changed in the plan.

## 2. Overview

| Milestone | Name | START-HERE steps | Blueprint phase | Size | Outcome |
| :-- | :-- | :-- | :-- | :-- | :-- |
| M0 | Protected and prepared | 0 to 2 | before Phase 0 | S | Backup taken, repos exist, docs read |
| M1 | Contract settled | 3 to 4 | Phase 0 | M | Syntax v0.2 agreed, math engine chosen with evidence |
| M2 | Validator works | 5 to 6 | Phase 0 | L | `jmc validate` passes and fails the right samples |
| M3 | One shared renderer | 7 | Phase 0 | L | MdLab uses `jmc-render`; previews unchanged |
| M4 | Build and first pages | 8 to 9 | Phase 1 | L + L | Sample notes become real pages with correct maths |
| M5 | Live on a test URL | 10 | Phase 1 | M | Push to content repo validates and publishes automatically |
| M6 | Library migrated | 11 | Phase 1 | L | Every old note migrated, merged, or consciously dropped |
| M7 | Cutover | 12 | Phase 1 | M | Old site and Supabase retired |
| M8 | Quizzes and progress | after 12 | Phase 2 | L | Students can practise and keep local progress |
| M9 | Offline | after M8 | Phase 3 | L | A downloaded subject works with the network off |
| M10+ | Later | | Phases 4 to 6 | | Only if needed (section 5) |

**Phase 1 is the real finish line for the first release.** M0 to M7 together retire Supabase, which was the original problem.

## 3. Milestones in detail

### M0: Protected and prepared (S)

- Supabase restored, full backup taken, Storage downloaded, original Markdown gathered, count written down.
- Git, Rust, Node installed (done). Both repositories created and cloned next to `MdLab`.
- Planning pack committed in `jmc-academics/`.
- `START-HERE.md` Step 2 reading done.

**Gate**

- [ ] Backup exists in two places (computer plus an external drive or cloud folder).
- [ ] Count of old notes and tutorials is written down in `docs/migration-inventory-notes.txt` or similar.
- [ ] You can explain in two sentences what `jmc validate` and `jmc build` do.

### M1: Contract settled (M)

- Resolve the open rows of `docs/markdown-syntax.md` section 8 and move it to v0.2.
- Run 5 to 8 of your hardest real notes through KaTeX. Record failures in a table in `decisions.md`.
- Decide **open item 6** (full pre-rendered pages vs a single-page app). This roadmap and `docs/web-design.md` assume **full pre-rendered pages**.
- Decide the page-weight starting budget in `docs/web-design.md` section 9 (provisional until M4).

**Gate**

- [ ] The Open table in `markdown-syntax.md` is empty.
- [ ] `decisions.md` says "math engine: KaTeX" or "MathJax", with your evidence.
- [ ] `decisions.md` records the answer to open item 6.

**Risk:** the KaTeX test shows many failures. Response: switch to MathJax with build-time rendering, or define macros for the repeated failures. Either way, decide now, not at M4.

### M2: Validator works (L)

- Rust workspace with four crates (`jmc-models`, `jmc-render`, `jmc-validate`, `jmc-cli`).
- Front matter and quiz types mirror the JSON Schemas. Unknown fields rejected.
- `jmc validate <folder>` implements every check in `samples/check_samples.py`.
- Rust tests for all 2 valid and 8 invalid samples (7 must fail).

**Gate**

- [ ] `cargo test --workspace` passes.
- [ ] `jmc validate samples/content` exits 0.
- [ ] `jmc validate samples/invalid` exits non-zero and reports 7 failing files, with the duplicate reported on `duplicate-id-b.md`.
- [x] CI (`.github/workflows/validate.yml`) is green on GitHub. *(Run `50642471441`, 20 December 2026.)*

**Risk:** YAML crate choice (the original `serde_yaml` is archived). Response: pick a maintained crate at the start and note it in `decisions.md`.

### M3: One shared renderer (L)

Follow `docs/mdlab-extraction-plan.md` in its exact order: **freeze golden outputs, move code, change behaviour last.**

**Gate**

- [ ] MdLab builds and runs using `jmc-render` from your workspace.
- [ ] Golden outputs for 3 to 5 real notes are byte-identical before and after the move.
- [ ] `jmc-render` has tests for front matter, callouts, and math extraction.

**Risk:** callouts rewrite HTML text and may break on nested content. Response: move that transform to the Markdown tree stage, inside `jmc-render` only.

### M4: Build and first pages (L + L)

Two parts, done in this order.

**Part 1: `jmc build` (Step 8).** Output is specified in `docs/build-output.md`. It validates, renders, pre-renders maths, writes fragments, full pages, manifest, search index, sitemap, robots, redirects.

**Part 2: web templates (Step 9).** Layout and behaviour are specified in `docs/web-design.md`. Plain templates, one CSS file, one small JS file.

**Gate**

- [ ] `jmc build samples/content --out dist` succeeds; drafts are absent from `dist/`.
- [ ] You can open the library, search for a sample note, read it with correct maths, and save it as a PDF.
- [ ] All checks in `docs/acceptance-checks.md` section 3 (web) pass for the sample pages.
- [ ] MdLab's preview and the built page render the same note identically (parity check).

**Risk:** running KaTeX at build time from Rust. Response: use a Node step in CI first. Revisit later. Do not let this block M4.

### M5: Live on a test URL (M)

- Workflow in `jmc-academics` (`.github/workflows/validate.yml`) and a workflow in `jmc-academic-content` that validates, builds, and renders drafts (added 20 December 2026).
- Static host project created, publishing `dist/` on a temporary test URL.
- Hosting provider decided and recorded.

**Gate**

- [ ] A change pushed to the content repo is validated automatically.
- [ ] A valid change appears on the test URL; an invalid one is blocked and shows a clear error.
- [ ] You tested rolling back to the previous deployment once.

### M6: Library migrated (L)

Follow `docs/old-site-migration.md`. Batches of about 10, commit per batch.

**Gate**

- [ ] `migration-inventory.csv` has no blank status. Every row is migrated, merged, or dropped.
- [ ] Every migrated note was compared with the old page (headings, maths, callouts, images).
- [ ] Every PDF has one of the four outcomes (own, openly licensed, recommended reading, needs permission).
- [ ] `grep` checks in the migration doc return nothing unexpected (no `supabase.co`, no raw HTML, no body H1).
- [ ] Open items 7 (Courses/JMC+) and 9 (PDF rights) are decided.

### M7: Cutover (M)

**Gate (this is the end of Phase 1)**

- [ ] Old and new sites ran in parallel and were spot-checked on a phone.
- [ ] `_redirects` tested for every old route class.
- [ ] Real domain points at the new site with HTTPS.
- [ ] Broken links watched for a while, then one final Supabase backup stored, then the project shut down.
- [ ] Lessons learned written into `decisions.md`.

## 4. After Phase 1 (outline only)

Detailed plans for these are deliberately not written yet. Plan each one when the one before it passes its gate.

| Milestone | Entry condition | Main work | Exit condition |
| :-- | :-- | :-- | :-- |
| M8 Quizzes and progress (Phase 2) | M7 done | Finalise quiz schema and block syntax; marking in TypeScript; local attempts, bookmarks, progress; quiz preview in MdLab; shared test vectors for Rust and TypeScript. A small interactive layer is added to the static pages (this is when a framework may return) | A student can practise and keep local progress |
| M9 Offline (Phase 3) | M8 done | Service worker, IndexedDB, subject packages with manifests and hashes, safe interrupted-update recovery, local math assets, build-generated PDFs | Full offline acceptance test (blueprint 15.4) passes |
| M10 Native apps (Phase 4) | M9 done **and** the installable web app is shown not to be enough | Tauri wrapper; verify storage, files, printing, background downloads on real devices | Downloaded content works in the native app |
| M11 Community (Phase 5) | M7 done and licence and editorial policy decided | Contribution guidelines, PR validation, protected submission integration, review states | Material can be submitted, reviewed, approved, published safely |
| M12 Accounts (Phase 6) | A real need exists | Optional accounts and sync | Accounts add value without gating the library |

M11 can run before M8 if community content matters more to you than quizzes. Only the order of M8 and M9 is fixed (offline needs the quiz data model).

## 5. Decision deadlines

These come from `docs/decisions.md`. Each must be decided **by** the milestone shown.

| # | Decision | By |
| :-- | :-- | :-- |
| 1 | Math engine | M1 |
| 3, 4 | Course block names, allowed values | M1 |
| 6 | Pre-rendered pages vs single-page app | M1 |
| 5 | Where `jmc-render` lives | M3 |
| 8 | Raw HTML policy details | M3 |
| 2 | How KaTeX runs at build time | M4 |
| 10 | Numeric page-weight budget | end of M4 |
| 11 | Hosting provider | M5 |
| 7, 9 | Courses/JMC+, PDF rights | M6 |
| 12, 13 | Licence, editorial roles | before M11 |

## 6. Scope guardrails

These stay **out** of Phase 1. If you feel the pull, write it in `docs/ideas.md`.

- Quizzes in the app, local progress, bookmarks
- Offline mode, service worker, packages
- Tauri, Android app
- Accounts, dashboards, analytics
- Contribution forms and review tooling
- Interactive science tools (Desmos, GeoGebra, notebooks)
- A CMS or admin area
- Any feature that is only half working (rule 19.11 of the blueprint)

## 7. Weekly rhythm (suggested)

1. Start a session by reading the current milestone's gate.
2. Pick the smallest unfinished item that moves a gate.
3. End by committing, and by writing what you will do next in one line at the top of `docs/ideas.md` under **Next session**.

## 8. Signals that the plan needs changing

- A gate has failed twice. Stop and ask whether the design, not the code, is wrong.
- A step is taking more than about three times its size estimate.
- A new tool or dependency is being added "just in case".
- The old site still has users and something breaks. Fix the old site first; it stays live until M7.
