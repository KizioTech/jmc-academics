# JMC Markdown syntax

**Status: v0.2 (18 December 2026).** This is the contract that MdLab, `jmc validate`, `jmc build`, and the website all follow. Anything not described here is not supported.

## 1. Files

| Kind | Name | Notes |
| :--- | :--- | :--- |
| Content file | `anything.md` | Notes, tutorials, worked examples, and so on. Starts with front matter |
| Quiz file | `anything.quiz.md` | `resource_type: quiz`. Contains only `quiz` blocks (and optional intro text) |
| Site page | `pages/*.md` | About, Privacy, Terms, Contact. Outside the library schema |

Encoding is UTF-8, line endings LF. Only files with `status: published` are built. Every content Markdown file is validated, including drafts; site pages in `pages/` are excluded from library validation.

## 2. Front matter

Every content file begins with a YAML block between two `---` lines. The fields and allowed values are defined by `schemas/frontmatter.schema.json`. Unknown fields are errors.

```yaml
---
id: mathematics.calculus.introduction-to-differentiation
title: Introduction to Differentiation
subject: mathematics
topic: calculus
resource_type: notes
academic_level: undergraduate
author:
  name: JMC Academics
  type: editorial
status: published
language: en
tags: [derivatives, limits]
description: What a derivative measures, how to compute simple ones, and why it matters.
order: 1
---
```

Rules:

- `id` has exactly three parts, `subject.topic.slug`, using lowercase letters, digits, and hyphens. The first two parts must equal `subject` and `topic`.
- `id` is unique and **never changes once published.** The public URL is built from it: `/notes/<subject>/<topic>/<slug>` for notes, `/tutorials/<subject>/<topic>/<slug>` for tutorials.
- `resource_type` is one of the eight values in the schema: `notes`, `worked_examples`, `tutorial`, `quiz`, `past_paper`, `reference`, `video`, `download`. In Phase 1, `worked_examples` and `reference` use the `/notes/` layout and URL; `quiz`, `past_paper`, `video`, and `download` are not built as pages.
- `academic_level` is optional and is any lowercase slug (for example `undergraduate`). A fixed list is not required yet.
- `status` is `draft`, `reviewed`, or `published`.
- There is no `version` field. Changes are detected by content hash.
- `order` (optional, non-negative integer) controls position within a topic and previous/next navigation.
- `related` (optional) lists the IDs of resources this one belongs with, for example a tutorial listing its note. Every listed ID must exist, and a resource cannot list itself.

## 3. Standard Markdown

CommonMark plus these GitHub-style extensions: tables, strikethrough, task lists, footnotes, autolinks. Heading IDs are generated automatically.

- No H1 (`#`) in the body; the title comes from front matter. Start at `##` and do not skip levels (for example `##` then `####` is an error).
- Code blocks use fenced ``` with a language name. Indented code blocks and fenced blocks without a language name are validation errors.
- **Raw HTML is not allowed** in content, including HTML comments. It is a validation error. The publishing renderer also rejects it and the output is sanitised.
- Validation and build errors name the file and line and stop the build before any output is written.

## 4. Mathematics

| Form | Syntax |
| :--- | :--- |
| Inline | `$ ... $` or `\( ... \)` |
| Display | `$$ ... $$` or `\[ ... \]` |

- Math is rendered to finished HTML at build time with **KaTeX** (0.19), including MathML for screen readers. LaTeX must be supported by that engine.
- Math inside code spans and fenced code is not treated as math.
- A dollar amount such as `$5` is not math. Use `\$` for a literal dollar sign when in doubt.
- Display equations scroll horizontally inside their own box on narrow screens.

## 5. Callouts

Callouts are blockquotes whose first line is a tag, `[!TAG]`. The supported names are exactly:

| Tags | Labels | Behaviour |
| :--- | :--- | :--- |
| `NOTE`, `TIP`, `INFO` | Note, Tip, Info | Always open |
| `IMPORTANT`, `WARNING`, `CAUTION` | Important, Warning, Caution | Always open |
| `DEFINITION`, `THEOREM`, `PROOF`, `EXAMPLE`, `QUESTION` | Definition, Theorem, Proof, Example, Question | Always open |
| `SOLUTION` | Solution | Collapsed as a toggle when it directly follows `QUESTION`; otherwise open |

`REMARK` and `LEMMA` are not supported yet.

```markdown
> [!DEFINITION] The derivative
> For a function $f$, the derivative at $x$ is ...

> [!QUESTION]
> Differentiate $g(x) = 5x^2 + 7x$.

> [!SOLUTION]
> $g'(x) = 10x + 7$.
```

- An optional title may follow the tag on the same line.
- `SOLUTION` is collapsed by default when it follows a `QUESTION`; students open it without needing JavaScript. A `SOLUTION` should directly follow its `QUESTION`.
- Callout text and titles may contain ordinary Markdown and math.

## 6. Quizzes

A quiz question is a fenced block with the language `quiz` and a YAML body, one question per block. It can sit inside a note or in a `.quiz.md` file. Rules are in `schemas/quiz.schema.json`.

````markdown
```quiz
id: diff-power-rule-1
type: single-choice
question: |
  What is $\frac{d}{dx}x^2$?
options:
  - $x$
  - $2x$
  - $x^2$
answer: 2
explanation: |
  Power rule: $\frac{d}{dx}x^n = nx^{n-1}$.
```
````

| Type | Required fields | `answer` |
| :--- | :--- | :--- |
| `single-choice` | `options` | 1-based option number |
| `multiple-select` | `options` | list of 1-based option numbers |
| `true-false` | none | `true` or `false` |
| `numeric` | none | a number; optional `tolerance` (`absolute` and/or `relative`) and `unit` |
| `short-text` | `accepted` (list) | not used |
| `matching` | `pairs` (list of `left`/`right`) | not used |

- Answers that point at options are **1-based**: `answer: 2` is the second option. The validator checks the range.
- Use `|` block scalars for text that contains LaTeX, so backslashes never need doubling.
- Question `id`s are unique within a file and stable: progress history depends on them.
- The note renderer does not typeset maths inside `quiz` blocks (they are code blocks to it). The quiz compiler renders the maths in `question`, `options`, and `explanation` itself.
- Every quiz block is validated, but **Phase 1 builds omit quiz blocks from all output** until the quiz feature exists (Phase 2).
- Public quizzes are practice tools, not secure exams: the answers ship to the browser.

## 7. Images and links

- Images are files in the content repository, referenced by relative path. **Alt text is required.**
- Images may live next to the note or under `resources/images/`; any folder inside the content repository works.
- Every local image path and internal link must exist, or validation and the build fail.
- Do not link images from Supabase or any other host; copy them into the repository. External **images** are rejection errors; external **links** in body text are allowed.
- Raster images wider than 1600 px are resized and re-encoded at build time. A single image may be at most 200 KB and an SVG at most 110 KB (raised from 100 KB for a real 101.25 KB diagram); above that the build fails and suggests replacing the file.
- Video embeds are not supported in v0.2; link to videos instead.

## 8. Changes from v0.1

- Resolved all open syntax decisions: callout names and optional title syntax, all four math delimiters with KaTeX as the engine, the eight `resource_type` values, free-slug `academic_level`, 1-based quiz answers, image locations, heading rules, raw HTML rejection, and no video embeds.
- Recorded the decisions and evidence in `docs/decisions.md`.
