# MrLaunchSmoke

Agent output (`agent://MrLaunchSmoke`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchSmoke.md), collected 2026-12-08T13:00:59.924Z.

{
  "gate": "not-run",
  "failures": [],
  "smoke": [
    {
      "recipe": "Q1: Show Diff, HEAD, AI On, --diff --dir rc --glab mr-conflicts --mr, row !32 (and !23)",
      "observed": "Not a regression; the mr-conflicts test data has no answer for Show Diff. Clicking !32 gave the alert \"!32 Board themes glab failed: fake glab: the scenario has no answer graphql-merge-request-32.json\". Clicking !23 gave \"glab failed: GitLab's answer is not what yamt expects: missing field `title` at line 1 column 146\". The last glab call was MergeRequestDetails; the app log had no new lines after the click; `ps` showed only `target/debug/yamt --diff --mr` for 60 s. AI Off gave the same alert for !32. Shots /tmp/rl/q1-qon.png, q1-qoff.png, q1-qon8.png",
      "pass": true
    },
    {
      "recipe": "Q1: base 243c897c (worktree debug build, --binary), same session, !32",
      "observed": "The same as HEAD: alert \"!32 Board themes glab failed: fake glab: the scenario has no answer graphql-merge-request-32.json\", the same 5 glab calls ending in MergeRequestDetails, no app-log lines after the click, ps only `base-target/debug/yamt --diff --mr`. Shot /tmp/rl/q1-qb.png",
      "pass": true
    },
    {
      "recipe": "Q1: HEAD, AI On, scripts/range-repo.sh rr + --glab merge-requests, Show Diff on !12",
      "observed": "Log line after the click: `INFO yamt_app::second_window: starting a second window program=\"…/target/debug/yamt\" arguments=CommandArgs { inner: [\"--diff=531ea52…..9c1ba3f…\", \"--repo\", \"/tmp/rlx.mVQi/rr\", \"--review-of=taskboard/taskboard!12\", \"--mr-title=Reminders before a card is due\", \"--mr-source=feature\", \"--mr-target=main\"] }` (no --ai), then `detect: a remote on GitLab`, font_rendering, and WebKit's inspector-port warning. ps showed the second yamt for all 60 s. No toasts. Shot /tmp/rl/q1-qa.png",
      "pass": true
    },
    {
      "recipe": "Q2: review-mode menu, HEAD fixture (--diff --mr list --open-mr)",
      "observed": "After a mouse pick: aria-expanded=false with the pointer still on the item, false with the pointer moved to the search box, false after Escape; menuitemradio count 0. With Drafts + Assignee set and then a pick: also false. The menu opens on hover alone: \"hover button: ['Not sorted for Chiara Rossi's =true','menuitems:5']\" and closes when the pointer leaves (false). So my side note came from my hover for the tooltip, not from the pick or Escape. Shots /tmp/rl/q2-head-onitem.png, q2-head-off.png, q2-head-esc.png, q2-head-hoverbtn.png",
      "pass": true
    },
    {
      "recipe": "Q2: base 243c897c fixture (pnpm from <scratch>/base/frontend via its just app-session)",
      "observed": "Pick: 'Review mode=false', menuitems 0 (pointer on the item); pointer off: false; Escape: false. Hovering the 'Review mode' button: 'Review mode=true', menuitems:5, the same opening on hover. HEAD does not differ from base. One difference: base keeps the text 'Review mode' with a separate status img; HEAD's button is icon-only and its aria-label holds the order. Shots /tmp/rl/q2-base-onitem.png, q2-base-hoverbtn.png",
      "pass": true
    },
    {
      "recipe": "Q3: range window, AI on, --range main...feature --repo rr --glab merge-requests --review-of taskboard/taskboard!12",
      "observed": "dataset.ai=\"on\", window=range, header \"!12 Reminders before a card is due feature → main\". src/board/reminders.ts, drag on line 3's number → new thread box with [\"Queue(disabled)\",\"Note(disabled)\",\"Ask AI(disabled)\",\"Cancel\"]; after typing 'Why this default?': [\"Queue\",\"Note\",\"Ask AI\",\"Cancel\"]. Ask AI is offered. Shots /tmp/rl/q3-start.png, q3-thread.png, q3-thread-typed.png",
      "pass": true
    }
  ],
  "environment": "Same machine and private display :3 as before. Base 243c897c built in worktree /tmp/rlx.mVQi/base (CARGO_TARGET_DIR /tmp/rlx.mVQi/base-target, `cargo tauri build --debug --no-bundle`, exit 0); worktree removed (`git worktree list` → only main). main was at 977f94ed by the end, so it moved during the run; the HEAD runs used the target/debug/yamt built at 94465d4e. All sessions stopped."
}
