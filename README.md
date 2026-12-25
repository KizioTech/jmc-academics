# JMC Academics

Everything needed to build and run the JMC Academics site. Open **START-HERE.md** first.

| Path | What it is |
| :--- | :--- |
| `START-HERE.md` | Step-by-step guide from Step 0 (back up) to Step 12 (retire Supabase) |
| `docs/blueprint/` | The full blueprint, revision 3 (your document, unchanged) |
| `docs/decisions.md` | Decisions made, evidence, and decisions still open |
| `docs/markdown-syntax.md` | Syntax contract v0.2 for notes, front matter, callouts, quiz blocks, images, and links |
| `docs/build-output.md` | Implemented `jmc build` output contract, settings, manifests, and budgets |
| `docs/web-design.md` | Implemented templates, layout, themes, search, print, accessibility, and performance |
| `docs/acceptance-checks.md` | Acceptance checklist with evidence and still-open manual or deployment checks |
| `docs/mdlab-extraction-plan.md` | How to move MdLab's renderer into a shared crate safely |
| `docs/mdlab-gaps.md` | Short list of what MdLab still lacks to author every document type |
| `docs/old-site-migration.md` | Old routes, URL plan, redirects, per-note migration checklist |
| `schemas/` | JSON Schemas for front matter and quiz questions (v0.2) |
| `samples/content/` | Two valid sample files |
| `samples/invalid/` | Eight files, seven of which must fail validation (`duplicate-id-a.md` is valid alone; the duplicate is reported on `duplicate-id-b.md`) |
| `samples/check_samples.py` | Reference checker in Python (needs `pyyaml` and `jsonschema`) |
| `crates/` | Shared Rust crates: `jmc-models`, `jmc-render`, `jmc-validate` |
| `tools/jmc-cli/` | `jmc validate` and `jmc build` command-line tool |
| `templates/`, `assets/` | Plain HTML page templates, one stylesheet, one script, and local KaTeX files |
| `package.json`, `package-lock.json` | Build-time Node packages (`katex`, `mathjax-full`) installed with `npm ci` |
| `.github/workflows/validate.yml` | GitHub Actions workflow: installs Node packages, tests the workspace, checks valid/invalid samples, and builds a sample site twice (the duplicate `ci/validate.yml` was removed on 20 December 2026) |

**Content repository CI:** `jmc-academic-content/.github/workflows/validate.yml` runs on push and pull requests: it checks out both repositories, installs Node packages, builds release `jmc`, then runs `jmc validate .`, `jmc build . --out dist`, and `jmc build . --out dist-drafts --include-drafts`.

**Status (20 December 2026).** The Phase 1 static build is implemented: `jmc validate` checks real content against schemas and content rules; `jmc build` validates, renders Markdown and maths at build time, rewrites links and images, applies the page/asset budgets, and writes full pre-rendered pages plus fragments, manifests, search index, sitemap, robots, redirects, and social metadata. `jmc build --include-drafts` renders drafts too for CI maths/budget checks. The published Trigonometry & Calculus book now has 24 pages (32 content files, all published), with its five oversized chapters split so every page is under 90 KB gzip. MdLab consumes the same `jmc-render` crate through a sibling path dependency. The site uses a navy-and-cream JMC Academics identity (open-book mark, serif display headings, blue accents, card-based home/library/note pages, Open Graph/Twitter image) while staying within Phase 1: no quizzes, bookmarks, progress, accounts, or offline UI. `docs/acceptance-checks.md` records what is verified and what remains manual or pending: live-app preview parity, link-preview check after the real domain is set, test deployment, migration/cutover, screen-reader and physical low-end device checks. Both GitHub Actions `validate` workflows are pushed and passing.

## Brand assets

- `assets/logo.svg` - full square JMC Academics lockup (navy background, cream monogram and wordmark).
- `assets/logo-mark.svg` - compact open-book mark used in the site header, footer, and favicon (embedded inline at build time, so no extra request).
- `assets/og-image.jpg` - 1200x630 navy/cream social sharing image wired to `og:image` and `twitter:image` on every page (48,620 bytes, embedded in `jmc`).

## Previewing the site locally

`target/release/jmc` (`target\release\jmc.exe` on Windows) is a **command-line tool, not a windowed app**. Use the preview launcher instead:

**Linux / macOS:**

- Run `./preview.sh` in this folder. It validates/builds `../jmc-academic-content` into `dist/`, starts a local HTTP server, and opens `http://127.0.0.1:4173/` in your browser. Keep the terminal open while previewing; press `Ctrl+C` to stop.
- Preview the sample content instead: `./preview.sh --content samples/content --port 4174`.
- Start the server without opening a browser: add `--no-open`.

**Windows:**

- **Double-click `preview.cmd`** in this folder, or run `.\preview.cmd` in PowerShell. It validates/builds `..\jmc-academic-content` into `dist\`, starts a local HTTP server, and opens `http://127.0.0.1:4173/` in your browser. Keep the window open while previewing; press `Ctrl+C` to stop.
- Preview the sample content instead: `.\preview.cmd -Content samples\content -Port 4174`.
- If you only want the server without opening a browser, add `-NoOpen`.

The build needs the local Node packages in `node_modules/` (both launchers run `npm ci` if they are missing). Do not open `dist/index.html` directly from disk: the site uses root-relative URLs and needs a local server, which the preview launcher (or `npm run preview`) provides.

To run `jmc` manually from Linux / macOS (in this folder):

```bash
./target/release/jmc validate ../jmc-academic-content
./target/release/jmc build ../jmc-academic-content --out dist
./target/release/jmc build ../jmc-academic-content --out dist-drafts --include-drafts
./target/release/jmc --help
```

To run `jmc.exe` manually from PowerShell (in this folder):

```powershell
.\target\release\jmc.exe validate ..\jmc-academic-content
.\target\release\jmc.exe build ..\jmc-academic-content --out dist
.\target\release\jmc.exe build ..\jmc-academic-content --out dist-drafts --include-drafts
.\target\release\jmc.exe --help
```
