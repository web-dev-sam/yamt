# CopyUnreviewedDocs

Agent output (`agent://CopyUnreviewedDocs`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/CopyUnreviewedDocs.md), collected 2026-12-02T21:18:26.836Z.

{
  "summary": "I updated the docs and the project map for the range window's Files ⋮ menu (plan §2 #204), and `just map-check` passes. The CHANGELOG entry is not written: CHANGELOG.md does have an `## [Unreleased]` section in Keep a Changelog format, but it is outside the files I'm allowed to edit (SP1), so I put the exact text under left_stale. No line in my files still names `isLeftToReview` or calls `isReviewed` private.",
  "files_changed": [
    "docs/architecture.md",
    ".omp/skills/project-map/tree.md",
    ".omp/skills/project-map/state.md",
    ".omp/skills/project-map/SKILL.md"
  ],
  "map_check": "map-check: ok",
  "left_stale": [
    "CHANGELOG.md:8 [Unreleased]: add `### Added` + `- The diff window's Files heading has a ⋮ menu whose \"Copy unreviewed paths\" copies the paths of every file not yet marked Reviewed, one per line, in the order the list or tree shows them.` (refused: outside slice)"
  ]
}
