# Ideas parking lot

`START-HERE.md` says: if you feel the pull to build something that belongs to a later phase, write it here instead. Nothing in this file is a commitment. Review it at the end of each milestone (see `docs/roadmap.md`) and either promote an item to a milestone or delete it.

## Next session

*(One line: the first thing to do next time you sit down.)*

## How to add an idea

One line each: **what**, **why**, **earliest milestone it could belong to**.

## Already parked (from the blueprint)

| Idea | Why it is parked | Earliest milestone |
| :-- | :-- | :-- |
| Quizzes in the app, marking, feedback | Needs the finished quiz schema and local storage | M8 |
| Local progress, bookmarks | Same | M8 |
| Offline packages, service worker | Needs stable manifests and hashes first | M9 |
| Build-generated PDFs (headless Chromium) | Print stylesheet comes first | M9 |
| Tauri desktop or Android app | Only if the installable web app is not enough | M10 |
| Website submission form for community content | Needs licence and editorial policy first | M11 |
| Direct GitHub contribution guide | Same | M11 |
| Accounts and cross-device sync | No real need yet | M12 |
| Interactive scientific tools (Desmos, GeoGebra, notebooks) | Optional; needs one concrete lesson that benefits | after M9 |
| Per-topic pages | The Library page is enough at about 18 resources | when Library gets long |
| Search over full body text | Title, tag, heading, description search first | after M7 |
| Dark mode toggle | System setting is enough | after M7 |
| Build-time syntax highlighting for code | No code-heavy notes yet | after M7 |
| `jmc-quiz`, `jmc-search`, `jmc-sync` crates | Create only when a real boundary appears | with the feature |
| Another subject (computer science) | Finish mathematics first | after M7 |
| MdLab "publishing mode" (templates, readiness report) | Needs `jmc validate` first | after M2 |

## Documentation fixes to make when convenient

- Blueprint section 5.4 still lists "Quiz JSON files" and "PDFs" as stored in the content repo; revision 2 says they are generated.
- Blueprint section 15.3 mentions SQLite adapters; SQLite is deferred.
- Blueprint section 3.4 appears before 3.3.
- Blueprint says "React/TypeScript web app" for Phase 1; decisions open item 6 proposes pre-rendered pages first. Update the blueprint once you decide.
