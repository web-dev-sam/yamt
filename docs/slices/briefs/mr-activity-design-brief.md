# Design brief — one person's recent activity as a dot on each merge-request row

Request `docs/slices/request-mr-activity.md` (rules 1–6, "To be measured", acceptance, non-goals). Base: main
`cc3472d2`. Facts: `.omp/run/notes/PlanScoutPersonActivity.md`. Proposed plan §2 #212.

## Owned

`docs/slices/briefs/mr-activity-design.md` (the design) and `docs/slices/briefs/mr-activity-*.md` (one brief per
slice of the recommended option, plus `mr-activity-verify.md`). Read-only: everything else.

## Questions to answer, with measured facts (cite file:line, a GitLab doc URL, or a command's output)

1. **The source.** Compare (a) the person's events (`/users/:id/events`), (b) each listed merge request's notes with
   system notes, batched by iids like the discussions read, (c) a mix. For each: which of rule 4's kinds it gives,
   with the person as the doer and a time; commits pushed to someone else's merge request; replies inside threads
   (`DiscussionNote` gap); resolved threads; fork merge requests; edits of title/description. Measure on gitlab.com
   with the owner's logged-in glab where it reads only (`glab api …` GETs and GraphQL queries; never a write), and
   say what was measured. Cost for 3 months on a busy project against glab's 20 s per run (`crates/gitio/src/glab.rs:14`).
2. **Reuse or separate read.** Whether the discussions read and its queue (`crates/merge-requests/src/discussions*`,
   `ui/mergeRequestDiscussions.ts`, `ui/mergeRequestDiscussionQueue.ts`) should carry the timeline's data or a
   separate read is cleaner; one owner for each piece of data (vision §0, `skill://project-map` state table).
3. **When it reads.** Rows to read = shown rows (rule 5) for the chosen person and range; caching per row so a
   filter change does not re-read; a range change: re-read or filter locally (prefer one read of the longest range
   needed and local filtering if the source allows); Refresh; the person changing mid-load (a late answer for the
   old person is dropped).
4. **The window.** Where the picker and its stored form live (review mode's stored form, plan #165/#209, as the
   model; older yamt still reading the stored filters), the dot's fixed place on the row
   (`ui/MergeRequestRow.vue`), the hover box (`ui/useHoverBox.ts` and the row's existing boxes), the yellow per
   theme (`frontend/src/style.css` tokens; both palettes), icons per kind (Lucide), the timeline's words.
5. **Fixture and fake glab.** Scenario rows for `?mr=list` (`frontend/src/ipc/fixtureMergeRequests.ts`) and fake glab
   routes (`scripts/fake-glab/glab`, `tests/glab/README.md`) covering every kept kind, several people, and range
   edges.

## Output

Two or three options at file level with cost and risk, the recommended one, its slices with disjoint `Owned` globs
(Rust read + fake glab; web state + ipc + fixture; web window, which wires it; at most two implementers at once),
each brief with Contract, Acceptance and Skills. The window's brief and the verify brief require headless WebKit
screenshots, dark and light, saved under `.omp/run/shots/mr-activity/` (the menu open, the list with dots, a hover
box with a timeline of several kinds). IPC changes follow `skill://ipc-contract`; new risks proposed as RK rows;
proposed plan row #212 text in the design.

## Skills

`skill://decision-record`, `skill://project-map`, `skill://ipc-contract`, `skill://risk-register`,
`skill://vue-conventions`, `skill://rust-conventions`.
