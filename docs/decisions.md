# Decisions

## Settled (from blueprint revisions 2 and 3)

| Area | Decision |
| :--- | :--- |
| Source of truth | GitHub content repository (`jmc-academic-content`) |
| Authoring | MdLab, writing Markdown only (including quizzes) |
| Generated, never hand-written | JSON, HTML, search index, PDFs |
| PDFs | Not stored in git. Print stylesheet + browser Save as PDF first; build-time PDFs later |
| Rust | Build-time tooling shared with MdLab. Runtime learning logic in TypeScript first |
| Storage | One browser-style layer (IndexedDB, Cache Storage, service worker) everywhere |
| Android | Installable web app (PWA) first; Tauri only if needed |
| Hosting | Static host; Supabase retired after verified cutover |
| Accounts | Not at launch |
| Interactive science tools | Optional, future, off the critical path |

## Proposed in this pack (adopted for Phase 1)

All rows below were adopted; `docs/markdown-syntax.md` is v0.2 and the build/templates implement them.

| Proposal | Why |
| :--- | :--- |
| `id` = `subject.topic.slug`; the file may live anywhere in the content repo | Keeps IDs immutable even if you reorganise folders. The URL is derived from the ID |
| URLs are `/notes/<subject>/<topic>/<slug>` and `/tutorials/<subject>/<topic>/<slug>`, with four wildcard 301 redirects from the old `/notes/<topic>/<slug>` paths | In the old site the first path part was what this pack calls the *topic* (algebra, calculus, discrete, trigonometry), so the old URLs cannot be kept unchanged under a `mathematics` subject. Make the old slug the last part of the ID and the redirects cover every page |
| `order` field instead of prev/next links | The old site stored prev/next but never used them; ordering within a topic is simpler |
| Quiz answers are 1-based (`answer: 2` = second option) | Friendlier for authors. The validator checks the range |
| No H1 in the body; the title comes from front matter | One source for the title |
| Raw HTML in published notes is an error | The renderer currently allows it; published content should be Markdown only |
| Optional `related` field (list of IDs) in front matter | The old database linked each tutorial to its note (`note_id`); the first schema had no way to say this |
| Site pages (About, Privacy, Terms, Contact) are plain Markdown files in a `pages/` folder, outside the library schema | They are not learning resources |

## Closed open items (19 December 2026)

| # | Decision | Evidence and reason |
| :--- | :--- | :--- |
| 1 | **Math engine: KaTeX.** | All 16 real content files validate; the 8 published notes build with **1,600 formulas and 0 KaTeX failures** across 8 rendered fragments (largest: `trigonometric-functions`, 421 formulas; `counting-techniques`, 573). The failure table is empty. KaTeX covers the hardest real notes (trigonometric identities, hyperbolic and exponential/logarithmic functions, counting, pigeonhole, recurrences), so MathJax is not needed. A MathJax path remains available in `jmc-render` via `math_engine = "mathjax"` but is unused. |
| 2 | **KaTeX runs at build time through local Node**, not a Rust binding. | `jmc-render` extracts math segments and invokes `node` with the pinned npm packages in this repo (`katex ^0.19.1`, `mathjax-full ^3.2.1`; install with `npm ci`). `MathEngineConfig::katex_node()` is the default for `RenderOptions::publishing()`. Node was already required by Step 1; the official KaTeX JS gives its exact HTML + MathML and avoids native-library portability risk. CI runs `actions/setup-node` and `npm ci` before `cargo test --workspace`. No network is used by the build itself. |
| 3 | **Callout tags and quiz fields fixed as in `docs/markdown-syntax.md` v0.2.** | Callouts: `NOTE`, `TIP`, `INFO`, `IMPORTANT`, `WARNING`, `CAUTION`, `DEFINITION`, `THEOREM`, `PROOF`, `EXAMPLE`, `QUESTION`, `SOLUTION`; an optional title follows the tag; `SOLUTION` directly after `QUESTION` renders as a collapsed `<details>` with summary "Show solution". Quiz block fields follow `schemas/quiz.schema.json` (`single-choice`, `multiple-select`, `true-false`, `numeric`, `short-text`, `matching`; option answers are 1-based). Every quiz is validated; Phase 1 output omits quiz blocks. |
| 4 | **Allowed values finalized.** | `resource_type` has eight values: `notes`, `worked_examples`, `reference`, `tutorial`, `quiz`, `past_paper`, `video`, `download`. Phase 1 builds pages for `notes`, `worked_examples`, `reference` under `/notes/` and `tutorial` under `/tutorials/`; `quiz` is validated and omitted; `past_paper`, `video`, `download` are not built. `academic_level` is optional and any lowercase slug; no fixed list yet. |
| 5 | **`jmc-render` lives in `jmc-academics/crates/jmc-render`.** | One Rust workspace holds `jmc-models`, `jmc-render`, `jmc-validate`, and `jmc-cli`; `jmc-cli` and MdLab share the same crate. MdLab was switched on 19 December 2026 (see below). |
| 6 | **Full pre-rendered HTML pages**, not a single-page app. | `jmc build` writes complete pages for every published page-bearing resource plus home, library, search, 404, and any `pages/*.md` files. Templates are plain HTML placeholders; `assets/site.js` only adds search, the print button, expanding solutions for print, and opening the wide-screen TOC. No React or front-end build step in Phase 1. |
| 8 | **Raw HTML is rejected**, not stripped. | The validator reports author HTML tags/comments as an error naming file and line; `jmc build` validates before writing, so a raw HTML tag fails the build. `RenderOptions::publishing()` sets `allow_raw_html: false` and `sanitize_raw_html: true`, so raw HTML is escaped rather than passed through; `jmc-render`'s `RawHtmlPolicy::Reject` mode also errors with `file:line` for callers that request it. |
| 10 | **Page-weight budget settled** (table below). | Measured on the real content build of 19 December 2026 (8 resources, 12 pages, 71 files, 9,513,707 bytes, 15 images) and encoded as defaults in `SiteConfig` and in the content repo's `jmc.toml`. `jmc build` enforces every limit below and writes nothing on failure. |

### Page-weight budget (open item 10)

| Item | Limit | Measured 19 Dec 2026 (real content) | Enforced by `jmc build`? |
| :--- | :--- | :--- | :--- |
| One HTML page, gzip | 100 KB | Largest: `trigonometric-functions` 63.18 KB gz (1,379.0 KB raw); next: `counting-techniques` 54.79 KB gz; `exponential-and-logarithmic-functions` 28.81 KB gz. Sample note: 3.04 KB gz | Yes, gzip, every `.html` file |
| Site CSS, gzip | 30 KB | `assets/site.css`: 3.73 KB gz (14.77 KB raw) | Yes, gzip |
| Site JS, gzip | 30 KB | `assets/site.js`: 2.17 KB gz (7.09 KB raw) | Yes, gzip |
| KaTeX CSS, gzip | 30 KB | `assets/katex/katex.min.css`: 3.54 KB gz (24.21 KB raw) | Yes, gzip |
| One KaTeX font, raw | 30 KB | Largest: `KaTeX_AMS-Regular.woff2` 27.42 KB (28,076 bytes) | Yes, raw |
| All KaTeX fonts, raw total | 300 KB | 253.70 KB (259,792 bytes across 20 `.woff2` files) | Yes, raw total |
| One image, raw | 200 KB | Largest: `permutations.png` 193.54 KB (198,190 bytes after processing); total images 757.82 KB | Yes, raw after resizing/re-encoding |
| One SVG, raw | 110 KB | Largest: `complementstreetmap2.svg` 101.25 KB (103,675 bytes). Raised from the initial 100 KB because this real diagram is 101.25 KB | Yes, raw copy |
| Third-party requests | 0 | Browser network audit: 69 requests over 13 page loads, 0 external, 0 failures | Not a build input; verified in browser |

Search index target stays "under 100 KB raw" and is not enforced by `jmc build`; real content measures 7.78 KB raw / 1.65 KB gzip. Size units are KB = 1024 bytes.

**Post-split re-measurement (20 December 2026):** after publishing the Trigonometry & Calculus book and splitting its five oversized chapters, the build is 32 resources, 36 pages, 158 images, 287 files, 68,437 KB. Largest HTML page: `differentiation-hyperbolic-and-higher-order` 81.40 KB gzip / 1,841.11 KB raw (next: `review-exercise-answers` 79.68 KB, `differentiation-techniques` 77.80 KB; all under the 90 KB target). Site CSS 7,001 B gzip / 32,509 B raw; site JS 2,235 B gzip; KaTeX CSS 3,622 B gzip; KaTeX fonts unchanged (253.70 KB raw total). Images: 158 files, 4,223,291 bytes raw total; largest raster `permutations.png` 193.54 KB, largest SVG `complementstreetmap2.svg` 101.25 KB (117 SVGs, 41 rasters). Search index: 26.13 KB raw / 4.05 KB gzip (32 resources). `assets/og-image.jpg`: 48,620 bytes.

## Step 7 MdLab switch (19 December 2026)

- MdLab now depends on the shared renderer at `../jmc-academics/crates/jmc-render` (path dependency from both `src-tauri/Cargo.toml` and `mdlab-content/Cargo.toml`); the duplicate `MdLab/src-tauri/crates/mdlab-render` crate was removed and imports updated to `jmc_render`.
- **Golden check:** before the switch, editor/preview HTML (`mdlab render <note> --editor`, i.e. `RenderOptions::default()`) was frozen for all 8 published real notes (trigonometric, counting, hyperbolic, exponential/logarithmic, pigeonhole, recurrence, transcendental, discrete mathematics). After the switch, all 8 outputs were **byte-identical**: trig 128,133 bytes (`eff56b842f36ae95`); counting 166,890 (`cb0ccd983c407147`); hyperbolic 47,487 (`7e3100669e1d207b`); exponential/logarithmic 51,844 (`d2d13163e6271586`); pigeonhole 35,819 (`cdbf92d7d3817a60`); recurrence 34,629 (`d556a1f2701bd037`); transcendental 10,698 (`0c4392d1a33db3df`); discrete mathematics 7,277 (`c2508009e5057fc5`) (SHA-256 prefixes). No frozen golden changed.
- **One deliberate golden update in MdLab:** `options-publishing.golden.html` drops the `mdlab-frontmatter` metadata card because `jmc-render`'s `RenderOptions::publishing()` sets `render_front_matter_card: false` for site output. All other MdLab fixture/sample goldens are unchanged.
- MdLab checks after the switch: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (56 tests across root, `mdlab-content`, golden/CLI integrations), `cargo build --workspace`, `npm test` (38 pass), and `npm run build` all pass. `cargo tree -p mdlab-content -i jmc-render` resolves to `jmc-academics/crates/jmc-render`. `mdlab validate` still gives 2 `OK` on samples/content (exit 0) and 7 errors on samples/invalid (exit 1).
- **Note for later:** MdLab's GitHub release workflow builds from a standalone checkout, so when that workflow is run it needs a sibling `jmc-academics` checkout (or the planned git-tag dependency). Visual confirmation of MdLab's live app preview against a built page remains a manual acceptance check.

## Still open

Item numbers match the original table; items 1–6, 8, and 10 are closed above.

| # | Question | Decide in |
| :--- | :--- | :--- |
| 7 | What happens to the old **Courses** (`/courses/:slug`) and **JMC+** pages: drop, keep as plain pages, or model later | Step 11 |
| 9 | Which PDFs you have the right to host (see `old-site-migration.md`, section 7), and where non-convertible files and large images live outside git | Step 11 |
| 11 | Hosting provider | Step 10 |
| 12 | Licence for JMC and community content | before Phase 5 |
| 13 | Editorial review roles | before Phase 5 |

## Implementation notes (19 December 2026)

- YAML parsing uses the maintained `yaml_serde = "0.10"` crate (not the archived `serde_yaml`); schema validation uses `jsonschema = "0.66"`. Markdown uses `comrak`; PNG/JPEG processing uses `image`; determinism and hashing use `sha2` and `flate2`.
- The static-site build is in `tools/jmc-cli`; templates, CSS, JS, KaTeX assets, and `_redirects` are embedded in the binary so a release `jmc` can build a site without a source checkout.
- The real content repo carries `jmc.toml` with placeholder `base_url = "https://example.org"`. It must be changed to the real domain at cutover; the OG/Twitter image URLs, canonical links, sitemap, and robots.txt all derive from `base_url`.
- Deferred to later milestones, deliberately: GitHub CI run and test deployment (Step 10), migration and cutover (Steps 11-12), quizzes/progress (M8), offline (M9), and the manual app/device checks listed in `docs/acceptance-checks.md`.

## Book publication, draft rendering, CI, and cleanup (20 December 2026)

- **Maths macros and typo:** `\sech`, `\csch`, and `\arcsec` are defined as `\operatorname{sech}`, `\operatorname{csch}`, and `\operatorname{arcsec}` in both the KaTeX and MathJax Node scripts in `jmc-render` (21 content uses covered without editing the notes); `reciprocal_and_inverse_hyperbolic_macros_render_in_both_engines` tests both engines. The missing comma on line 726 of `review-exercise-answers.md` was fixed to `\sqrt{\arcsec\, 3x}`. With `--include-drafts`, all content rendered with 0 maths/KaTeX errors.
- **Draft rendering:** `jmc build --include-drafts` renders draft and reviewed page-bearing resources for CI and local checks (implementation in `main.rs`/`build/mod.rs`, integration test `include_drafts_renders_draft_resources_and_reports_their_math_errors`). Normal builds still omit drafts.
- **Book split and publish:** the five oversized Trigonometry & Calculus chapters were split on `##` boundaries into 20 chapter-part pages (the 5 original files keep their IDs and first sections; 15 new files were added). Every page has stable `id`, `title`, `description`, `order`, and `related` fields; cross-page links were rewritten to the new page plus anchor and verified in the built output. The overview page is order 1 and links to all parts; `about-this-book` is order 0. Non-overlapping `order` values: trigonometry 0-5; calculus existing notes 0-3, book parts 10-25, review answers 26, important formulae 27. All 24 book files are now `status: published` (32 content files total, all published). Built order is: limits (3 parts) -> differentiation (5) -> integration (4) -> applications (4) -> review answers -> important formulae -> about -> overview -> trigonometry (4). Every built page is under 90 KB gzip (largest 81.40 KB; 100 KB limit).
- **CI:** `jmc-academic-content/.github/workflows/validate.yml` runs on push and pull request: checks out the content repo and `KizioTech/jmc-academics` (`.jmc-toolchain`), sets up Node 24 and Rust, runs `npm ci`, builds release `jmc`, runs `jmc validate .`, `jmc build . --out dist`, and `jmc build . --out dist-drafts --include-drafts`. The duplicate `jmc-academics/ci/validate.yml` was removed, leaving `.github/workflows/validate.yml` as the single app-repo workflow. Action major versions re-checked on 20 December 2026: `actions/checkout@v7`, `actions/setup-node@v7`, `Swatinem/rust-cache@v2`, `dtolnay/rust-toolchain@stable`; npm cache path points at `.jmc-toolchain/package-lock.json`. Both repositories were pushed to `origin/main` on 20 December 2026; the first runs both passed: `jmc-academics` validate run `50642471441` (success) and `jmc-academic-content` validate run `50642476343` (success).
- **Assets:** deleted 28 unreferenced image files (11,360,747 bytes, including two multi-MB SVG photos, old logos/covers, and unused diagrams), leaving 158 images, every one referenced by published content. Created `assets/og-image.jpg` (1200x630, 48,620 bytes) from the navy/cream brand and embedded it in `jmc`; `templates/base.html` now emits Open Graph and Twitter card metadata on every page, with `og:image` absolute from `base_url`. `build.rs` integration tests assert the tags on note and home pages and the emitted asset.
- **Cutover still blocked:** the real production domain is not yet recorded in the repository, so `jmc.toml` keeps `base_url = "https://example.org"` and the cutover metadata/manual checks remain pending.
