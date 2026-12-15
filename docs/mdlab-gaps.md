# What MdLab lacks to support every JMC document

Based on the MdLab source (`src-tauri/src/render/`, comrak 0.36). "Every document" means the types in the blueprint: notes, tutorials, worked examples, quizzes, past papers, reference pages, plus site pages. Items marked *verify* are things I did not inspect.

MdLab already does well: GitHub-flavoured Markdown, math extraction (`$..$`, `$$..$$`, `\(..\)`, `\[..\]`, skipping code), six callout types, a table of contents, and a front matter display card.

## Gaps

| # | Gap | Today | Needed | Priority |
| :-- | :-- | :-- | :-- | :-- |
| 1 | **Typed front matter** | Flat key/value parser for a display card; a nested `author:` block leaks out as stray keys | Real YAML parse against `schemas/frontmatter.schema.json`, with clear errors | Must |
| 2 | **Course blocks** | `NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`, `INFO` only | `DEFINITION`, `THEOREM`, `PROOF`, `EXAMPLE`, `QUESTION`, `SOLUTION` with optional titles; question/solution as a toggle | Must |
| 3 | **Quiz blocks** | A `quiz` fence is just a code block | Parse the YAML, validate against `quiz.schema.json`, preview as the site will show it | Must |
| 4 | **Shared renderer** | Rendering code lives inside MdLab and depends on its `AppError` | Extract to `jmc-render` so MdLab and `jmc build` produce identical output (see `mdlab-extraction-plan.md`) | Must |
| 5 | **Raw HTML policy** | `unsafe_ = true`: raw HTML passes through | A setting: allowed while drafting, flagged or rejected for published content | Must |
| 6 | **Cross-file validation** | Single-document rendering | Workspace checks: unique IDs, missing images, broken internal links, quiz answers in range, run via `jmc validate` (*verify* how far MdLab's workspace support goes) | Should |
| 7 | **Math engine parity** | Math left as placeholders for the browser to typeset | Same engine and macros as the site; ideally flag expressions the site engine cannot render | Should |
| 8 | **Site preview** | MdLab's own preview styling | Preview with the site's CSS, plus a print/PDF preview using the print stylesheet | Should |
| 9 | **New-document templates** | Not known | Create a file per `resource_type` with front matter scaffolded, a generated slug, and a check that the `id` is unused | Should |
| 10 | **Image checks** | Not known | Require alt text, resolve relative paths, warn on large files | Should |
| 11 | **Authoring lint** | None | Warn on H1 in body, skipped heading levels, missing `description`, a `SOLUTION` with no `QUESTION` | Later |
| 12 | **Non-Markdown types** | Not applicable | `download` and `video` stay plain links in v0.2; define embeds only when needed | Later |

## Not gaps

Accounts, a database, the website UI, offline packaging, and contribution workflows are not MdLab's job. MdLab only authors and previews content.

## Still to verify

- Whether MdLab opens a whole repository as a workspace, or one file at a time.
- Print-to-PDF quality for long maths-heavy notes.
- Performance on a long note with many equations.
- Whether the Android target builds (not needed for authoring).

## Suggested order

Do 4 first (it makes everything else shared), then 1, 2, 5, and 3. Items 6 to 10 can follow once `jmc validate` exists (Step 6 of `START-HERE.md`).
