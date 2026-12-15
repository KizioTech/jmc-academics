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

## Proposed in this pack (confirm or change in Steps 2 to 3)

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

## Open

| # | Question | Decide in |
| :--- | :--- | :--- |
| 1 | Math engine: KaTeX or MathJax (evidence from your real notes) | Step 4 |
| 2 | How KaTeX runs at build time: a Rust binding or a Node step. Verify it builds for your targets before relying on it | Step 8 |
| 3 | Exact names of the course blocks and the quiz block fields | Step 3 |
| 4 | Allowed values for `academic_level` and `resource_type` | Step 3 |
| 5 | Does `jmc-render` live inside `jmc-academics` or in its own repo | Step 7 |
| 6 | Full pre-rendered HTML pages, or fragments loaded by a single-page app. **Recommended: full pre-rendered pages** (about 18 pages today, search engines and slow phones read them directly, the service worker can cache them later). If accepted, Step 8 also writes the full pages, `sitemap.xml`, and `robots.txt`, and Step 9 becomes plain templates plus one small JS file instead of a React app. React can return in Phase 2 for quizzes | Step 8 |
| 7 | What happens to the old **Courses** (`/courses/:slug`) and **JMC+** pages: drop, keep as plain pages, or model later | Step 11 |
| 8 | Raw HTML policy details (reject vs strip) | Step 7 |
| 9 | Which PDFs you have the right to host (see `old-site-migration.md`, section 7), and where non-convertible files and large images live outside git | Step 11 |
| 10 | Numeric page-weight budget | after Step 9 |
| 11 | Hosting provider | Step 10 |
| 12 | Licence for JMC and community content | before Phase 5 |
| 13 | Editorial review roles | before Phase 5 |

Record each answer here with a date and a one-line reason, so future you does not have to rediscover it.
