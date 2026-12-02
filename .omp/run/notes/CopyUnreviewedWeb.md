# CopyUnreviewedWeb

Agent output (`agent://CopyUnreviewedWeb`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/CopyUnreviewedWeb.md), collected 2026-12-02T21:11:31.400Z.

{
  "summary": "The range window's Files header has a ⋮ menu (`RangeFilesMenu.vue`, via a new optional `menu` slot in `FileList.vue`). Its one item copies `unreviewedPaths(files, marks, mode)` through `copyOrSelect`. The \"not reviewed\" rule is now one function, `isLeftToReview`, read by `leftToReview`, `reviewedFolders` and `unreviewedPaths`. Disabled when every file is reviewed; a failed copy shows \"Copy failed\" until the menu closes and is logged.",
  "files_changed": [
    "frontend/src/ui/rangeFolderSums.ts",
    "frontend/src/ui/rangeFolderSums.test.ts",
    "frontend/src/ui/rangeText.ts",
    "frontend/src/ui/FileList.vue",
    "frontend/src/ui/RangeFilesMenu.vue",
    "frontend/src/ui/RangeFilesMenu.test.ts",
    "frontend/src/ui/RangeApp.vue",
    "frontend/src/ui/AGENTS.md"
  ],
  "tests_added": [
    {
      "name": "rangeFolderSums.test.ts › unreviewedPaths: unmarked and changedSinceReview files in list order, reviewed ones left out",
      "proves": "Same rule as leftToReview; list order is kept (b.ts before a/x.ts)."
    },
    {
      "name": "rangeFolderSums.test.ts › unreviewedPaths: in tree mode the tree's file order, folders first",
      "proves": "Tree mode follows sidebarOrder (a/x.ts before b.ts), which differs from list order."
    },
    {
      "name": "rangeFolderSums.test.ts › unreviewedPaths: every file reviewed, or no files, is empty",
      "proves": "The list is empty when nothing is left, which is the disabled case."
    },
    {
      "name": "RangeFilesMenu.test.ts › closed, the ⋮ opener is labelled More actions and announces a menu, with no menu rendered",
      "proves": "The opener's title, aria-label, aria-haspopup=menu and aria-expanded=false; no menu is rendered."
    },
    {
      "name": "RangeFilesMenu.test.ts › open with paths left, the one item reads Copy unreviewed paths and is enabled, without a title",
      "proves": "Exactly one menuitem, aria-disabled=false, the label word, no title."
    },
    {
      "name": "RangeFilesMenu.test.ts › open with every file reviewed, the item is disabled and its title says so",
      "proves": "aria-disabled=true and title \"Every file is reviewed\"."
    }
  ],
  "smoke_evidence": [
    {
      "command": "pnpm -C frontend typecheck; pnpm -C frontend lint; pnpm -C frontend fmt:check",
      "observed": "vue-tsc -b: no output. oxlint --type-aware && eslint: clean. oxfmt --check: \"All matched files use the correct format.\" (after running oxfmt on RangeApp.vue)"
    },
    {
      "command": "pnpm -C frontend test; just web-unused",
      "observed": "Test Files 317 passed (317), Tests 4848 passed (4848). knip --include exports,types: no findings."
    },
    {
      "command": "just app-session start-fixture --name cu --range-case review --reviewed seeded --size 1280x800; read header buttons; click \"More actions\"",
      "observed": "Header buttons: [[\"View as tree\",null],[\"More actions\",\"false\"]]. After the click: focused item \"Copy unreviewed paths\", 1 menuitem, menu aria-label \"More actions\". Shot /tmp/cu-dark-open.png: menu below ⋮, not clipped."
    },
    {
      "command": "click menuitem (list mode); DISPLAY=:99 xclip -o -selection clipboard | od -c",
      "observed": "config, data/big.txt, docs/current.md, docs/legacy.txt, public/logo.png, src/api/mockBoards.ts, src/board/board.ts, src/board/reminders.ts, tools/build.sh, tools/deploy.sh, tools/setup.cmd, vendor/ui, joined by \\n, ending \"vendor/ui\" with no trailing \\n. The reviewed docs/shortcuts.md is left out; the changed-since-review logo.png and board.ts are included. Afterwards: menu null, focus \"More actions\"."
    },
    {
      "command": "click \"View as tree\"; focus ⋮; press Enter, ArrowDown, Enter; xclip -o",
      "observed": "Enter opened the menu with focus on the menuitem. After the second Enter: menu null, focus \"More actions\". Clipboard: data/big.txt … vendor/ui, then config last (tree order, folders first)."
    },
    {
      "command": "press Enter (opens, 1 menu); press Escape",
      "observed": "[0,\"More actions\"]: the menu closed and focus is back on ⋮."
    },
    {
      "command": "dataset.theme=light; click \"More actions\"; shot /tmp/cu-light-open.png",
      "observed": "Light theme, tree view, menu open with the item highlighted, readable."
    },
    {
      "command": "click \"Reviewed\" 14 times; open menu; read item; click [role=menuitem]; xclip -o",
      "observed": "\"13 of 13 reviewed\". Item: [\"true\",\"Every file is reviewed\",\"Copy unreviewed paths\"]. After the click the menu is still open and the clipboard still reads \"cleared\". Shots /tmp/cu-light-disabled.png and /tmp/cu-dark-disabled.png show the item muted."
    },
    {
      "command": "un-mark vendor/ui; patch writeText to reject in the page; open menu; click item; Escape; reopen",
      "observed": "[1,\"Copy failed\",[\"[warn] range.copy_unreviewed_failed {paths: 1}\"]]: the menu stays open, the label changes, the warning is logged. After Escape and reopening, the label is \"Copy unreviewed paths\" again. Before the patch, a real copy put \"vendor/ui\" on the clipboard."
    }
  ],
  "mutation": {
    "command": "just mutants HEAD: no Rust changes; Stryker on rangeFolderSums.ts + rangeText.ts, 232 mutants: 188 killed, 0 survived, 6 no coverage. rangeFolderSums.ts 62 killed, 0 survived.",
    "survivors": []
  },
  "acceptance_not_run": [],
  "deviations_from_brief": [
    "No Teleport: the absolutely placed menu is not clipped by the sidebar (checked in WebKit, shot cu-dark-open.png), so I followed CompareLanguagePicker rather than ServerGroup.",
    "The disabled item uses aria-disabled, not the disabled attribute, so useDropdownMenu can still focus it and keyboard/Escape keep working; the click does nothing while disabled.",
    "The log.warn fields are { paths: <count> }, not the path text.",
    "The opener uses `aria-expanded:bg-row-selected` (as CompareLanguagePicker does) and its wrapper is `relative flex`.",
    "isLeftToReview is used by reviewedFolders too (`done = !isLeftToReview`), so the rule exists in one place.",
    "The request's real-app check on scripts/range-repo.sh with two files marked was not run; the brief's acceptance names only the WebKit fixture, which is what I ran. The integrated `just check` is left to the verifier."
  ],
  "open_risks": [
    {
      "location": "frontend/src/ui/RangeFilesMenu.vue:72",
      "risk": "While hovered, the disabled item takes `aria-disabled:hover:bg-transparent`, which also hides the focus background. This is the existing pattern in MergeRequestPeople.vue."
    },
    {
      "location": "frontend/src/ui/RangeFilesMenu.vue:33",
      "risk": "The copy, close and failure behaviour of the .vue component is checked only in the WebKit run. Stryker does not mutate .vue files, and the node SSR test cannot click."
    }
  ]
}
