# Build output

**Status: v0.3 (20 December 2026).** What `jmc build <content-folder> --out <dir> [--previous-manifest <manifest.json>] [--include-drafts]` produces. It is the implemented contract between the build tool, the web templates (`docs/web-design.md`), and, later, the offline packages. Anything not listed here is not part of Phase 1 output.

## 1. Rules

1. **Only `status: published` page-bearing resources are built.** Drafts and `reviewed` files never reach `dist/`. Every library file is validated, including drafts and non-page types. `--include-drafts` is a verification mode for CI and local checks: it renders draft and reviewed page-bearing resources as well, so their maths and page budgets are checked; it does not change front matter or publish anything.
2. **The build validates first.** If any library file is invalid, the build fails and writes nothing; an existing output folder is left untouched. If a build succeeds, it replaces the output folder completely, so stale files from earlier builds are removed.
3. **Deterministic.** The same input produces the same bytes; no timestamps are written. The manifest's `build` field is the short git commit of the content folder (`git -C <folder> rev-parse --short HEAD`), or `"local"` when git is unavailable.
4. **No network access during the build.** Node/npm packages are installed ahead of time (`npm ci`); the build runs local `node` only.
5. **No raw HTML from authors reaches the output.** The validator rejects author raw HTML, and the publishing renderer does not pass raw HTML through (`allow_raw_html: false`, escaping/sanitising it).
6. **Every resource URL derives from the `id`.** Moving a file does not change its URL.

## 2. Layout of `dist/`

```
dist/
├── index.html
├── library/index.html
├── search/index.html
├── 404.html
├── <slug>/index.html            one per pages/<slug>.md (e.g. about/index.html)
├── notes/<subject>/<topic>/<slug>/index.html
├── tutorials/<subject>/<topic>/<slug>/index.html
├── content/
│   ├── <id>.html                rendered fragment (no page chrome)
│   └── <id>.toc.json
├── assets/
│   ├── site.css
│   ├── site.js
│   ├── og-image.jpg            1200x630 social sharing image (Open Graph / Twitter)
│   ├── katex/
│   │   ├── katex.min.css
│   │   └── fonts/*.woff2        all 20 vendored KaTeX woff2 fonts
│   └── images/<path relative to the content root>
├── manifest.json
├── search-index.json
├── sitemap.xml
├── robots.txt
└── _redirects
```

The full pages are what students and search engines load. The `content/` fragments and JSON files are the same data in reusable form: Phase 3 offline packages and any later interactive layer can read them.

Static pages come from `pages/<slug>.md` in the content folder. `<slug>` must use lowercase letters, digits, and hyphens; reserved names are rejected: `library`, `search`, `notes`, `tutorials`, `content`, `assets`, `index`. Pages are outside the library validator; a leading `# Title` or front-matter `title:` supplies the page `<h1>` (and is removed from the body), otherwise the slug is humanised. Menu links for About (header) and About, Privacy, Terms, Contact (footer) are emitted only when the matching page exists, so no dead links are generated. All relative links to a built Markdown file (resource or static page) are rewritten to that page's URL, keeping any anchor; a link to a Markdown file with no built page (draft or unbuilt type), or to a missing file, fails the build.

## 3. Per-resource output

For each built resource with ID `subject.topic.slug`:

| Output | Path | Contents |
| :-- | :-- | :-- |
| Fragment | `content/<id>.html` | Sanitised HTML of the body: maths pre-rendered to KaTeX HTML + MathML, heading IDs kept (Comrak's anchor links removed), callouts as final markup, code/tables/images rewritten. No `<html>`, `<header>`, or footer. Quiz blocks are omitted. |
| Table of contents | `content/<id>.toc.json` | Pretty-printed JSON array of `{ "level": 2, "id": "the-idea", "text": "The idea" }` for `h2` and `h3` headings only |
| Page | `notes/.../index.html` or `tutorials/.../index.html` | Templates + fragment + TOC + metadata + related + previous/next; `<html lang>` from front matter; canonical URL from `base_url` + resource URL; Open Graph `article` and Twitter card metadata |

Which URL section and output applies:

| `resource_type` | Built? | URL section |
| :-- | :-- | :-- |
| `notes`, `worked_examples`, `reference` | Yes | `/notes/<subject>/<topic>/<slug>/` |
| `tutorial` | Yes | `/tutorials/<subject>/<topic>/<slug>/` |
| `quiz` | Validated, but no page, fragment, manifest entry, or search entry in Phase 1 | — |
| `past_paper`, `video`, `download` | Not built in Phase 1 | — |

Within a subject and topic, library order and previous/next navigation use: `order` ascending (missing `order` last), then `title`, then `id`. The home page's "Start here" list shows the first four resources in that order. Related resources are resolved by ID against built resources.

## 4. `manifest.json`

One entry per built resource, sorted by `id`. Optional fields (`academic_level`, `author`, `order`) are omitted when absent.

```json
{
  "schema_version": 1,
  "build": "0cc75c4",
  "resources": [
    {
      "id": "mathematics.calculus.introduction-to-differentiation",
      "title": "Introduction to Differentiation",
      "subject": "mathematics",
      "topic": "calculus",
      "resource_type": "notes",
      "academic_level": "undergraduate",
      "description": "What a derivative measures...",
      "tags": ["derivatives", "limits"],
      "language": "en",
      "author": { "name": "JMC Academics", "type": "editorial" },
      "order": 1,
      "related": [],
      "url": "/notes/mathematics/calculus/introduction-to-differentiation/",
      "fragment": "/content/mathematics.calculus.introduction-to-differentiation.html",
      "hash": "sha256-b9f00343aa45ac568d9172f7771dac9a6d376905b6f7571cb75bfa5e9c9802fd"
    }
  ]
}
```

- `hash` is `sha256-` plus the hex SHA-256 of the **rendered fragment** bytes (normalised to end with a single newline), so a renderer change that alters output is detected.
- `schema_version` is bumped when the shape changes.
- **Published ID check:** pass `--previous-manifest <manifest.json>` to compare against a previously published manifest. The build fails before writing anything if a published `id` from the previous manifest has disappeared or its `url` changed. Fetching the live manifest and supplying this flag is left to CI/deployment tooling; without the flag the check is skipped (appropriate before the first release).

## 5. `search-index.json`

```json
{
  "schema_version": 1,
  "entries": [
    {
      "id": "mathematics.calculus.introduction-to-differentiation",
      "url": "/notes/mathematics/calculus/introduction-to-differentiation/",
      "title": "Introduction to Differentiation",
      "description": "What a derivative measures...",
      "subject": "mathematics",
      "topic": "calculus",
      "type": "notes",
      "tags": ["derivatives", "limits"],
      "headings": ["The idea", "The power rule", "Check your understanding"]
    }
  ]
}
```

- Contains only title, description, subject, topic, type, tags, and heading texts (the same `h2`/`h3` entries as the TOC, in order). **No body text in Phase 1.**
- Entries are the same built resources as the manifest, in the same ID order.
- Target is under 100 KB raw for the whole library (not enforced by the build). Real content (32 resources): 26.13 KB raw / 4.05 KB gzip.

## 6. Images

- Every image referenced by a built page or static page is copied to `assets/images/<path relative to the content root>` (for example `assets/images/resources/images/cot.svg`) and its `<img src>` is rewritten to the `/assets/images/...` URL. Alt text is preserved; `width` and `height` are added where known, along with `loading="lazy" decoding="async"`.
- Raster images wider than `max_image_width` (default 1600 px) are resized down preserving aspect ratio. PNG/JPEG files over `image_budget_kb` (default 200 KB), or resized ones, are re-encoded (PNG: best compression, no filtering; JPEG: quality 82). An image still over the ceiling after processing fails the build.
- An SVG over `svg_budget_kb` (default 110 KB) fails the build with a message suggesting an embedded photo is the usual cause; SVG bytes are otherwise copied unchanged.
- Missing image files, missing/blank alt text, and external image URLs fail validation and/or the build before anything is written.

## 7. Other generated files

| File | Rule |
| :-- | :-- |
| `sitemap.xml` | Absolute `<loc>` entries built from `base_url` for `/`, `/library/`, `/search/`, every built static page, and every built resource page. Sorted and deduplicated. No 404 or fragments |
| `robots.txt` | `User-agent: *`, `Allow: /`, and `Sitemap: <base_url>/sitemap.xml` |
| `_redirects` | Copied from the embedded `assets/_redirects` source (which mirrors `docs/old-site-migration.md` section 5). Build validates every non-comment line as `<from> <to> [status]` with a leading-slash path and an allowed status (200/301/302/303/307/308/404) |
| `404.html` | Rendered from the template with site chrome, `Page not found`, a search form, and a Library link; hosts serve it for unknown paths |
| Head metadata | Every full page gets `og:site_name`, `og:type` (`article` for note pages, `website` otherwise), `og:locale`, `og:title`, `og:description`, `og:url` (canonical), `og:image` (absolute `assets/og-image.jpg`), image width/height/alt, and matching `twitter:card` (`summary_large_image`), title, description, and image tags |
| `assets/og-image.jpg` | Embedded 1200x630 JPEG (48,620 bytes) used as the social sharing image on every page |

## 8. Build settings

An optional `jmc.toml` in the content repo root overrides these defaults (`SiteConfig::default()`); unknown keys are rejected and `base_url` must not be empty. KB means 1024 bytes.

```toml
base_url = "https://example.org"     # test origin until the real domain is ready at cutover
site_name = "JMC Academics"
math_engine = "katex"                # or "mathjax"
page_budget_kb = 100                 # gzip, every HTML file
image_budget_kb = 200                # raw, after resizing/re-encoding
css_budget_kb = 30                   # gzip, assets/site.css
js_budget_kb = 30                    # gzip, assets/site.js
katex_css_budget_kb = 30             # gzip, assets/katex/katex.min.css
katex_font_budget_kb = 30            # raw, one KaTeX font file
katex_fonts_total_budget_kb = 300    # raw, all KaTeX font files
svg_budget_kb = 110                  # raw, one SVG
max_image_width = 1600               # raster images wider than this are resized
source_url = "https://github.com/KizioTech/jmc-academics"  # footer "Source code" link; empty hides it
```

- `math_engine` must be `katex` (default) or `mathjax`; `jmc-render` invokes local Node with packages installed from this repo's `package-lock.json`.
- The real content repo (`jmc-academic-content/jmc.toml`) currently sets the same values with placeholder `base_url = "https://example.org"`; the domain changes at cutover.
- Build failures print one `ERROR <message>` line per problem (validation errors include the file path and line where available), then `build failed with N error(s); nothing was written`, and exit 1. Usage errors exit 2. Success prints one summary line: `Built N resource(s), P page(s), I image(s) to <dir> (F files, KB)`.

## 9. Not produced in Phase 1

- PDFs (the browser prints the page; no PDF files are generated)
- Quiz JSON, quiz pages, or rendered quiz blocks (blocks are validated, then omitted)
- Offline packages, service worker, and package manifests
- Search text beyond title, tags, headings, and description
- Per-topic pages
- Any analytics or tracking file

## 10. Order of work in the build

1. Validate the whole content folder; load `jmc.toml` and the math engine; collect published page-bearing resources (sorted by ID) and `pages/*.md` (with `--include-drafts`, also draft and reviewed page-bearing resources).
2. Render each resource fragment and TOC, and each static page, with `RenderOptions::publishing()` plus the configured math engine. Record quiz/maths errors.
3. Rewrite links and images and write image assets in memory.
4. Build `manifest.json`, `search-index.json`, and apply `--previous-manifest` if supplied.
5. Build fragment/TOC files, home, library, search, 404, static and resource pages into memory.
6. Validate `_redirects`, build `sitemap.xml` and `robots.txt`, embed CSS/JS/OG image/KaTeX assets and fonts.
7. Enforce every budget; on any error return without touching the output directory.
8. Replace the output directory with the completed file set.
9. Determinism is checked by building twice and comparing outputs (`build_is_deterministic_and_cleans_stale_files`; fresh sample and real builds also matched byte for byte on 19 and 20 December 2026).

## 11. Verified build sizes (20 December 2026)

- `samples/content`: 1 resource, 5 pages, 0 images, 36 files, 443,640 bytes.
- `jmc-academic-content`: 32 files validated (all 32 published, including the split Trigonometry & Calculus book), 32 resources, 36 pages (home, library, search, 404, 32 notes), 158 images, 287 files, 68,437 KB. `--include-drafts` produces the same 287 files because no draft resources remain. Two fresh builds were byte-identical (tree hash `6686d968ac794768`).
- Largest page after the book split: `differentiation-hyperbolic-and-higher-order` at 81.40 KB gzip / 1,841.11 KB raw (limit 100 KB); next `review-exercise-answers` 79.68 KB gzip, `differentiation-techniques` 77.80 KB gzip. Every HTML page is under the 90 KB target.
- Internal link audit over the 36 built pages: 489 internal links and 11 same-page anchors, 0 missing pages, 0 missing anchors.
