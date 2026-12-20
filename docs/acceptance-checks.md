# Acceptance checks

**Status: v0.3 (20 December 2026).** A step is done when its checks pass. Tick them here, or copy the lists into the milestone issues. Where a check says "measure", write the number in `decisions.md`. Only checks backed by a passing test, command, or recorded audit are ticked; unbuilt or manual checks are left open.

## 1. Content and validation (Step 6)

- [x] `jmc validate samples/content` exits 0; both files report `OK`.
- [x] `jmc validate samples/invalid` exits non-zero and reports 7 failing files.
- [x] The duplicate ID is reported on `duplicate-id-b.md`, not on `duplicate-id-a.md`.
- [x] Each error message names the file and says what to fix.
- [x] A published ID that disappears from the library is caught (manual test: delete a file, run the ID check). *(Verified with `jmc build --previous-manifest`, both as a CLI walk-through and as an integration test.)*
- [x] A raw HTML tag in a note is an error.
- [x] A body H1 or a skipped heading level is an error or a warning (decide which). *(Both are errors; unfenced and unlabelled fenced code blocks are errors too.)*

## 2. Renderer (Steps 7 and 8)

- [x] Golden outputs for 3 to 5 real notes are identical before and after extraction. *(MdLab switched to the shared `jmc-render` crate on 19 December 2026; editor/preview HTML for all 8 published real notes was byte-identical before and after.)*
- [ ] MdLab's preview of a note and the built fragment for the same note match (parity). *(Shared renderer and golden preview outputs are in place; final visual comparison inside the running MdLab app against a built page still pending.)*
- [x] Every real note renders with **no unsupported maths expression**.
- [x] Display equations, aligned environments, matrices, and cases render correctly (one test note holds all of them).
- [x] A dollar amount such as `$5` is not treated as maths.
- [x] Maths inside code is left alone.
- [x] All callout types render with a label; `QUESTION` followed by `SOLUTION` produces a collapsed solution.
- [x] `jmc build` twice gives byte-identical `dist/`.
- [x] Drafts and `reviewed` files are absent from `dist/`.

## 3. Web pages (Step 9)

Run on the sample pages, then on every migrated batch.

**Function**

- [x] Library lists every built resource, grouped by subject and topic, in `order`.
- [x] Search finds a sample note by title, by a tag, and by a heading.
- [x] Search with no results shows the empty-state text.
- [x] **Download PDF** opens the print dialog; the PDF has selectable text and unclipped equations.
- [x] Previous/next and related links go to existing pages.
- [x] Every internal link on every page resolves (run the link check).
- [x] `404.html` is shown for an unknown URL on the test host.

**No JavaScript**

- [x] With JavaScript disabled, every page can be read and every page reachable by links.
- [x] Solutions can be opened without JavaScript.

**Network**

- [x] The browser's Network tab shows requests only to the site itself (zero third-party requests).
- [x] No console errors on any page.

**Layout**

- [x] At 360px width: no sideways scrolling of the page; long equations and tables scroll inside their own box.
- [x] At 200% zoom nothing is cut off.
- [x] Light and dark themes both readable.
- [x] Table of contents collapses on phones and sits at the side at 1000px and wider.

**Accessibility**

- [x] Automated check (Lighthouse or axe) reports no serious issues. *(Two minor `empty-table-header` findings remain; see notes.)*
- [x] Keyboard only: reach header, search, table of contents, body links, buttons; focus always visible.
- [ ] Screen reader reads an equation (spot-check one). *(Manual spot-check still pending; MathML is present in output.)*
- [x] Contrast of every colour pair in `web-design.md` section 5 is at least 4.5:1.

**Performance**

- [x] Measure page weight of 3 different pages against the budget in `web-design.md` section 9; record the numbers.
- [x] Lighthouse mobile score recorded (starting target: performance 90+, accessibility 95+, best practices 95+).
- [ ] Test on a throttled connection and on a low-end phone; the note is readable in a few seconds. *(Mobile Lighthouse throttling passes; physical low-end phone still needs a check.)*

## 4. Deployment (Step 10)

- [x] Push to the content repo triggers validation; an invalid push shows a clear failure. *(Both workflows were pushed on 20 December 2026 and passed: `jmc-academics` run `50642471441` and `jmc-academic-content` run `50642476343`. Invalid content is rejected by `jmc validate`, which the content workflow runs; the app workflow's invalid-samples step checks that rejection.)*
- [ ] A valid push appears on the test URL.
- [ ] The test URL serves the compressed version of CSS and HTML (check response headers).
- [ ] Rolling back to the previous deployment works (try it once on purpose).
- [ ] The content repository contains no secrets and no tokens (search before making it public).

## 5. Migration (Step 11)

Per batch of about 10 notes:

- [ ] `jmc validate` passes.
- [ ] Each built page compared with its old page: headings, maths, callouts, images.
- [ ] `grep` checks from `old-site-migration.md` section 4 return nothing unexpected.
- [ ] Inventory rows updated and committed.

For the whole library:

- [ ] Row count equals the Step 0 count; no blank status.
- [ ] Every PDF has one of the four rights outcomes recorded.
- [ ] Total built size is within the budget; no image above its limit.

## 6. Cutover (Step 12)

- [ ] Every old route class has a redirect and was tested with at least one real old URL.
- [ ] A few real old note URLs and a few old tutorial URLs return 301 to the right new page.
- [ ] `/auth`, `/dashboard`, `/admin/*` redirect to home.
- [ ] HTTPS works on the real domain.
- [ ] `sitemap.xml` is reachable; submitted to search engines if wanted.
- [ ] Final Supabase backup restored once on a scratch machine to prove it is usable.
- [ ] One-week watch: nothing broken reported before shutdown.

## 7. Before announcing

- [ ] About, Privacy, Terms, and Contact pages exist and are accurate (Privacy states honestly that there is no tracking, if that is true).
- [ ] Licence line in the footer, or an explicit "decision pending" note on the About page.
- [ ] Every page shows who wrote it.
- [ ] You have read one note end to end on your phone, with the Wi-Fi off, after loading it (a basic offline sanity check; real offline support comes in Phase 3).

## Evidence notes (19 December 2026)

- **Validation:** `samples/content` → 2 `OK`, exit 0. `samples/invalid` → 7 `ERROR` blocks / 7 issues (one `OK`: `duplicate-id-a.md`; duplicate reported on `duplicate-id-b.md` as `id: duplicate of duplicate-id-a.md`), exit 1. Real content: 16 files validate; 8 published notes are built and 8 drafts are absent.
- **Builds:** fresh sample build → 1 resource, 5 pages, 0 images, 35 files, 358,917 bytes; fresh real build → 8 resources, 12 pages, 15 images, 71 files, 9,513,707 bytes. Two builds of each were byte-identical (tree hashes `5330459ae648f21b` and `a7ceab5cd48b7cbe`).
- **Maths:** 1,600 KaTeX-rendered formulas across the 8 real note fragments, 0 rendering issues. Renderer tests cover display/aligned/matrix/cases, currency not maths, and maths in inline and fenced code left alone.
- **Links and no-JS:** internal link audit over 71 HTML files: 316 links, 0 missing. Fresh no-JS browser run over all 12 real pages: each has a title, exactly one `h1`, readable content, and all 11 non-404 pages are reachable from `/` by links alone; search shows its no-JS message. Sample note no-JS: solution starts closed, opens and closes by native click; print button stays hidden.
- **Browser/network:** 13 page loads, 69 requests, 0 failures, 0 external requests, 0 console/network errors. `404.html` returned status 404 with `Page not found`, library link, and search form for an unknown URL on the test host.
- **Layout and themes:** 360px across 12 pages: 0 failures, 0 page overflow; 0 touch targets under 44px. 200%-zoom-equivalent (640 CSS px) across 12 pages: 0 failures. TOC checks: 999px closed/block, 1000px open/grid, 1280px sticky grid. Contrast minimum: light 4.64:1, dark 6.89:1.
- **Axe:** serious/critical violations 0 across 12 pages. Two minor `empty-table-header` findings remain: `trigonometric-functions` (4 cells) and `pigeonhole-principle` (15 cells).
- **Keyboard:** 28-tab walk on `trigonometric-functions` reached header, search, TOC, body links, buttons and pager with visible focus (0 failures); skip link focuses `#main`. Display equations (`.katex-display`) and `.table-scroll` wrappers carry static `tabindex="0"` focus targets; no JavaScript scroll-region scan.
- **Print/PDF:** `window.print` stub called once; solutions expand on `beforeprint` and restore on `afterprint`. Sample PDF: 2 pages, 50,842 bytes. Real `trigonometric-functions` PDF: 29 pages, 353,266 bytes; title, canonical URL, and selectable text preserved. An aligned display equation on printable page 12 measured 11px wider than the print content box in Chromium (`scrollWidth 639` vs `628`) but is visually unclipped in the rasterised PDF page.
- **Lighthouse mobile (fresh final build):** home 99/100/100/100 (FCP/LCP 0.8s, TBT 130ms, CLS 0, 8 KiB, 3 requests); library 100/100/100/100 (0.8s, TBT 60ms, CLS 0, 8 KiB, 3 requests); `trigonometric-functions` 92/100/100/100 (FCP/LCP 1.3s, TBT 320ms, CLS 0.042, 116 KiB, 6 requests); `counting-techniques` 92/100/100/100 (FCP/LCP 1.3s, TBT 330ms, CLS 0.046, 112 KiB, 7 requests). Scores vary between runs (one earlier counting run scored 89 performance). Categories are performance/accessibility/best-practices/SEO.
- **Content-visibility:** all 379 `.prose > *` elements on `trigonometric-functions` use `content-visibility: auto` on screen (visible in print); scroll height 38,875 → 39,320px, CLS 0.0414 from one initial shift and no shift while scrolling; deep anchor and late display-equation focus work.
- **MdLab switch (Step 7, 19 Dec 2026):** MdLab (`MdLab/src-tauri`) now depends on `../jmc-academics/crates/jmc-render`; its duplicate `crates/mdlab-render` crate was removed and imports updated. Preview/editor output for all 8 real notes was byte-identical before and after (sizes 7,277–166,890 bytes; hashes recorded in `decisions.md`). One intentional MdLab golden update: `options-publishing.golden.html` omits the metadata card (site publishing preset). MdLab `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (56 tests), `cargo build --workspace`, `npm test` (38 pass), and `npm run build` pass. Live-app preview vs built-page visual parity remains unticked.
- **Local preview launcher (19 Dec 2026):** `preview.cmd` (and `scripts/preview.ps1` + `scripts/serve.mjs`) builds the sibling `..\jmc-academic-content` into `dist` and serves it over HTTP on `127.0.0.1:4173`. Verified after starting it via `cmd /c preview.cmd -NoOpen`: `/`, `/library/`, `/search/`, `sitemap.xml`, `robots.txt`, `_redirects`, `404.html`, `search-index.json`, `manifest.json`, `assets/site.css`, and `assets/site.js` all return 200; unknown URLs return 404; gzip is applied when requested; the home page has the expected navigation and a built note page (`/notes/mathematics/calculus/transcendental-functions/`) is fully pre-rendered (171 KaTeX spans, MathML annotations, `data-print` button, deferred `site.js`). Sample content via `preview.cmd -Content samples\content -Port 4174 -NoOpen` also serves correctly. Restored `dist` to the real content build (71 files, 9,291 KB) and stopped both test servers. `target\release\jmc.exe --help` exits 0; it is a CLI, so double-clicking it only flashes usage text.
- **Design and logo refresh (19 Dec 2026):** Applied the navy/blue academic direction from the supplied showcase mockups within Phase 1 scope: navy header and footer, cream open-book mark, serif display headings, blue primary actions, card-based home (hero + "Start here"), library (subject banner, topic panels, resource cards), note page (left TOC column, body card, right related-resources column at wide widths), tinted rounded callouts, dark-mode variants, and a print reset that strips card chrome. Added `assets/logo.svg` (full navy/cream lockup) and `assets/logo-mark.svg` (inline header/footer mark and data-SVG favicon); no web fonts, third-party assets, quizzes, bookmarks, progress, accounts, or offline UI were added. `cargo fmt --all -- --check` clean; `cargo test --workspace` 75 tests pass; `jmc validate` passes all 16 content files (8 published, 8 drafts); `jmc build` writes 8 resources, 12 pages, 15 images, 71 files, 9,571,855 bytes. Budgets after the redesign: HTML largest 65,564 B gzip (64.03 KB; limit 100 KB), site CSS 6,992 B gzip / 32,509 B raw (limit 30 KB gzip), JS 2,226 B gzip, KaTeX CSS 3,625 B gzip; images, SVGs, and KaTeX fonts unchanged and within limits. Token contrast re-verified for both themes, including callouts and placeholders: minimum light 4.79:1, minimum dark 5.15:1; focus outlines switch to cream on navy surfaces.
- **Redesign browser verification (19 Dec 2026):** CDP checks against the real build at 360/390/768/1000/1366px on home, library, search, and a note found 0 overflow cases; 12/12 pages have exactly one `h1`. axe reports 0 WCAG A/AA violations; an all-rules run leaves only the same 2 minor `empty-table-header` findings (19 header cells across `trigonometric-functions` and `pigeonhole-principle`). 0 console errors, 0 failed requests, 0 external requests. Search (`?q=trigonometric` gives 2 results), PDF button reveal, TOC auto-open, and no-JS fallbacks (print button hidden, TOC closed, search no-JS message) still pass. All 15 image URLs return 200; every lazy image on the trig and counting notes loads once scrolled into view, and 390px note pages have no sideways scrolling. Print emulation hides header, footer, TOC, related, pager, and actions; shows the print-only canonical line; removes card borders/backgrounds; and keeps prose visible. Chromium print-to-PDF of `transcendental-functions` gives 2 pages / 108,237 bytes. Lighthouse mobile on the final build: home 97/100/100/100, library 99/100/100/100, `trigonometric-functions` 91/100/100/100 (performance/accessibility/best-practices/SEO); FCP/LCP 0.8-1.3s, TBT 130-360ms, CLS 0, 12-120 KiB over 3-6 requests.
- **Still pending:** MdLab live-app preview vs built-page visual parity, screen-reader spot-check, physical low-end phone and Android WebView printing, test deployment, migration, cutover, social link-preview verification after the real domain is set, and the section 7 pre-announcement checks. (GitHub CI runs are now green; see 20 December 2026 below.)

### 20 December 2026

- **Book publication and page budgets:** all 24 Trigonometry & Calculus book files are published, split from the five oversized chapters into 20 chapter-part pages plus 4 front/back pages (overview, about, important formulae, review answers); 32 content files total, all published. `jmc validate` passes all 32 (exit 0). `jmc build` writes 32 resources, 36 pages, 158 images, 287 files, 68,437 KB; `jmc build --include-drafts` gives the same output now that no drafts remain. Largest page is `differentiation-hyperbolic-and-higher-order` at 81.40 KB gzip / 1,841.11 KB raw (next: `review-exercise-answers` 79.68 KB, `differentiation-techniques` 77.80 KB), all under the 90 KB target and 100 KB budget. Two fresh builds were byte-identical (tree hash `6686d968ac794768`). Internal link audit over the 36 pages: 489 internal links and 11 same-page anchors, 0 missing pages, 0 missing anchors. Ordering is non-overlapping per topic (trigonometry 0-5; calculus 0-3 existing notes, 10-25 book parts, 26 review answers, 27 important formulae) and the pager chain follows the book order.
- **Maths:** `\sech`, `\csch`, `\arcsec` macros render in both KaTeX and MathJax (`reciprocal_and_inverse_hyperbolic_macros_render_in_both_engines`); `review-exercise-answers.md` line 726 typo fixed. Draft build rendered all content with 0 maths/KaTeX errors. `cargo test --workspace` in `jmc-academics` passes (including the new `--include-drafts` integration test), `cargo fmt --all -- --check` is clean, and MdLab's `src-tauri` workspace tests still pass after the shared renderer change.
- **CI configuration:** `jmc-academic-content/.github/workflows/validate.yml` added (push/PR: checks out both repos, `npm ci`, builds release `jmc`, runs `validate`, `build`, and `build --include-drafts` to `dist-drafts`). `jmc-academics/ci/validate.yml` was removed, keeping only `.github/workflows/validate.yml`. Action versions re-checked on 20 December 2026 (`actions/checkout@v7`, `actions/setup-node@v7`, `Swatinem/rust-cache@v2`, `dtolnay/rust-toolchain@stable`). Both commits were pushed and both workflows passed on 20 December 2026 (`jmc-academics` run `50642471441`, `jmc-academic-content` run `50642476343`).
- **Assets and social metadata:** 28 unreferenced images (11,360,747 bytes) deleted, leaving 158 images, all referenced. Added `assets/og-image.jpg` (1200x630, 48,620 bytes), embedded it in `jmc`, and added Open Graph/Twitter tags to `templates/base.html`; tests assert `og:type=article`/`og:site_name`/`og:image`/`twitter:card` on a note page and `og:type=website` plus the configured `base_url` on the home page.
- **Figures, tables, and captions centered:** `.prose img` is block-level with `margin-inline: auto`; `.prose figure`/`figcaption` center their contents; `.table-scroll` hugs narrow tables (`width: fit-content; max-width: 100%; margin: 0 auto`) with `margin-inline: auto` on `.prose table` as fallback. Book captions (italic paragraphs directly after an image or table) are centered by `.prose p:has(> img):not(:has(> :not(img))) + p:has(> em:only-child)` and `.prose .table-scroll + p:has(> em:only-child)`. Verified in headless Chrome via CDP across all 32 note pages at 1280px: all 131 figure/table captions centered, 0 selector misses, 0 unintended italic paragraphs centered, 0px page overflow; `limits-and-continuity` also checked at 390px (all 5 tables and 4 images centered, wide tables scroll inside their own box, scrollWidth 445 vs clientWidth 327, 0px overflow) and `trigonometry-graphs-and-review` at 390px (28 captions, 0 uncentered, 0px overflow).
- **Cutover metadata still open:** the real production domain/base URL has not been supplied, so `jmc.toml` still uses `https://example.org` and social-preview, manual device/screen-reader, and test-deployment checks remain pending.
