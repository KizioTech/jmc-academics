# JMC Markdown syntax

**Status: DRAFT v0.1.** Review and edit this file in Step 3 of START-HERE. It is the contract that MdLab, `jmc validate`, `jmc build`, and the website all follow. Anything not described here is not supported.

## 1. Files

| Kind | Name | Notes |
| :--- | :--- | :--- |
| Content file | `anything.md` | Notes, tutorials, worked examples, and so on. Starts with front matter |
| Quiz file | `anything.quiz.md` | `resource_type: quiz`. Contains only `quiz` blocks (and optional intro text) |
| Site page | `pages/*.md` | About, Privacy, and so on. Outside the library schema |

Encoding is UTF-8, line endings LF. Only files with `status: published` are built.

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
- There is no `version` field. Changes are detected by content hash.
- `related` (optional) lists the IDs of resources this one belongs with, for example a tutorial listing its note. Every listed ID must exist, and a resource cannot list itself.

## 3. Standard Markdown

CommonMark plus these GitHub-style extensions: tables, strikethrough, task lists, footnotes, autolinks. Heading IDs are generated automatically.

- No H1 (`#`) in the body; the title comes from front matter. Start at `##` and do not skip levels.
- Code blocks use fenced ``` with a language name.
- **Raw HTML is not allowed** in published content (validation error).

## 4. Mathematics

| Form | Syntax |
| :--- | :--- |
| Inline | `$ ... $` or `\( ... \)` |
| Display | `$$ ... $$` or `\[ ... \]` |

- Math inside code spans and fenced code is not treated as math.
- A dollar amount such as `$5` is not math. Use `\$` for a literal dollar sign when in doubt.
- Prefer widely supported LaTeX. The guaranteed subset is what the chosen engine supports (decided in Step 4); custom macros live in one shared file.

## 5. Callouts

Callouts are blockquotes whose first line is a tag. Existing in MdLab today: `NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`, `INFO`.

**Proposed new course blocks:** `DEFINITION`, `THEOREM`, `PROOF`, `EXAMPLE`, `QUESTION`, `SOLUTION`.

```markdown
> [!DEFINITION] The derivative
> For a function $f$, the derivative at $x$ is ...

> [!QUESTION]
> Differentiate $g(x) = 5x^2 + 7x$.

> [!SOLUTION]
> $g'(x) = 10x + 7$.
```

- An optional title may follow the tag on the same line.
- `SOLUTION` is collapsed by default (rendered as a toggle) so students attempt the question first. A `SOLUTION` should directly follow its `QUESTION`.
- Callout text may contain ordinary Markdown and math.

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

- Use `|` block scalars for text that contains LaTeX, so backslashes never need doubling.
- Question `id`s are unique within a file and stable: progress history depends on them.
- The note renderer does not typeset maths inside `quiz` blocks (they are code blocks to it). The quiz compiler renders the maths in `question`, `options`, and `explanation` itself.
- Public quizzes are practice tools, not secure exams: the answers ship to the browser.

## 7. Images and links

- Images are files in the content repository, referenced by relative path. **Alt text is required.**
- Every image path and internal link must exist, or the build fails.
- Do not link images from Supabase or any other host; copy them into the repository.

## 8. Open syntax decisions

Resolve each row in Step 3, then delete it.

| # | Decision | Proposed |
| :--- | :--- | :--- |
| 1 | Exact callout names | As listed in section 5. Add `REMARK`/`LEMMA` only if you use them |
| 2 | Callout title syntax | Title after the tag on the same line |
| 3 | Math delimiters accepted | All four forms (MdLab already extracts all four) |
| 4 | Allowed `resource_type` values | The eight in the schema |
| 5 | Allowed `academic_level` values | Free slug for now; agree a list |
| 6 | Quiz answer numbering | 1-based |
| 7 | Where images live | Next to the note, or `resources/images/` |
| 8 | Heading rules | No H1, no skipped levels |
| 9 | Raw HTML | Rejected |
| 10 | Video embeds | Not supported in v0.2; link only |
