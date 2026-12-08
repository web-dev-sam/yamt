# MrLaunchSmoke

Agent output (`agent://MrLaunchSmoke`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-08T10-48-16-838Z_01a25544-b8c6-745e-8a78-20f31eda65ef/MrLaunchSmoke.md), collected 2026-12-08T12:51:17.867Z.

{
  "gate": "not-run",
  "failures": [
    {
      "step": "F: 'Show Diff' from the merge-request page with AI On ⇒ 'starting a second window' log line",
      "excerpt": "start-app --name sd --home H --diff --dir <scratch>/rc --glab mr-conflicts --mr (settings ai=on). The page listed 11 rows with 11 'Show Diff' buttons; click → {\"clicked\":{\"role\":\"button\",\"name\":\"Show Diff\"},...}. Over the next ~15 s: glab/calls.log got one more call (`api graphql ... MergeRequestDetails ... -f fullPath=taskboard/taskboard -f iid=32`), but logs/tauri-driver.log had no 'starting a second window' line (last line: `INFO frontend: event=\"mergeRequests.discussions_read\" ... refused=2`), `ps` showed only `target/debug/yamt --diff --mr`, no [role=alert] and nothing new on screen (/tmp/rl/F-sd.png). So the 'no --ai in the argument list' check could not be read. Not retried."
    },
    {
      "step": "F: range window with AI On offers 'Ask AI' on threads",
      "excerpt": "s3 (--range main...develop --repo rc --glab mr-conflicts): dataset.ai=\"on\", dataset.window=\"range\". The window has no threads, and two drags over the line numbers did not open a new-thread box, so there were 0 Queue/Note/Ask AI/Cancel buttons. A plain range with no --review-of probably offers no threads [INFERENCE]. 'Ask AI' was not observed. Shot /tmp/rl/F-s3-thread.png."
    },
    {
      "step": "E (brief recipe): l3 after the fresh-repo window m",
      "excerpt": "After `stop --name m` the session folder holding the repository is removed, so l3 showed the 'gone' wording, not the non-GitLab one: \"Could not open the merge requests: /tmp/yamt-app-session-m-04VTx7/repo, the project yamt opened last, is gone.\" This is a problem in the brief's recipe, not the app. I checked the non-GitLab wording another way (see smoke E)."
    }
  ],
  "smoke": [
    {
      "recipe": "Request A/B/E: start-fixture --name rl --diff --mr list --open-mr --size 1280x800, dark: Drafts + Assignee Anna Berg, then Review mode → Chiara Rossi",
      "observed": "Buttons read after the pick: \"Assignee: anna| ; Clear the Assignee filter| ; Reviewer| ; Label| ; Sorted for Chiara Rossi's review: …| ; Clear filters| ; All|false ; Drafts|true\". Both filters still set; Reviewer shows plain 'Reviewer' (untouched). List: '1 of 40 merge requests'. Side note: the review-mode menu stayed open (aria-expanded=true) after the pick and after Escape.",
      "pass": true
    },
    {
      "recipe": "Request: hover the review-mode button shows the order's words; no sort icon (dark)",
      "observed": "The hover shows a tooltip below the button: \"Sorted for Chiara Rossi's review: soonest due date first, then most discussions waiting for Chiara Rossi, then fewest discussions Chiara Rossi wrote in\". The button is icon-only: one svg, a person with a magnifier; no sort or arrow icon. The tooltip partly covers the still-open menu. Shots /tmp/rl/dark-hover.png, /tmp/rl/dark-set.png",
      "pass": true
    },
    {
      "recipe": "Request: Discussions button right of the 'Merge requests' title",
      "observed": "The 'Merge requests' heading ends at x=211.4 (top 18); the Discussions button starts at x=223.4 (top 13), on the same row to its right. Visible in the shots: Back | Merge requests | Discussions.",
      "pass": true
    },
    {
      "recipe": "Request: Clear filters gives 'Review mode' again (dark)",
      "observed": "After clicking Clear filters: \"Back| ; Discussions|false ; Refresh| ; Assignee| ; Reviewer| ; Label| ; Review mode| ; All|true ; Drafts|false ; Ready|false\". Shot /tmp/rl/dark-cleared.png",
      "pass": true
    },
    {
      "recipe": "Request A/B/E, light (Settings → Light, dataset.theme=\"light\"), same flow",
      "observed": "\"Assignee: anna| ; Clear the Assignee filter| ; Reviewer| ; Label| ; Sorted for Chiara Rossi's review: …\" with Drafts on. The light shot shows the same tooltip, Drafts filled blue, no sort icon, and Discussions right of the title. After Clear filters: \"Assignee| ; Reviewer| ; Label| ; Review mode| ; All|true ; Drafts|false\". Shots /tmp/rl/light-hover.png, /tmp/rl/light-cleared.png",
      "pass": true
    },
    {
      "recipe": "B: start-fixture --name s --diff, Settings 'AI agent'",
      "observed": "Section text: \"AI agent\\nOff\\nOn\\n\\nTakes effect in windows opened from now on: range windows answer review comments with the AI, and so do the changes windows the merge-request page opens.\" Buttons [\"Off|true\",\"On|false\"]; after pressing On: [\"Off|false\",\"On|true\"]. Shots /tmp/rl/B-s-dark-off.png, B-s-dark-on.png, B-s-light-on.png",
      "pass": true
    },
    {
      "recipe": "B: --range-case review with --ai, and without",
      "observed": "With --ai, the headings run …\"Discussion details\",\"AI agent\",\"AI\",\"Agent command\",\"First message\",\"Settings file\": 'AI agent' sits above 'AI'. Without --ai: …\"Discussion details\",\"AI agent\",\"Settings file\": the section stands alone. Both show Off pressed and the same hint. Shots /tmp/rl/B-ra-dark-off.png, B-rn-dark-off.png",
      "pass": true
    },
    {
      "recipe": "B: start-fixture --name w --diff --open-mr bar",
      "observed": "Dark: \"Could not open the merge requests: /home/sam/notes is not in a git repository with a remote on a GitLab server.\" Light (dataset.theme=light): the same text. Shots /tmp/rl/B-w-dark.png, /tmp/rl/B-w-light.png",
      "pass": true
    },
    {
      "recipe": "C: start-app --name l1 --home H --last-project (fresh H=/tmp/rlx.mVQi/h)",
      "observed": "{\"win\":\"compare\",\"bar\":\"Could not open the merge requests: yamt has not opened a project yet. Start yamt once in a repository (yamt --mr there opens its merge requests); later starts from the Dock or the app menu open that project's merge requests.\",\"mrPage\":false,\"title\":\"yamt\"}. `ls last-project` → No such file or directory, exit 2. Shot /tmp/rl/C-l1.png",
      "pass": true
    },
    {
      "recipe": "D: c (--diff --dir rc --glab mr-conflicts) then l2 (--last-project --glab mr-conflicts) vs cm (--diff --dir rc --mr)",
      "observed": "`cat -A last-project` → \"/tmp/rlx.mVQi/rc$\" (= `rev-parse --show-toplevel`). l2: {\"win\":\"compare\",\"heading\":\"Merge requests\",\"count\":\"11 of 11 merge requests\",\"iids\":[\"!32\",\"!31\",\"!29\",\"!28\",\"!27\",\"!26\",\"!25\",\"!24\",\"!23\",\"!22\"]}. cm: the same count and the same iids. Shots /tmp/rl/D-l2.png, D-l2-display.png, D-cm.png",
      "pass": true
    },
    {
      "recipe": "E: m (--fresh-repo) / r (--range main...develop --repo rc) / non-GitLab / gone",
      "observed": "After m: file \"/tmp/yamt-app-session-m-04VTx7/repo$\". After r: \"/tmp/rlx.mVQi/rc$\". Non-GitLab (a `git init` repo with no remote written to the file): \"Could not open the merge requests: /tmp/rlx.mVQi/plain is not in a git repository with a remote on a GitLab server.\" Gone: \"Could not open the merge requests: /tmp/rlx.mVQi/gone, the project yamt opened last, is gone.\" Both in window=compare. Shots /tmp/rl/E-l3.png, E-l3b.png, E-l4.png",
      "pass": true
    },
    {
      "recipe": "F: switch across restart (s1/s2/s5) + CLI",
      "observed": "s1: Off pressed, then On → On pressed; grep → `\"ai\": \"on\",`. s2 after restart: On pressed (/tmp/rl/F-s2.png). s3 range: dataset.ai=\"on\". After Off and a restart, s5 range: \"undefined window=range\". `yamt --ai` → \"yamt: unknown argument --ai\" + usage, exit 2. `--help` exit 0: names --last-project, no --ai, no YAMT_AI. `--last-project --diff` → \"yamt: give --last-project alone\" + usage, exit 2. Ask AI and the Show Diff log line: see failures.",
      "pass": false
    },
    {
      "recipe": "G: cargo tauri build --debug --bundles deb,appimage; G1/G2/G3",
      "observed": "Build exit 0 → yamt_0.7.7_amd64.deb and .AppImage. dpkg-deb is not installed, so I extracted the .deb with ar+tar. Both yamt.desktop files: Exec=yamt --last-project, StartupWMClass=yamt, Icon=yamt, Name=yamt. desktop-file-validate: exit 0 for both. G2 during l2 (DISPLAY=:3, `xprop -name yamt`): WM_CLASS(STRING) = \"yamt\", \"Yamt\", which matches StartupWMClass=yamt.",
      "pass": true
    },
    {
      "recipe": "H: gio launch deb yamt.desktop under xvfb-run, HOME=H, no XDG_DATA_HOME, yamt link first on PATH",
      "observed": "Process \"/tmp/rlx.mVQi/bin/yamt --last-project\" started. App log: \"a remote on GitLab remote=origin\", \"local conflict check summary=11 rows\"; fake glab got 4 calls (auth status, projects, graphql MergeRequestPage). The display had no window manager: \"_NET_ACTIVE_WINDOW: no such atom\", and `xprop -name yamt` → \"No window with name yamt exists!\". The title was not read, and bash-guard blocked the root shot. Page shown by the log only. Killed.",
      "pass": false
    }
  ],
  "environment": "rustc 1.99.0 (b940084d7 2026-09-28); node v26.14.0; pnpm 12.0.0; HEAD 94465d4e. WebKit MiniBrowser fixture and tauri-driver app on private display :3. Not installed: xdotool, xwininfo, dpkg-deb (used ar+tar). gio, xprop, desktop-file-validate and xvfb-run are present. Scratch /tmp/rlx.mVQi; shots in /tmp/rl. All sessions stopped."
}
