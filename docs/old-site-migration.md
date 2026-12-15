# Migrating from the old site

## 1. What the old site had (from the code)

| Old route | What it was | New plan |
| :--- | :--- | :--- |
| `/` | Home | New home page |
| `/library` | Notes library | Keep the URL |
| `/notes/:topic/:slug` (for example `/notes/calculus/hyperbolic-functions`) | A note | New URL `/notes/mathematics/:topic/:slug`; one wildcard redirect per topic |
| `/tutorials`, `/tutorials/:topic/:slug` | Tutorials | Keep `/tutorials`; individual tutorials move under `/tutorials/mathematics/:topic/:slug` with the same kind of redirect |
| `/quiz/:quizId` | A quiz page | Redirect to the tutorial or topic that contains it, or to `/library`, until quizzes return in Phase 2 |
| `/courses`, `/courses/:slug` | Courses (unfinished) | Decide in Step 11: drop, or keep as plain pages |
| `/jmcplus` | JMC+ page | Decide in Step 11 |
| `/about`, `/contact`, `/privacy`, `/terms` | Static pages | Markdown files in `pages/` |
| `/auth`, `/dashboard` | Accounts, student dashboard (placeholder) | Remove; redirect to home |
| `/admin/*` | Admin and editors | Remove; redirect to home |

Your old URLs use the topic (`algebra`, `calculus`, `discrete`, `trigonometry`) as the first path part. In the new scheme that part is the *topic*, under a `mathematics` subject, so the pages get a slightly longer, future-proof URL. Only four wildcard redirects per content type are needed, one per topic, and every old link keeps working. Set each note's `id` so that its last part equals the old slug: `mathematics.calculus.hyperbolic-functions` for `/notes/calculus/hyperbolic-functions`. (The alternative is to keep the old URLs exactly and build them from `topic` and `slug` alone. That needs no redirects, but it gives up the subject level in URLs.)

## 2. Inventory first

Make `migration-inventory.csv` with one row per old note and tutorial:

```
old_url, title, subject, topic, new_id, resource_type, status, math_ok, images_ok, compared, notes
```

Fill `old_url` and `title` for everything. Compare your row count with the count from Step 0. Every row ends as **migrated**, **merged**, or **dropped**; none stays blank.

## 3. Per-note checklist

1. Copy the file into the content repo under `content/<subject>/<topic>/`.
2. Add front matter (see `markdown-syntax.md`). Set `id` with the old slug as its last part, and `status: published` only when ready.
3. Remove any H1 from the body; use `##` and below.
4. Convert old special syntax to the new callouts (old Definition/Theorem/Example boxes, and the old `:::question` / `:::solution` toggles used by tutorials).
5. Fix images and links (section 4).
6. Run `jmc validate` and fix every error.
7. Open the built page next to the old page. Check headings, maths, callouts, images, and the PDF export. Tick `compared`.

Work in **batches of about 10**. Commit after each batch.

## 4. Find the problems with a quick search

Run these in the content folder:

```
grep -rn "supabase.co" .            # images or files still pointing at Supabase
grep -rn "<[a-zA-Z]" . | head -50   # raw HTML that will be rejected
grep -rn "^# " .                    # H1 headings in bodies
grep -rn ":::" .                    # old question/solution toggle blocks
```

Images referenced by a Supabase URL must be downloaded into the repository and referenced by a relative path. Resize and compress large images before committing them: the old site shipped about 40 MB of unoptimised assets, which was a main cause of its slowness.

## 5. Redirects

Static hosts such as Cloudflare Pages and Netlify read a `_redirects` file placed in the published folder (check your host's documentation for the exact syntax). Example:

```
/notes/algebra/*          /notes/mathematics/algebra/:splat          301
/notes/calculus/*         /notes/mathematics/calculus/:splat         301
/notes/discrete/*         /notes/mathematics/discrete/:splat         301
/notes/trigonometry/*     /notes/mathematics/trigonometry/:splat     301
/tutorials/algebra/*      /tutorials/mathematics/algebra/:splat      301
/tutorials/calculus/*     /tutorials/mathematics/calculus/:splat     301
/tutorials/discrete/*     /tutorials/mathematics/discrete/:splat     301
/tutorials/trigonometry/* /tutorials/mathematics/trigonometry/:splat 301
/auth        /   301
/dashboard   /   301
/admin/*     /   301
/quiz/*      /library   302
/courses     /library   302
/courses/*   /library   302
```

Your current `public/_redirects` file already exists; read it first and keep any rules you still need.

## 6. Cutover checklist

- [ ] Every inventory row is migrated, merged, or dropped, and compared against the old page.
- [ ] Old and new sites ran in parallel; you spot-checked maths, images, search, and PDF export, including on a phone.
- [ ] `_redirects` is in place and tested.
- [ ] The real domain points at the new site and HTTPS works.
- [ ] You watched for broken links for a while after the switch.
- [ ] Final Supabase backup stored safely, then the project is shut down.

## 7. File-level notes

The new content repository is built fresh. You copy in only the files you want, so the old folder structure does not matter. Two things still apply to individual files.

**Images**

- When you copy a note into the new repository, copy the images it uses too, and make sure the Markdown paths point to them. `jmc validate` fails on any missing image.
- If you want clean names (lowercase, hyphens, no spaces, `.jpg` instead of `.jfif`), rename each image when you copy it and update the reference in that note at the same time. `grep` finds every reference.
- Compress large images before committing them. An SVG that is megabytes in size usually has a photo embedded inside it.
- `sitemap.xml` and `robots.txt` are generated by `jmc build`, not kept by hand.
- The single old quiz (`transcendental-functions-tutorial1-quiz.json`) is converted once, by script, to `quiz` blocks inside the matching tutorial.

**PDFs: check your rights before copying any of them**

Some of your old PDFs look like commercial textbooks or material from other sources: the Stewart and Larson calculus books, the McMullen workbook (its file name says it came from libgen), the OpenStax statistics book, and university exam papers. I am not a lawyer, but publishing copyrighted textbooks in a public repository and on a public site can lead to takedown notices and can put your GitHub account and domain at risk. Decide each PDF you consider copying with this rule:

- **Your own material** (your lecture notes and tutorials): convert to Markdown, or generate the PDF from the Markdown.
- **Openly licensed material** (OpenStax is normally CC BY; check the licence and give attribution): host it, ideally by linking to the original source rather than copying.
- **Commercial textbooks and workbooks**: do not copy them. List them as recommended reading with title, author, and edition, and link to a legitimate source.
- **Exam papers and other people's lecture slides**: host them only if you have permission.

Record each PDF in the inventory with one of those four outcomes.
