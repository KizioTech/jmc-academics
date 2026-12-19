# Extracting MdLab's renderer into `jmc-render`

Goal: MdLab and the website build use the **same** rendering code, so what you preview is what students get. Do this in Step 7, and keep MdLab working after every sub-step.

## 1. What exists (read from the MdLab repository)

Location: `src-tauri/src/render/`

| File | Role |
| :--- | :--- |
| `mod.rs` | `render_markdown(source) -> Result<RenderResult, AppError>`, comrak options, TOC extraction |
| `callouts.rs` | `transform_callouts(html: &str) -> String`: turns GitHub-style `> [!NOTE]` blockquotes into callout HTML. Six types |
| `frontmatter.rs` | `parse_yaml_front_matter(raw) -> Vec<FrontMatterEntry>` and `render_front_matter_card` (a display card, flat key/value only) |
| `math.rs` | `extract_math_segments` / `restore_math_placeholders`: pull `$..$`, `$$..$$`, `\(..\)`, `\[..\]` out before parsing (skipping code), leave placeholders that the front end typesets with KaTeX |

`RenderResult` holds `html`, `math_segments`, `toc`, `front_matter`, and word/char/line counts. The Markdown engine is `comrak` 0.36.

## 2. What must change for the website

| # | Today | Needed | Why |
| :--- | :--- | :--- | :--- |
| a | Errors use MdLab's `AppError` (Tauri-oriented) | A small `RenderError` inside `jmc-render` | The crate must not depend on Tauri or MdLab. Only the I/O error from comrak's HTML output is actually needed |
| b | Front matter is parsed into a flat key/value list for a display card | A typed parse using a real YAML parser, matching `schemas/frontmatter.schema.json`. Keep the card renderer for MdLab's preview | A nested `author:` block would currently leak out as stray top-level keys |
| c | `render.unsafe_ = true` (raw HTML passes through) | A `RenderOptions { allow_raw_html }`. MdLab keeps `true`; the site build uses `false` and the validator also rejects raw HTML | Published content should be Markdown only |
| d | `sourcepos = true` adds position attributes to elements | An option. MdLab keeps it (editor/preview sync, check that this is what it is used for); the site build turns it off | Smaller HTML |
| e | Math is left as placeholders for the browser to typeset | `MathOutput::Placeholders` (MdLab) or `MathOutput::Prerendered` (site build, using the engine chosen in Step 4) | Pages must show finished maths with no client-side typesetting |
| f | Six callout types, applied by rewriting the HTML text | Add `DEFINITION`, `THEOREM`, `PROOF`, `EXAMPLE`, `QUESTION`, `SOLUTION`, optional title; `QUESTION`/`SOLUTION` pair rendered as a toggle | Matches `markdown-syntax.md` |
| g | No quiz support | A `quiz` fenced block becomes a placeholder element with the question id; the quiz compiler produces the JSON separately | Quizzes live in Markdown |

## 3. Order of work (keep everything green)

1. **Freeze golden outputs first, in the MdLab repo, before changing anything.** Pick 3 to 5 real notes (including your hardest maths note). Save the current `html` from `render_markdown` for each into a test folder. These are your safety net.
2. **Create `crates/jmc-render` in `jmc-academics`.** Copy the four files and their unit tests. Replace `AppError` with `RenderError`. Run `cargo test -p jmc-render`.
3. **Add `RenderOptions`** with defaults that reproduce today's MdLab behaviour exactly. Run the golden comparison: the output must be **identical**.
4. **Switch MdLab to use it.** In `MdLab/src-tauri/Cargo.toml` add a path dependency, for example `jmc-render = { path = "../../jmc-academics/crates/jmc-render" }`, delete MdLab's own `render/` directory, and update the imports. Build and run MdLab. Check previews of your test notes. Run MdLab's own tests.
5. **Only now add new behaviour** in `jmc-render`: typed front matter (b), site options (c, d, e), new callouts (f), quiz blocks (g). Each addition gets a test, and MdLab gets it automatically. Update golden files deliberately, one reviewed change at a time.
6. **Later:** if a path dependency gets awkward (CI, other machines), move `jmc-render` to its own repository and depend on it by git tag in both projects.

## 4. Leave alone

MdLab's front end (it typesets from `math_segments` with KaTeX), its export modules, and its TeX module are out of scope for this extraction.

## 5. Risks

- **Callouts rewrite HTML text.** It works for simple cases but is fragile with nested content. If the new blocks hit its limits, move the transform to the Markdown tree stage; do that inside `jmc-render` only.
- **Behaviour drift.** The golden outputs in step 1 are what protect you. Do not skip them.
- **Build-time KaTeX** is not proven yet. Step 4 and Step 8 must confirm a working way to run it before you depend on it.

## 6. Status (19 December 2026)

MdLab is switched: `MdLab/src-tauri/Cargo.toml` and `mdlab-content/Cargo.toml` depend on `../jmc-academics/crates/jmc-render`, and `MdLab/src-tauri/crates/mdlab-render` has been removed. Editor/preview HTML for all 8 published real notes was byte-identical before and after the switch; the only intentional MdLab golden update was removing the metadata card from the `publishing()` preset. MdLab's Rust checks (`fmt`, `clippy`, `test`, `build`) and frontend tests/build pass. MdLab's standalone GitHub release workflow will need a sibling `jmc-academics` checkout or step 6's git-tag dependency.
