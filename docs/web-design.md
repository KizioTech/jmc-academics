# Web design: LibreTexts open-textbook library layout

**Status: v0.7 (25 December 2026).** The implemented spec for Step 9 of `START-HERE.md`, refreshed after the person corrected the earlier reference: **a simple but rich site with a minimal layout and the look of LibreTexts (or Coursera)** — specifically LibreTexts' open-textbook library, not TeX Live. In practice that is a white-paper, serif-typeset reading page under a deep ocean-blue masthead, with a Bookshelves hierarchy, numbered `1.1` chapters, and a persistent textbook contents sidebar, keeping the JMC Academics open-book mark and Open Graph / Twitter card metadata. It uses **full pre-rendered pages** (open item 6, decided 19 December 2026): plain HTML templates, one CSS file, one small JS file, and no front-end build step. Design decisions A-G are settled in section 11.

**What the direction means.** "Better" is not more decoration; it is less chrome and more structure. LibreTexts contributes the textbook wayfinding: a dark-blue library masthead with search, a Bookshelves home page with real counts and topic previews, a numbered bookshelf → chapter → page hierarchy (`1. Mathematics` → `1.1 Calculus` → lessons), a left textbook contents tree that highlights the current page, numbered sections (`1.`, `2.`) in the reading column, labelled theorem/definition/example boxes, and Previous / Next page navigation. Every count, topic list, and link is generated from the real content manifest — nothing is invented or half-finished.

**What changed in v0.7 (25 December 2026).** The Coursera-royal-blue accents and white header became LibreTexts ocean blue (`#127bc4`, `#0e5e95`) with a deep-blue `#0d446e` masthead and footer and pale-blue `#eef7fe` tints; the course-catalogue and syllabus language became Bookshelves and chapters with `1.1` numbering; and note pages gained a real Bookshelf contents sidebar listing every subject, topic, and lesson from the manifest, with `aria-current="page"` on the open page. All WCAG AA colour pairings were recomputed (minimum 6.17:1 in light, 6.17:1 in dark), all existing markup hooks used by the build tests and `site.js` were kept, and print output was updated.

The goal is a site that does one job: let a student read, find, and print mathematics, quickly, on a cheap phone, at 3 a.m.

## 1. Principles

1. **Reading first.** One typeset column of serif text on white paper. Nothing competes with the maths.
2. **Plain HTML works.** Reading, navigation, and printing need no JavaScript. Search and the PDF button are enhancements.
3. **No third-party requests.** No CDN, no web fonts, no analytics, no embeds. Every file comes from the site itself. This is what makes later offline use possible.
4. **Light and fast.** One CSS file, one small JS file, system fonts, an inline SVG brand mark, and no bitmap images or decorative hero art in the chrome.
5. **Nothing half-finished is shown.** No empty pages, no dead menu items, no "coming soon" (blueprint 19.11). Only Phase 1 features appear: no quizzes, bookmarks, progress, accounts, or offline controls.
6. **Do not copy the old UI.** Start from content, not from the previous look.

## 2. Pages

| Page | URL | Source | Notes |
| :-- | :-- | :-- | :-- |
| Home | `/` | template | Minimal LibreTexts-style library title page: eyebrow, name and tagline, search box, "Browse the bookshelves" button, and real library totals; then "Browse by subject" bookshelf tiles with resource/topic counts and topic previews generated from real content (linking to Library subject anchors), followed by "Start here" with the first four resources as numbered rows in library order |
| Library | `/library/` | generated from manifest | Numbered bookshelf sections (`1.`, `2.`) with name, resource and topic counts, `1.1` chapter headings with hairline dividers, then numbered lesson rows in `order` |
| Note | `/notes/<subject>/<topic>/<slug>/` | content file | `resource_type: notes`, `worked_examples`, `reference` (see 2.1) |
| Tutorial | `/tutorials/<subject>/<topic>/<slug>/` | content file | `resource_type: tutorial` |
| Search | `/search/` | template plus `search-index.json` | Works with `?q=`; shows no-JS message without JavaScript |
| Static pages | `/<slug>/` (`pages/<slug>.md`) | plain Markdown | Reading layout with site chrome; title and body, no metadata line, TOC, or print button. Menu links appear only for pages that exist |
| Not found | `/404.html` | template | Message, search form, link to Library |

The Library is one page. With about 18 resources, per-topic pages are not needed yet. Add them when the Library page gets long.

### 2.1 Other resource types

Only `notes` and `tutorial` have agreed URLs. For Phase 1:

- `worked_examples`, `reference`: use the notes layout under `/notes/...`. **Settled (decision A).**
- `quiz`: not published as pages in Phase 1. The validator still checks them, and built notes omit quiz blocks. **Settled (decision B).**
- `past_paper`, `video`, `download`: not built in Phase 1. Link or list as recommended reading only (rights permitting).

## 3. Layout

A minimal LibreTexts-style textbook layout on a white canvas, structured by typography, numbering, and hairline rules rather than nested cards. Notes become a three-column reading workspace at wide widths.

| Element | Rule |
| :--- | :--- |
| Reading width | Shared container `min(100% - 2rem, 70ch)` for static pages; home body and library `min(100% - 2rem, 76rem)` inside a full-width `.home` wrapper; search and 404 `min(100% - 2rem, 54rem)`. At `1000px` and wider a note uses a grid inside `min(100% - 2rem, 78rem)`: sticky, independently scrolling `16rem` Contents/ Bookshelf column on the left and content up to `66ch`. At `1200px` and wider it adds a sticky `14rem` Further reading column on the right inside `min(100% - 2rem, 82rem)` |
| Header | LibreTexts-style deep-blue masthead with a `3px` ocean-blue bottom rule: cream open-book mark and "JMC Academics" in serif on the left; white links to Home, Library, Search, and About (About only when `pages/about.md` exists); white compact search field labelled "Site search" with a blue search button on the right. Wraps onto a second line on narrow screens (the field appears from `52rem`); no hamburger menu |
| Footer | Deep-blue block with a `3px` ocean-blue top rule, brand mark, name, short tagline; links to About, Privacy, Terms, and Contact only when the matching page exists; the source repository link (`source_url`); copyright and "content licence: decision pending" line |
| Table of contents | Two collapsible sections in `.note-aside`: "Contents" (numbered links to headings in the current page) and "Bookshelf contents" (every subject → topic → lesson from the manifest, with `aria-current="page"` on the current lesson and CSS `1.` / `1.1` numbering). Collapsed inside `<details>` on phones and narrower screens; in the sticky left column at `1000px` and wider, where `site.js` opens both by default. On mobile/tablet the aside sits between the title and the body. Native toggle always works; without JavaScript both start closed |
| Breadcrumb | `Library / Subject / Topic` at the top of the note header (Library is the link), above a `2px` blue rule under the header |
| Further reading | In the sticky right column with a hairline left rule from `1200px`; below the body in the content column at `1000-1199px`; after the pager on narrower screens |
| Spacing | One scale: `0.25, 0.5, 1, 1.5, 2, 3` rem |

Resource entries are numbered hairline lesson rows (serif title, type badge, description, arrow) rather than raised cards. Subject tiles on the home page show the subject name, real resource/topic counts, and a plain-text topic preview. The note body and static/search panels sit on flat white sheets with hairline borders and an ocean-blue top rule; the note header, Contents, Bookshelf contents, Further reading, subject sections, and topic chapters sit directly on the canvas with rules and whitespace. There are no carousels, sliders, bitmap hero images, JavaScript menus, or decorative animations; only brief colour transitions on hover, disabled under `prefers-reduced-motion`.

## 4. Note page template

Top to bottom (DOM order; wide screens place the sidebars in columns):

1. Skip link ("Skip to content", focuses `<main id="main" tabindex="-1">`)
2. Header
3. Breadcrumb, inside the ruled note header
4. `<h1>` from the front matter title
5. Meta line: resource type, academic level (if set), author name
6. **Download PDF** button (`hidden` attribute; `site.js` reveals it and wires `window.print()`)
7. Contents and Bookshelf contents (in `<aside class="note-aside" aria-label="Contents">`; two collapsible ruled lists on small screens, scrollable left column at wide widths)
8. Body sheet (the rendered fragment inside `.prose`, with CSS-numbered `h2` sections), with previous / next links below it in library order for the same subject and topic
9. Further reading (from `related`), if any (right column at wide widths, otherwise below the body)
10. Footer

The body never contains an H1 (syntax rule), so the template's `<h1>` is the only one on the page.

## 5. Visual style

**Type**

- System fonts only: `system-ui, -apple-system, "Segoe UI", Roboto, sans-serif` for interface chrome; `"Iowan Old Style", "Palatino Linotype", Palatino, Georgia, "Times New Roman", serif` for reading text and display headings; `ui-monospace, Menlo, Consolas, monospace` for code. Maths uses KaTeX's own fonts, hosted locally. No web fonts are downloaded.
- Base size `1.0625rem` (17px); line height `1.65` (`1.75` in prose); heading line height `1.2`. Page `h1` is `clamp(1.95rem, 4vw, 2.65rem)`; the home title-page headline is `clamp(2.4rem, 5.5vw, 3.8rem)`.
- Scale: body, `h3` 1.24x, `h2` 1.55x, `h1` fluid; headings, prose, resource titles, and search result titles use the serif reading stack, UI chrome uses the sans stack.
- Textbook numbering is generated in CSS, so the content Markdown stays clean: `.prose h2` gets `1.`, `2.` section numbers, the Contents list gets matching numbers, Library bookshelves get `1.`, `2.`, their chapters get `1.1`, `1.2`, and the Bookshelf contents tree uses the same `1.` / `1.1` numbering.

**Colour.** Two themes selected by `prefers-color-scheme`; no toggle in Phase 1. Defined once as CSS custom properties.

| Token | Light | Dark | Use |
| :-- | :-- | :-- | :-- |
| `--bg` | `#ffffff` | `#101820` | white paper canvas |
| `--card` | `#ffffff` | `#16222e` | note body sheet, panels |
| `--soft` | `#eef7fe` | `#1b2c3c` | pale-blue hover fills, code blocks, current TOC row |
| `--text` | `#243240` | `#e2edf6` | body text |
| `--heading` | `#0d446e` | `#f2f8fc` | headings |
| `--muted` | `#4a5c6e` | `#a9c1d6` | meta and secondary text |
| `--border` | `#d4e4f0` | `#2b4155` | hairline rules |
| `--border-strong` | `#a8c8e0` | `#3e5b75` | stronger rules, button borders |
| `--accent` | `#0d5a91` | `#79c3f2` | links, focus, numbering, icons |
| `--accent-strong` | `#0a4470` | `#a9dcfb` | hover and brand emphasis |
| `--primary` | `#0e5e95` | `#1665a0` | primary buttons, next-pager link |
| `--primary-hover` | `#0a4470` | `#0e5e95` | primary hover |
| `--on-primary` | `#ffffff` | `#ffffff` | text on primary buttons |
| `--masthead` / `--masthead-text` | `#0d446e` / `#ffffff` | `#092b46` / `#ffffff` | LibreTexts-style top band |
| `--masthead-muted` | `#d6ebfa` | `#ccecfd` | masthead hover and muted links |
| `--navy` / `--cream` | `#0d446e` / `#f6ecd2` | same | brand logo mark and selection |
| `--footer-bg` / `--footer-text` | `#0d446e` / `#e8f4fc` | `#092b46` / `#e2edf6` | footer |
| `--footer-muted` | `#ccecfd` | `#b6d4e8` | footer tagline and copyright |
| `--chip-bg` / `--chip-text` | `#e1f1fc` / `#0a4470` | `#17344a` / `#b6e2fc` | resource type badges |
| `--rule` | `#127bc4` | `#5aa9dc` | blue rules, top borders, current TOC marker |

The cream open-book mark sits directly on the deep-blue masthead and footer (8.63:1). Search-field placeholders use `--placeholder` (`#4a5c6e` on white, `#a9c1d6` on dark card).

Verified 25 December 2026 against **WCAG AA** (4.5:1 for text) for all text/background pairings in both themes: minimum light ratio 6.36:1 (`--muted` on `--soft`), minimum dark ratio 6.17:1 (white on primary button `#1665a0`). **Prose links** are underlined; navigation and row links rely on layout, numbering, and hover underline. **Focus** is a 3px solid accent outline with 2px offset via `:focus-visible`, never removed.

## 6. Components

### 6.1 Callouts

A callout is a plain tinted box with a **text label** and a uniform border (no left border stripe). Colour is never the only signal.

| Callout | Label | Accent hue | Behaviour |
| :-- | :-- | :-- | :-- |
| `DEFINITION` | Definition | blue | Always open |
| `THEOREM` | Theorem | purple | Always open |
| `PROOF` | Proof | grey | Always open; ends with a small square mark |
| `EXAMPLE` | Example | brick red | Always open |
| `QUESTION` | Question | amber | Always open |
| `SOLUTION` | Solution | grey | Collapsed `<details>` when directly after `QUESTION`; summary text "Show solution". Otherwise open |
| `NOTE` `TIP` `INFO` | Note / Tip / Info | blue / green / teal | Always open |
| `IMPORTANT` `WARNING` `CAUTION` | Important / Warning / Caution | amber or red | Always open |

Titles after the tag appear next to the label. Callouts are tinted, rounded boxes with a single uniform 1px border and no left border stripe; the text badge and dot always name the type. The `QUESTION` and `SOLUTION` pair uses native `<details>` and needs no JavaScript.

### 6.2 Maths

- Rendered at build time by KaTeX (0.19 via local Node; MathJax is an available fallback engine). Each expression carries KaTeX's visual HTML (`aria-hidden="true"`) plus MathML with a TeX annotation for screen readers.
- Inline maths never breaks the line height.
- Display equations are wrapped in `.katex-display` with `overflow-x: auto; overflow-y: hidden`, so long equations scroll inside their own box on narrow screens; the page itself never scrolls sideways. Each `.katex-display` receives a static `tabindex="0"` at build time and a visible `:focus-visible` outline, so keyboard users can focus and sideways-scroll long equations without JavaScript. There is no JavaScript scroll-region scan.
- KaTeX CSS and fonts are served from the site (`/assets/katex/katex.min.css`, `/assets/katex/fonts/`). The build ships all 20 woff2 fonts; a page downloads only the fonts its rendered maths needs.

### 6.3 Code, tables, images

- Code blocks: monospace, `--surface` background, horizontal scroll, no syntax-highlighting scripts (highlight at build time later, if wanted).
- Tables: wrapped at build time in `<div class="table-scroll" tabindex="0">` with `overflow-x: auto` and a visible `:focus-visible` outline, so wide tables scroll in their own box and can be scrolled by keyboard without JavaScript. The scroll box hugs narrow tables and is always horizontally centered on the page (`width: fit-content; margin-inline: auto`, with `margin-inline: auto` on the table itself as fallback); wide tables stay within the content width and scroll. Header row bold; no zebra stripes needed.
- Images and figures: `max-width: 100%`, `height: auto`; the build rewrites local images to `/assets/images/...` and adds explicit `width` and `height` where known, plus `loading="lazy" decoding="async"`. Standalone images, `<figure>` blocks, and `<figcaption>` captions are always horizontally centered (`display: block; margin-inline: auto` on images, centered figure text and captions). Book captions are written as italic paragraphs directly after the image or table, so `.prose p:has(> img):not(:has(> :not(img))) + p:has(> em:only-child)` and `.prose .table-scroll + p:has(> em:only-child)` center those too, including multi-image rows and captions inside callouts. Alt text is required by the validator.

### 6.4 Buttons

Button controls are **Download PDF** and the search submit buttons; "Browse the bookshelves" is a link styled like a button. All use the bordered `.button` style with `min-height: 44px`; primary actions (search, Download PDF, next lesson) use the LibreTexts-blue `--primary` fill, while the header search submit is a compact blue square button. Resource rows, Further reading links, and pager links are whole-row links with at least 44px height.

## 7. Search

- A search form in the header on every page (accessible name "Site search") and forms on the home, search, and 404 pages (accessible name "Library search"). All submit GET to `/search/?q=...`.
- Without JavaScript, `/search/` shows: "Search needs JavaScript. You can browse every resource in the Library." (Library is a link). The page does not fetch anything.
- With JavaScript, `site.js` on `/search/` reads `q` from the URL and copies it into the input. An empty query shows the prompt "Type a word or phrase to search." and fetches nothing. A non-empty query fetches `/search-index.json` once and filters in the browser.
- Matching (Phase 1): case-insensitive Unicode word tokens; every query token must match some field; whole-word and prefix matches across title, tags, headings, and description. Fields are weighted in that order (title, then tags, then headings, then description), with a whole-word bonus; ties sort by title then ID. No fuzzy search, no stemming. Status text is announced through a `role="status" aria-live="polite"` region.
- Each result lists the title as a link to the stable URL derived from the ID, a type badge, subject/topic, and description.
- Empty state: "No results for 'x'. Try fewer words, or browse the Library." (Library is a link). A fetch failure shows "Search could not be loaded. Browse the Library instead."
- The index contains only built resources and only title, description, subject, topic, type, tags, and heading texts — no body text.

## 8. Print and PDF

Phase 1 PDF export is the browser's print function (blueprint 9.4). The **Download PDF** button calls `window.print()` and is hidden when JavaScript is off. The print stylesheet:

- Hides the skip link, header, footer, Contents, breadcrumb, actions/print button, Further reading list, previous/next, search form/status/results, homepage search and buttons, library stats, "Browse by subject" band, section headings, and `<noscript>`; keeps the homepage title and tagline.
- Sets `@page { margin: 2cm }`, black text on white, and body `11pt`; `.note-layout`/`.container` become full-width blocks, and note sheets lose their background, border, radius, and padding so the maths prints as one clean column with numbered sections.
- Prints a small `.print-only` line (`<resource type> · <canonical URL>`) above the title on note pages, alongside the title, meta line, and body.
- Avoids page breaks inside `.katex-display`, `.callout`, `pre`, `table`, `figure`, `img`, `blockquote`, and `tr`; keeps headings with the following content (`break-after: avoid`); keeps orphans/widows at 3.
- Makes `.katex-display`, `pre`, `table`, and `.table-scroll` overflow visible in print.
- Shows link addresses for external links only (`a[href^="http"]::after`), not internal ones.
- **Solutions:** expanded in the printout (a PDF of a note is a reference copy). `site.js` listens for `beforeprint` and opens every closed `<details>`, remembering which ones it opened, then closes those same ones on `afterprint`. Already-open details stay open. Without JavaScript, solutions print in their on-screen state (collapsed).

**Verified 19 December 2026:** `window.print` called once via stub; solutions closed→opened on `beforeprint`→restored on `afterprint`; sample PDF 2 pages / 50,842 bytes; real `trigonometric-functions` PDF 29 pages / 353,266 bytes, with title, canonical URL, and selectable text preserved. One real aligned display equation measured 11px wider than the print content box (`scrollWidth 639` vs `628`) but is visually unclipped in the rasterised PDF page. Re-checked after the visual refresh: print emulation hides the header, footer, TOC, related list, pager, and actions; card borders and backgrounds reset; a `transcendental-functions` print-to-PDF is 2 pages / 108,237 bytes (`docs/acceptance-checks.md`).

**Known risk:** printing from an Android WebView may not work and has not been tested on a real device yet. The fallback is build-generated PDFs (roadmap M9).

## 9. Accessibility, performance, and device targets

**Accessibility (aim for WCAG 2.2 AA)**

- Semantic landmarks: `header`, `nav`, `main`, `footer`, with distinct labels where needed (main nav "Main", site search "Site search", page search "Library search", TOC, breadcrumb, pager, footer). One `h1` per page. No skipped heading levels in content.
- Skip link first in the tab order; it targets `<main id="main" tabindex="-1">`.
- All interactive elements usable by keyboard with visible focus. Global `:focus-visible` outline is 3px solid `--accent` with 2px offset; `.katex-display` and `.table-scroll` carry static `tabindex="0"` and their own visible focus outline, with no JavaScript scroll-region scanning. Touch targets are at least 44px.
- Maths includes MathML output so screen readers can read it. *(Manual screen-reader spot-check still pending.)*
- Language set on `<html lang>` from front matter for notes/tutorials (templates use `en`).
- Respect `prefers-reduced-motion`: page scrolling becomes instant and all hover/focus transitions are disabled. There are no decorative animations.
- Zoom to 200% without losing content or needing sideways scrolling (checked at the equivalent 640 CSS px viewport across all 12 real pages).
- Performance: under `@media screen`, `.prose > *` uses `content-visibility: auto; contain-intrinsic-size: auto 5rem` to skip off-screen note blocks; print overrides this to `content-visibility: visible`. On `trigonometric-functions` this measured CLS 0.0414 (one initial shift, none while scrolling), with deep anchors and late display-equation focus working.

**Performance budget (settled 19 December 2026, open item 10)**

| Item | Limit | Measured on real content (20 Dec 2026) |
| :-- | :-- | :-- |
| HTML page, gzip | 100 KB | Largest 79.99 KB gz (`differentiation-hyperbolic-and-higher-order`) on the v0.7 real-content build; all 36 pages under 80 KB gz |
| Site CSS, gzip | 30 KB | 7.63 KB gz (37.32 KB raw) after the v0.7 LibreTexts refresh |
| Site JS, gzip | 30 KB | 2.18 KB gz (7.09 KB raw) |
| KaTeX CSS, gzip | 30 KB | 3.54 KB gz (24.21 KB raw) |
| Any single image, raw | 200 KB | Largest 193.54 KB (`permutations.png`, 198,190 bytes after processing) |
| Single SVG, raw | 110 KB | Largest 101.25 KB (`complementstreetmap2.svg`, 103,675 bytes) |
| One KaTeX font, raw | 30 KB | Largest 27.42 KB (`KaTeX_AMS-Regular.woff2`, 28,076 bytes) |
| All KaTeX fonts, raw total | 300 KB | 253.70 KB (259,792 bytes, 20 woff2 files) |
| Third-party requests | 0 | 0 external requests in the browser network audits before and after the redesign |

Search index target (not enforced by the build): under 100 KB raw; real content (32 resources) measures 26.13 KB raw / 4.05 KB gzip. `jmc build` fails when any page, stylesheet, script, KaTeX file, image, or SVG exceeds its enforced budget. HTML/CSS/JS/KaTeX CSS are measured gzip-compressed; images, SVGs, and fonts are measured raw.

**Lighthouse mobile (v0.4 navy-card build, 19 December 2026):** home 97/100/100/100, library 99/100/100/100, `trigonometric-functions` 91/100/100/100 (performance/accessibility/best-practices/SEO). FCP/LCP 0.8-1.3s, TBT 130-360ms, CLS 0, 12-120 KiB transferred over 3-6 requests. Performance varies between runs. The v0.7 refresh adds no requests and keeps the CSS under the same gzip budget, but Lighthouse has not yet been re-run on v0.7.

**Targets**

- Smallest supported screen: `360px` wide.
- Test devices: your own phone, plus one low-end Android phone or throttled emulation ("Slow 4G", 4x CPU slowdown). *(Mobile Lighthouse throttling passes; physical low-end phone still needs a check.)*
- Browsers: current Chrome, Firefox, Safari, Edge. No Internet Explorer.

## 10. Files the web layer consists of

```
templates/
  base.html       shell: head metadata, inline data-SVG favicon, skip link, main, placeholders
  note.html       note and tutorial pages
  home.html       home page
  library.html    library page
  search.html     search page
  page.html       static pages
  404.html
assets/
  site.css        everything, including content-visibility and @media print
  site.js         search, PDF button, print handlers, wide TOC opening (2.17 KB gz)
  logo.svg        full square navy/cream JMC Academics lockup (repository brand asset)
  logo-mark.svg   open-book mark embedded inline in header/footer and used for the favicon
  og-image.jpg    1200x630 navy JMC Academics social sharing image (Open Graph / Twitter)
  _redirects      redirect rules copied to dist/_redirects
  katex/          katex.min.css and fonts/*.woff2 (20 files)
```

Templates, CSS, JS, the logo mark, the OG image, KaTeX assets, and `_redirects` are embedded in the `jmc` binary. The full `assets/logo.svg` lockup is kept in the repository for external use and is not requested by the site itself. The templates are plain HTML with placeholders filled in by `jmc build`. There is no front-end build step and no runtime framework.

**Head metadata (20 December 2026):** every full page includes `<title>`, description, canonical URL, Open Graph tags (`og:site_name`, `og:type` = `article` on notes and `website` elsewhere, `og:locale`, `og:title`, `og:description`, `og:url`, `og:image` with width/height/alt), and Twitter card tags (`twitter:card = summary_large_image`, title, description, image, image alt). `og:image` and `twitter:image` use the absolute `/assets/og-image.jpg` URL built from `base_url`; the 48,620-byte JPEG is served from the site's own `assets/` folder, so no third-party request is introduced.

## 11. Design decisions (settled 19 December 2026)

| # | Decision | Settled answer |
| :-- | :-- | :-- |
| A | URLs and layout for `worked_examples` and `reference` | Use the notes layout and `/notes/<subject>/<topic>/<slug>/` URLs |
| B | What to do with `quiz` blocks in Phase 1 | Validate them but omit them from all built output until quizzes work end to end (M8) |
| C | Print solutions expanded or collapsed | Expanded in print via `beforeprint`/`afterprint`; without JavaScript they print in their native open/closed state |
| D | Dark mode toggle | No; follow `prefers-color-scheme` |
| E | Site name, logo, wordmark | Cream open-book mark beside the "JMC Academics" wordmark. The mark is embedded inline from `assets/logo-mark.svg` in the header and footer, and the favicon is an inline data-SVG in `base.html` (no extra request). The full square navy/cream lockup lives in `assets/logo.svg` |
| F | Language switcher | None; one language per site/page, set on `<html lang>` from front matter |
| G | Link preview metadata | Open Graph and Twitter `summary_large_image` tags on every page, with a local 1200x630 JPEG (`assets/og-image.jpg`) as the image. URLs derive from `base_url`, so the final domain is set at cutover |
