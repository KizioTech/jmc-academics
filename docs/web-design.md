# Web design: minimal

**Status: v0.2 (19 December 2026).** The implemented spec for Step 9 of `START-HERE.md`. It uses **full pre-rendered pages** (open item 6, decided 19 December 2026): plain HTML templates, one CSS file, one small JS file, and no front-end build step. Design decisions A–F are settled in section 11.

The goal is a site that does one job: let a student read, find, and print mathematics, quickly, on a cheap phone, at 3 a.m.

## 1. Principles

1. **Reading first.** One column of text. Nothing competes with the maths.
2. **Plain HTML works.** Reading, navigation, and printing need no JavaScript. Search and the PDF button are enhancements.
3. **No third-party requests.** No CDN, no web fonts, no analytics, no embeds. Every file comes from the site itself. This is what makes later offline use possible.
4. **Light, fast, boring.** One CSS file, one small JS file, system fonts, almost no images in the chrome.
5. **Nothing half-finished is shown.** No empty pages, no dead menu items, no "coming soon" (blueprint 19.11).
6. **Do not copy the old UI.** Start from content, not from the previous look.

## 2. Pages

| Page | URL | Source | Notes |
| :-- | :-- | :-- | :-- |
| Home | `/` | template | Name, one sentence, search box, link to Library, first four resources in library order ("Start here") |
| Library | `/library/` | generated from manifest | Subjects, then topics, then resources in `order` |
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

Single column, centred (notes gain a right-hand TOC column at wide widths).

| Element | Rule |
| :--- | :--- |
| Reading width | Container width `min(100% - 2rem, 70ch)`, centred. At `1000px` and wider a note uses a grid inside `min(100% - 2rem, 86rem)`: content max `70ch` plus a `15rem` TOC column |
| Header | Site name on the left; links to Library, Search, and About (About only when `pages/about.md` exists); a search form labelled "Site search" on the right. Wraps onto more lines on narrow screens; no hamburger menu |
| Footer | Links to About, Privacy, Terms, and Contact only when the matching page exists; link to the source repository (`source_url`); copyright and "content licence: decision pending" line |
| Table of contents | At the top of a note, collapsed inside `<details>` (summary "On this page") on phones; in the sticky `15rem` side column at `1000px` and wider, where `site.js` opens it by default. Native toggle always works; without JavaScript it starts closed |
| Breadcrumb | `Library / Subject / Topic` above the title (Library is the link) |
| Spacing | One scale: `0.25, 0.5, 1, 1.5, 2, 3` rem |

There are no cards, hero images, carousels, sliders, or animations. There is no JavaScript menu.

## 4. Note page template

Top to bottom:

1. Skip link ("Skip to content", focuses `<main id="main" tabindex="-1">`)
2. Header
3. Breadcrumb
4. `<h1>` from the front matter title
5. Meta line: resource type, academic level (if set), author name
6. **Download PDF** button (`hidden` attribute; `site.js` reveals it and wires `window.print()`)
7. Table of contents (in `<aside class="note-aside" aria-label="On this page">`; the side column at wide widths)
8. Body (the rendered fragment inside `.prose`)
9. Related resources (from `related`), if any
10. Previous / next in the same subject and topic, from library order
11. Footer

The body never contains an H1 (syntax rule), so the template's `<h1>` is the only one on the page.

## 5. Visual style

**Type**

- System fonts only: `system-ui, -apple-system, "Segoe UI", Roboto, sans-serif` for text; `ui-monospace, Menlo, Consolas, monospace` for code. Maths uses KaTeX's own fonts, hosted locally.
- Base size `1.125rem` (18px) on phones, `1.0625rem` on screens at least `1000px`; line height `1.6`; headings line height `1.25`.
- Scale (ratio about 1.25): body, `h3` 1.25x, `h2` 1.56x, `h1` 1.95x.

**Colour.** Two themes selected by `prefers-color-scheme`; no toggle in Phase 1. Defined once as CSS custom properties.

| Token | Light | Dark |
| :-- | :-- | :-- |
| `--bg` | `#ffffff` | `#111418` |
| `--text` | `#1a1a1a` | `#e6e6e6` |
| `--muted` | `#555555` | `#a0a8b0` |
| `--border` | `#d9d9d9` | `#2c3238` |
| `--accent` (links, focus) | `#1d4ed8` | `#8ab4ff` |
| `--surface` (code, callout fill) | `#f5f6f8` | `#1a1f25` |

Verified 19 December 2026 against **WCAG AA** (4.5:1 for text) for every text/background pairing in both themes: minimum light ratio 4.64:1, minimum dark ratio 6.89:1. **Links** are underlined. **Focus** is a 3px solid accent outline with 2px offset via `:focus-visible`, never removed on interactive elements.

## 6. Components

### 6.1 Callouts

A callout is a box with a **text label** and a coloured left border. Colour is never the only signal.

| Callout | Label | Border hue | Behaviour |
| :-- | :-- | :-- | :-- |
| `DEFINITION` | Definition | blue | Always open |
| `THEOREM` | Theorem | purple | Always open |
| `PROOF` | Proof | grey | Always open; ends with a small square mark |
| `EXAMPLE` | Example | green | Always open |
| `QUESTION` | Question | amber | Always open |
| `SOLUTION` | Solution | grey | Collapsed `<details>` when directly after `QUESTION`; summary text "Show solution". Otherwise open |
| `NOTE` `TIP` `INFO` | Note / Tip / Info | blue | Always open |
| `IMPORTANT` `WARNING` `CAUTION` | Important / Warning / Caution | amber or red | Always open |

Titles after the tag appear next to the label. The `QUESTION` and `SOLUTION` pair uses native `<details>` and needs no JavaScript.

### 6.2 Maths

- Rendered at build time by KaTeX (0.19 via local Node; MathJax is an available fallback engine). Each expression carries KaTeX's visual HTML (`aria-hidden="true"`) plus MathML with a TeX annotation for screen readers.
- Inline maths never breaks the line height.
- Display equations are wrapped in `.katex-display` with `overflow-x: auto; overflow-y: hidden`, so long equations scroll inside their own box on narrow screens; the page itself never scrolls sideways. Each `.katex-display` receives a static `tabindex="0"` at build time and a visible `:focus-visible` outline, so keyboard users can focus and sideways-scroll long equations without JavaScript. There is no JavaScript scroll-region scan.
- KaTeX CSS and fonts are served from the site (`/assets/katex/katex.min.css`, `/assets/katex/fonts/`). The build ships all 20 woff2 fonts; a page downloads only the fonts its rendered maths needs.

### 6.3 Code, tables, images

- Code blocks: monospace, `--surface` background, horizontal scroll, no syntax-highlighting scripts (highlight at build time later, if wanted).
- Tables: wrapped at build time in `<div class="table-scroll" tabindex="0">` with `overflow-x: auto` and a visible `:focus-visible` outline, so wide tables scroll in their own box and can be scrolled by keyboard without JavaScript. Header row bold; no zebra stripes needed.
- Images: `max-width: 100%`, `height: auto`; the build rewrites local images to `/assets/images/...` and adds explicit `width` and `height` where known, plus `loading="lazy" decoding="async"`. Alt text is required by the validator.

### 6.4 Buttons

Button controls are **Download PDF** and the search submit buttons; "Browse the library" is a link styled like a button. All use the bordered `.button` style with `min-height: 44px`.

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

- Hides the skip link, header, footer, TOC, breadcrumb, actions/print button, related list, previous/next, search form/status/results, and `<noscript>`.
- Sets `@page { margin: 2cm }`, black text on white, and body `11pt`; `.note-layout`/`.container` become full-width blocks.
- Prints a small `.print-only` line (`<resource type> · <canonical URL>`) above the title on note pages, alongside the title, meta line, and body.
- Avoids page breaks inside `.katex-display`, `.callout`, `pre`, `table`, `figure`, `img`, `blockquote`, and `tr`; keeps headings with the following content (`break-after: avoid`); keeps orphans/widows at 3.
- Makes `.katex-display`, `pre`, `table`, and `.table-scroll` overflow visible in print.
- Shows link addresses for external links only (`a[href^="http"]::after`), not internal ones.
- **Solutions:** expanded in the printout (a PDF of a note is a reference copy). `site.js` listens for `beforeprint` and opens every closed `<details>`, remembering which ones it opened, then closes those same ones on `afterprint`. Already-open details stay open. Without JavaScript, solutions print in their on-screen state (collapsed).

**Verified 19 December 2026:** `window.print` called once via stub; solutions closed→opened on `beforeprint`→restored on `afterprint`; sample PDF 2 pages / 50,842 bytes; real `trigonometric-functions` PDF 29 pages / 353,266 bytes, with title, canonical URL, and selectable text preserved. One real aligned display equation measured 11px wider than the print content box (`scrollWidth 639` vs `628`) but is visually unclipped in the rasterised PDF page.

**Known risk:** printing from an Android WebView may not work and has not been tested on a real device yet. The fallback is build-generated PDFs (roadmap M9).

## 9. Accessibility, performance, and device targets

**Accessibility (aim for WCAG 2.2 AA)**

- Semantic landmarks: `header`, `nav`, `main`, `footer`, with distinct labels where needed (main nav "Main", site search "Site search", page search "Library search", TOC, breadcrumb, pager, footer). One `h1` per page. No skipped heading levels in content.
- Skip link first in the tab order; it targets `<main id="main" tabindex="-1">`.
- All interactive elements usable by keyboard with visible focus. Global `:focus-visible` outline is 3px solid `--accent` with 2px offset; `.katex-display` and `.table-scroll` carry static `tabindex="0"` and their own visible focus outline, with no JavaScript scroll-region scanning. Touch targets are at least 44px.
- Maths includes MathML output so screen readers can read it. *(Manual screen-reader spot-check still pending.)*
- Language set on `<html lang>` from front matter for notes/tutorials (templates use `en`).
- Respect `prefers-reduced-motion`; there are no animations to disable.
- Zoom to 200% without losing content or needing sideways scrolling (checked at the equivalent 640 CSS px viewport across all 12 real pages).
- Performance: under `@media screen`, `.prose > *` uses `content-visibility: auto; contain-intrinsic-size: auto 5rem` to skip off-screen note blocks; print overrides this to `content-visibility: visible`. On `trigonometric-functions` this measured CLS 0.0414 (one initial shift, none while scrolling), with deep anchors and late display-equation focus working.

**Performance budget (settled 19 December 2026, open item 10)**

| Item | Limit | Measured on real content (19 Dec 2026) |
| :-- | :-- | :-- |
| HTML of a note, gzip | 100 KB | Largest 63.18 KB gz (`trigonometric-functions`, 1,379.0 KB raw); next 54.79 KB (`counting-techniques`), 28.81 KB (`exponential-and-logarithmic-functions`) |
| Site CSS, gzip | 30 KB | 3.73 KB gz (14.77 KB raw) |
| Site JS, gzip | 30 KB | 2.17 KB gz (7.09 KB raw) |
| KaTeX CSS, gzip | 30 KB | 3.54 KB gz (24.21 KB raw) |
| Any single image, raw | 200 KB | Largest 193.54 KB (`permutations.png`, 198,190 bytes after processing) |
| Single SVG, raw | 110 KB | Largest 101.25 KB (`complementstreetmap2.svg`, 103,675 bytes) |
| One KaTeX font, raw | 30 KB | Largest 27.42 KB (`KaTeX_AMS-Regular.woff2`, 28,076 bytes) |
| All KaTeX fonts, raw total | 300 KB | 253.70 KB (259,792 bytes, 20 woff2 files) |
| Third-party requests | 0 | 0 external requests in the browser network audit (69 requests / 13 page loads) |

Search index target (not enforced by the build): under 100 KB raw; real content measures 7.78 KB raw / 1.65 KB gzip. `jmc build` fails when any page, stylesheet, script, KaTeX file, image, or SVG exceeds its enforced budget. HTML/CSS/JS/KaTeX CSS are measured gzip-compressed; images, SVGs, and fonts are measured raw.

**Lighthouse mobile (fresh final build, 19 December 2026):** home 99/100/100/100, library 100/100/100/100, `trigonometric-functions` 92/100/100/100, `counting-techniques` 92/100/100/100 (performance/accessibility/best-practices/SEO). FCP/LCP 0.8–1.3s, CLS 0–0.046, 8–116 KiB transferred. Performance varies between runs (one earlier counting run scored 89).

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
  _redirects      redirect rules copied to dist/_redirects
  katex/          katex.min.css and fonts/*.woff2 (20 files)
```

Templates, CSS, JS, KaTeX assets, and `_redirects` are embedded in the `jmc` binary. The templates are plain HTML with placeholders filled in by `jmc build`. There is no front-end build step and no runtime framework.

## 11. Design decisions (settled 19 December 2026)

| # | Decision | Settled answer |
| :-- | :-- | :-- |
| A | URLs and layout for `worked_examples` and `reference` | Use the notes layout and `/notes/<subject>/<topic>/<slug>/` URLs |
| B | What to do with `quiz` blocks in Phase 1 | Validate them but omit them from all built output until quizzes work end to end (M8) |
| C | Print solutions expanded or collapsed | Expanded in print via `beforeprint`/`afterprint`; without JavaScript they print in their native open/closed state |
| D | Dark mode toggle | No; follow `prefers-color-scheme` |
| E | Site name, logo, wordmark | Text only: "JMC Academics"; no logo. The favicon is an inline data-SVG in `base.html` (no extra request) |
| F | Language switcher | None; one language per site/page, set on `<html lang>` from front matter |
