# CopyUnreviewedFinal

Agent output (`agent://CopyUnreviewedFinal`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-02T21-01-30-430Z_01a2388f-fdbe-7633-94b9-2bd42c5fae5e/CopyUnreviewedFinal.md), collected 2026-12-02T21:23:50.543Z.

{
  "gate": "pass",
  "failures": [],
  "smoke": [
    {
      "recipe": "A: just check (HEAD 81d833f9; tree had only an unrelated change to .omp/run/slices.json)",
      "observed": "EXIT 0 after 67 s. The last step (hooks-test) ended with: ℹ tests 18 / ℹ pass 18 / ℹ fail 0 / ℹ cancelled 0 / ℹ skipped 0.",
      "pass": true
    },
    {
      "recipe": "B1 dark: start-fixture --range-case review --reviewed seeded --size 1280x800; merge fixture (default case); --diff-case words",
      "observed": "Range fixture: the 'More actions' button (aria-haspopup=menu) is at x=209, right of 'View as tree' at x=175 (shot /tmp/cu/B2-menu-dark.png). Merge fixture: {more:0, haspopup:[], files:12} (/tmp/cu/B1-merge.png). Compare words: {more:0}; the only haspopup control is the 'Auto · Plain text' language picker, and there is no Files header (/tmp/cu/B1-compare.png).",
      "pass": true
    },
    {
      "recipe": "B2 dark: click ⋮, then 'Copy unreviewed paths' (clipboard read with DISPLAY=:99 xclip -o -selection clipboard)",
      "observed": "The menu holds one item, menuitem 'Copy unreviewed paths'. After the click: {menu:0, focus:'More actions'}. Clipboard: \"config\\ndata/big.txt\\ndocs/current.md\\ndocs/legacy.txt\\npublic/logo.png\\nsrc/api/mockBoards.ts\\nsrc/board/board.ts\\nsrc/board/reminders.ts\\ntools/build.sh\\ntools/deploy.sh\\ntools/setup.cmd\\nvendor/ui\". od shows it ends at 'u i' with no newline. The reviewed docs/shortcuts.md is left out; public/logo.png and src/board/board.ts (marked 'changed since reviewed') are included. Shot: /tmp/cu/B2-menu-dark.png",
      "pass": true
    },
    {
      "recipe": "B3 dark: View as tree, then copy",
      "observed": "Tree rows: data, big.txt, docs, current.md, keys.md, legacy.txt, public, logo.png, src/api/mockBoards.ts, board.ts, reminders.ts, tools/build.sh, deploy.sh, setup.cmd, vendor/ui, config. Clipboard: data/big.txt,docs/current.md,docs/legacy.txt,public/logo.png,src/api/mockBoards.ts,src/board/board.ts,src/board/reminders.ts,tools/build.sh,tools/deploy.sh,tools/setup.cmd,vendor/ui,config (newlines shown here as commas). Same 12 paths in tree order. Shot: /tmp/cu/B3-tree-dark.png",
      "pass": true
    },
    {
      "recipe": "B4 dark: keyboard — focus ⋮, Enter, ArrowDown, Enter; then Enter, Escape",
      "observed": "Focused ⋮ {menu:0, focus:'More actions'} → Enter {menu:1, focus:'Copy unreviewed paths'} → ArrowDown {menu:1, focus:'Copy unreviewed paths'} → Enter {menu:0, focus:'More actions'}. The clipboard held the same 12 paths in list order. Enter opened the menu again {menu:1}; Escape closed it {menu:0, focus:'More actions'}.",
      "pass": true
    },
    {
      "recipe": "B5 dark: mark the other 12 files Reviewed, open ⋮",
      "observed": "All 13 rows show 'reviewed'; the toolbar reads '13 of 13 reviewed'. Menu item: aria-disabled='true', title 'Every file is reviewed', button.disabled=false. The app-session click on it exited 1, the clipboard kept SENTINEL and the menu stayed open. Shot: /tmp/cu/B5-disabled-dark.png",
      "pass": true
    },
    {
      "recipe": "B2–B5 light: fresh fixture session, Settings → Light → Back (dataset.theme='light')",
      "observed": "B2: clipboard config,data/big.txt,docs/current.md,docs/legacy.txt,public/logo.png,src/api/mockBoards.ts,src/board/board.ts,src/board/reminders.ts,tools/build.sh,tools/deploy.sh,tools/setup.cmd,vendor/ui; focus on 'More actions'. B3 tree: the same 12 paths, config last. B4 keyboard: the same focus sequence as in dark, and the same list-order clipboard; Escape gives {menu:0, focus:'More actions'}. B5: aria-disabled='true', title 'Every file is reviewed'. Shots: /tmp/cu/B2-menu-light.png, /tmp/cu/B5-disabled-light.png",
      "pass": true
    },
    {
      "recipe": "C: real app, start-app --range main...feature --repo /tmp/cu-range (scripts/range-repo.sh) --home /tmp/cu-home",
      "observed": "Debug build made first with cargo tauri build --debug --no-bundle; fresh home, display :3. The sidebar lists 13 files. data/big.txt and tools/build.sh were marked Reviewed (their rows show 'added|reviewed' and 'modified|reviewed'). Then ⋮ → Copy. Clipboard (DISPLAY=:3): config,docs/current.md,docs/keys.md,docs/legacy.txt,public/logo.png,src/api/mockBoards.ts,src/board/board.ts,src/board/reminders.ts,tools/deploy.sh,tools/setup.cmd,vendor/ui. That is the 11 other files in sidebar order; the renamed file is copied as its new path, docs/keys.md. Shot: /tmp/cu/C-menu-app.png",
      "pass": true
    }
  ],
  "environment": "rustc 1.99.0 (b940084d7 2026-09-28); node v26.14.0; pnpm 12.0.0; WebKit: /usr/lib/webkitgtk-6.0/MiniBrowser through just app-session on private display :99, real app on Xvfb :3; xclip /usr/bin/xclip. The light theme does not persist across fixture restarts, so it was chosen in Settings within the session. All sessions were stopped."
}
