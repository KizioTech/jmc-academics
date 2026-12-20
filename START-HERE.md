# Start here: step-by-step guide

This guide takes you from "documents only" to "the old site is retired and the new one is live". It follows Phases 0 and 1 of the blueprint (`docs/blueprint/`). Nothing else is built yet, on purpose.

**How to use it**

- Do the steps in order. Each has **Do** and **Done when**. Do not start a step until the previous one is done.
- **Steps 0 to 4 need no coding.** The first code is Step 5.
- Size tags: **S** = small, **M** = medium, **L** = large.
- When you get stuck, bring the step number and the exact error output or the note that fails. That is enough to continue.

**Do not build any of this yet:** quizzes in the app, offline mode, the Android/Tauri app, accounts, contribution forms, interactive science tools. They are later phases. If you feel the pull to start one, write it in `docs/ideas.md` instead.

---

## Part A: Prepare (no code)

### Step 0: Protect what you have (S)

**Do**

1. Open the Supabase dashboard. If the project is paused, click **Restore**.
2. Take a full database backup from the dashboard, and download anything in Supabase Storage.
3. Gather the original Markdown files into one folder on your computer, `old-content/`. Count them. Write the number down.
4. Leave the old site running. It stays live until Step 12.

**Done when:** you have a backup, a folder of original Markdown files, and a count of how many notes and tutorials exist.

### Step 1: Install the tools and create two repositories (S)

**Do**

1. Install: Git, Rust (stable, via `rustup`), and Node.js (current LTS). Check:
   ```
   git --version
   rustc --version
   cargo --version
   node --version
   ```
2. On GitHub create two empty repositories:
   - `jmc-academics`: the software (Rust tools and the web app).
   - `jmc-academic-content`: the Markdown library, and nothing else.
3. Clone both next to your existing `MdLab` folder:
   ```
   projects/
   ├── MdLab/
   ├── jmc-academics/
   └── jmc-academic-content/
   ```
4. Unzip this documentation into `jmc-academics/` so that you have `jmc-academics/docs`, `jmc-academics/schemas`, `jmc-academics/samples`, and `jmc-academics/ci`. Commit it: `git add . && git commit -m "Add planning documents"`.

**Done when:** both repos exist on GitHub, the docs are committed in `jmc-academics`, and the three tool versions print.

### Step 2: Read, in this order (M)

1. `docs/blueprint/` sections 1, 4, 5, 17, 18. (Section 17 is the roadmap; ignore the optional interactive-tools material for now.)
2. `docs/decisions.md`: what is settled and what is open.
3. `docs/markdown-syntax.md`: the draft contract between MdLab, the build tool, and the website.

**Done when:** you can explain, in two sentences, what `jmc validate` and `jmc build` do.

### Step 3: Settle the syntax (M)

The syntax file is the contract. Everything else is built against it, so change it now, while it is cheap.

**Do:** open `docs/markdown-syntax.md` and go through its **Open syntax decisions** table at the bottom. Decide each one and edit the file. When finished, change its status line from `DRAFT v0.1` to `v0.2` and commit.

**Done when:** the Open table is empty or every remaining row says "decide in Step N".

### Step 4: Test your real maths in KaTeX (M)

This decides whether the site can pre-render maths at build time with KaTeX (fast) or needs MathJax (wider coverage).

**Do**

1. Pick the **5 to 8 hardest notes** you have: long aligned equations, matrices, cases, chemistry or unusual packages, anything exotic.
2. Open each in MdLab with the KaTeX setting. Look for equations that show as errors or plain text.
3. Record each failure in a table: note, expression, what went wrong, a possible workaround (a KaTeX-supported rewrite, or a macro).

**Decision rule:** a few failures with easy workarounds mean use KaTeX. Many failures, or ones that cannot be rewritten, mean use MathJax. Write the result and the table into `docs/decisions.md`.

**Done when:** `docs/decisions.md` records "math engine: KaTeX" or "math engine: MathJax" with your evidence.

---

## Part B: Build the pipeline (first code)

### Step 5: Create the Rust workspace (S)

**Do**, inside `jmc-academics/`:

1. Create the workspace file `Cargo.toml` first:
   ```toml
   [workspace]
   resolver = "2"
   members = ["crates/*", "tools/jmc-cli"]
   ```
2. Then create the crates:
   ```
   cargo new --lib crates/jmc-models
   cargo new --lib crates/jmc-render
   cargo new --lib crates/jmc-validate
   cargo new --bin tools/jmc-cli
   ```
3. Run `cargo build`. Add a `.gitignore` containing `/target` and `node_modules`. Commit.

**Done when:** `cargo build` succeeds with the four empty crates.

### Step 6: `jmc validate`, the first real feature (L)

Build this **test-first**, using the files in `samples/`. They are your acceptance tests, and `samples/check_samples.py` shows the exact expected behaviour.

**Do**

1. In `jmc-models`, define the front matter type to mirror `schemas/frontmatter.schema.json`, and the quiz question type to mirror `schemas/quiz.schema.json`. Use `serde`. For YAML, use a maintained crate: the original `serde_yaml` is archived, so check crates.io for the current maintained fork before choosing. Reject unknown fields.
2. In `jmc-validate`, implement these checks (same as the Python reference):
   - front matter exists and is valid YAML
   - required fields present, values in the allowed lists, no unknown fields
   - `id` has three parts, and the first two equal `subject` and `topic`
   - `id` is unique across all files
   - each `quiz` block is valid YAML and matches the quiz rules; single-choice and multiple-select answers must be inside the option range
   - every ID in `related` exists in the library and is not the file's own ID
3. In `jmc-cli`, add `jmc validate <folder>`. It prints one `OK` or `ERROR` line per file with reasons, and exits non-zero if anything fails.
4. Write Rust tests: every file in `samples/content` passes; every file in `samples/invalid` fails with the expected message (`duplicate-id-b.md` must be the one reported for the duplicate).

**Done when:** `cargo run -p jmc-cli -- validate samples/content` passes and the same command on `samples/invalid` reports all seven failing files and exits non-zero.

### Step 7: Extract MdLab's renderer into `jmc-render` (L)

Follow `docs/mdlab-extraction-plan.md` exactly. The order matters: **freeze golden outputs first, move code second, change behaviour last**, so MdLab never breaks.

**Done when:** MdLab runs using `jmc-render` from your workspace, its preview looks the same as before for your test notes, and `jmc-render` has tests for front matter, callouts, and math extraction.

### Step 8: `jmc build` (L)

**Do:** add `jmc build <content-folder> --out dist/` that, for every published file:

1. validates it (build fails if anything is invalid);
2. renders the Markdown to a sanitised HTML fragment with maths (pre-rendered if Step 4 allowed it);
3. writes `dist/content/<id>.html` and `dist/content/<id>.toc.json`;
4. writes `dist/manifest.json` (every resource: id, title, subject, topic, type, description, tags, order, content hash);
5. writes `dist/search-index.json` (title, description, tags, headings);
6. copies and, later, optimises images.

Only `status: published` files are built. Drafts never reach `dist/`.

**Done when:** `jmc build samples/content --out dist` produces those files, and opening a fragment inside a plain HTML page with the KaTeX CSS shows correct maths.

### Step 9: The minimal web app (L)

**Do**

1. Create the app: `npm create vite@latest apps/web` and choose React + TypeScript (check Vite's current prompts).
2. Build only these screens: home, library (`/library`), and a note page at `/notes/<subject>/<topic>/<slug>` (tutorials under `/tutorials/...`). The three parts come from the `id`. Old URLs are handled by redirects (Step 12).
   *If you accept the recommendation in `docs/decisions.md` item 6, Step 8 already writes complete HTML pages, and this step becomes plain page templates, one CSS file, and one small JS file for search and the PDF button, with no React app yet.*
3. The note page loads the HTML fragment and TOC from `dist/` and shows them. Add a search box that reads `search-index.json`.
4. Add a print stylesheet and a **Download PDF** button that calls `window.print()` (see blueprint section 9.4).
5. Keep the layout plain and focused on reading. Do not copy the old UI.

**Done when:** you can open the library, find a sample note by search, read it with correct maths, and save it as a PDF from the browser.

---

## Part C: Ship

### Step 10: CI and a test deployment (M)

**Do**

1. `.github/workflows/validate.yml` in `jmc-academics` is the workflow (the old `ci/validate.yml` template was removed on 20 December 2026), with action versions checked on 20 December 2026. Push both repositories and fix anything red.
2. `jmc-academic-content/.github/workflows/validate.yml` checks out both repositories, builds `jmc`, and runs `jmc validate`, `jmc build`, and `jmc build --include-drafts` on every push and pull request. It was added on 20 December 2026 and needs the pending `jmc-academics` commit pushed before its first green run.
3. Create a static-hosting project (Cloudflare Pages, Netlify, or GitHub Pages) that builds and publishes `dist/` + the web app. Use its **temporary test URL**, not your real domain.

**Done when:** a change pushed to the content repo is validated automatically, and a valid change appears on the test URL.

### Step 11: Migrate the library (L)

Follow `docs/old-site-migration.md`. In short: work in batches of about 10, give each note front matter and a stable `id` whose last part equals its **old slug**, fix image links that point at Supabase, run `jmc validate`, then compare the new page with the old one.

**Done when:** every item in your Step 0 count is migrated or consciously dropped, and the migration inventory shows each one verified.

### Step 12: Cut over and retire Supabase (M)

1. Run the old and new sites in parallel for a while. Spot-check pages, maths, images, search, PDF export, and phone behaviour.
2. Add the redirects (migration doc).
3. Point your real domain at the new site.
4. Wait, watch for broken links, then take one final Supabase backup and shut the project down.

**Done when:** the public site runs entirely from static files and the Supabase project is gone. **Phase 1 is complete.**

---

## What comes after

Only after Step 12: quizzes and local progress (Phase 2), offline use (Phase 3), the native app only if the installable web app is not enough (Phase 4). The roadmap in the blueprint has the details.
