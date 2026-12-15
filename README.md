# JMC Academics: planning pack

Everything needed to start building. Open **START-HERE.md** first.

| Path | What it is |
| :--- | :--- |
| `START-HERE.md` | Step-by-step guide from Step 0 (back up) to Step 12 (retire Supabase) |
| `docs/blueprint/` | The full blueprint, revision 3 (your document, unchanged) |
| `docs/decisions.md` | Decisions made, decisions still open, and when each must be settled |
| `docs/markdown-syntax.md` | **Draft** contract for notes, front matter, callouts, quiz blocks |
| `docs/mdlab-extraction-plan.md` | How to move MdLab's renderer into a shared crate safely |
| `docs/mdlab-gaps.md` | Short list of what MdLab still lacks to author every document type |
| `docs/old-site-migration.md` | Old routes, URL plan, redirects, per-note migration checklist |
| `schemas/` | JSON Schemas for front matter and quiz questions (draft v0.2) |
| `samples/content/` | Two valid sample files; your first acceptance tests |
| `samples/invalid/` | Eight files, seven of which must fail validation (`duplicate-id-a.md` is valid alone; the duplicate is reported on `duplicate-id-b.md`) |
| `samples/check_samples.py` | Reference checker: what `jmc validate` must do (Python, needs `pyyaml` and `jsonschema`) |
| `ci/validate.yml` | GitHub Actions template for the app repository |

**Status.** The schemas, samples, and checker are consistent with each other and were run against each other. The Rust code and the syntax file are not written yet; those are Steps 3 to 8. Allowed values (levels, resource types, callout names) are drafts for you to confirm in Step 3.
