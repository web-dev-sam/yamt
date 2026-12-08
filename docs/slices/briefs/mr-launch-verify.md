# Slice mr-launch-verify — the gate, the WebKit fixture, the real app on Linux and the bundles' desktop entry

Design: `docs/slices/briefs/mr-launch-design.md` option A (§6 lists the facts only a run shows). Request:
`docs/slices/request-mr-review-launch.md` part D and "Acceptance" (real app on Linux: desktop-entry start → the last
project's merge-request page; first start → the window that says why; the switch kept across a restart; `just check`).
Proposed plan §2 #210, RK81–RK83. Recipes: `skill://verification`; windows only on a private display, screenshots only
from the session or the private display.

## Target

**Owned:** none (read-only commands; your scratch folder only).

**Read-only:** the whole tree.

**Needs:** `MrLaunchSettings`, `MrLaunchShell` (with `just bindings` committed) and `MrLaunchWeb` committed. **Smoke
pass** (B–H, no `just check`) once `MrLaunchWeb` is committed. **Final pass** once the docs keeper has applied the
design's §3.3 (`just map-check` names the new files): `just check` once, then B–H.

**Non-goals:** fixing anything; `just mutants`; macOS and the owner's own desktop (handed on below); Windows.

## Contract

Words (brief `mr-launch-web.md` "Words"): "AI agent", "Off"/"On", the hint "Takes effect in windows opened from now
on: …"; the bar "Could not open the merge requests: " + "yamt has not opened a project yet. …" / "`<folder>`, the project
yamt opened last, is gone." / "`<folder>` is not in a git repository with a remote on a GitLab server.". The flag
`--last-project`; the file `<HOME>/.local/share/yamt/last-project` under app-session (it removes `XDG_DATA_HOME`,
`frontend/scripts/app-session/start.ts:106-119`; `--home <dir>` keeps a home across sessions, `args.ts:25`); the
settings file `<HOME>/.config/yamt/settings.json`. Build the debug app with its pages as `skill://verification` says.
Scenario with a GitLab remote: `scripts/mr-conflict-repo.sh <dir>` + `--glab mr-conflicts` (`tests/glab/README.md`);
`<a...b>` below is any two of that repository's branches (`git -C <dir> branch`).

## Change (the steps)

**A. Gate (final pass only).** `just check` → pass, or the failing recipe and its first 30 lines.

**B. WebKit fixture.** As brief `mr-launch-web.md` "WebKit fixture": the "AI agent" section in the compare and range
fixtures (Off pressed, hint, On after a press), and `start-fixture --diff --open-mr`'s bar text; shots dark and light.

**C. First start (rule 3).** Fresh home `H` (`<scratch>/h`): `just app-session start-app --name l1 --home H
--last-project`. `read` the window kind (`document.documentElement.dataset.window` = `compare`), the problem bar's text
(the "has not opened a project yet" words) and whether the merge-request page is shown (it is not); shot; stop.
`ls H/.local/share/yamt/last-project` → absent.

**D. Remembered by the page, opened by the launcher start (rules 1, 2).** `scripts/mr-conflict-repo.sh
<scratch>/rc`; `start-app --name c --home H --diff --dir <scratch>/rc --glab mr-conflicts`; `cat
H/.local/share/yamt/last-project` = the repository's root and a newline; stop. `start-app --name l2 --home H
--last-project --glab mr-conflicts`: the merge-request page is open on its own (read its heading and the first rows'
`!iid`s), the same rows as `start-app --diff --dir <scratch>/rc --glab mr-conflicts --mr` shows (run it after, compare
the read lists); shots; stop.

**E. Merge and range windows remember; gone and non-GitLab folders say why.** `start-app --name m --home H
--fresh-repo` (a merge window); `cat` the file = that repository's root; stop; `start-app --name l3 --home H
--last-project` → the bar "`<that root>` is not in a git repository with a remote on a GitLab server."; stop.
`start-app --name r --home H --range <a...b> --repo <scratch>/rc` → the file = `<scratch>/rc`'s root; stop. Write
`<scratch>/gone` into the file after `rm -rf <scratch>/gone`; `--last-project` → the bar "`<scratch>/gone`, the project
yamt opened last, is gone."; stop.

**F. The switch across a restart (rules 5, 6).** `start-app --name s1 --home H --diff`: Settings → "AI agent" Off
pressed; press On; `grep '"ai"' H/.config/yamt/settings.json` → `"ai": "on"`; stop. `start-app --name s2 --home H
--diff`: Settings shows On pressed; stop. `start-app --name s3 --home H --range <a...b> --repo <scratch>/rc`:
`document.documentElement.dataset.ai` = `on` and the threads offer "Ask AI"; stop. Press Off in a window, stop, start a
range window again → `dataset.ai` undefined. With On and the merge-request page in the compare window, press "Show Diff"
on a row: the app log's "starting a second window" line lists no `--ai` (paste it). `target/debug/yamt --ai` → exit 2,
`yamt: unknown argument --ai` and the usage; `target/debug/yamt --help` names `--last-project` and neither `--ai` nor
`YAMT_AI`; `target/debug/yamt --last-project --diff` → exit 2 with the "alone" refusal (paste all three).

**G. The bundles' desktop entry (RK81; design §6 G1–G3).** `cargo tauri build --debug --bundles deb,appimage` (or the
release form `skill://verification` names). G1: `dpkg-deb -x <the .deb> <scratch>/deb` and `cat
<scratch>/deb/usr/share/applications/yamt.desktop`; `<the .AppImage> --appimage-extract` in `<scratch>/ai` and `cat
squashfs-root/yamt.desktop`: both `Exec=yamt --last-project`, `StartupWMClass=yamt`, `Icon=yamt`, `Name=yamt`. G3:
`desktop-file-validate` on both if installed (else say so). G2: during step D's `l2` session, the window's `WM_CLASS`
on the private display (`DISPLAY=<session display> xprop -id $(xdotool search --onlyvisible --name 'yamt' | head -1)
WM_CLASS`, or the tool at hand) — paste it beside `StartupWMClass`.

**H. A real desktop-entry start (optional, if `gio` is installed).** On a private display (`xvfb-run -a`), with
`HOME=H`, `XDG_CONFIG_HOME=H/.config`, no `XDG_DATA_HOME`, and a scratch folder holding a `yamt` link to
`target/debug/yamt` first on `PATH`: `gio launch <scratch>/deb/usr/share/applications/yamt.desktop`; after 5 s the
window's title (`xprop -root _NET_ACTIVE_WINDOW`, then `_NET_WM_NAME`) is "Compare — yamt" and a root-window shot shows
the merge-request page of step D's repository; then kill it. Say if skipped and why.

## Acceptance

Each step: pass/fail with the read texts, file contents, log lines and exit codes pasted verbatim; screenshots' paths.
RK81–RK83's verify steps (C–G) reported by number.

Owner check (hand on, not run): **Linux** — install the `.deb` (or integrate the AppImage with AppImageLauncher), open
a project once (`yamt --mr` in a GitLab repository), quit every yamt, start yamt from the app menu and from a pinned
entry: its merge-request page opens. **macOS** — install the `.app`, open a project once from a terminal, quit every
yamt, "Keep in Dock", click: the merge-request page opens and lists the merge requests (glab found); with a yamt window
already open the click only brings it forward (open question 1). **Both** — Settings → AI agent On, open a changes
window from the page: "Ask AI" is there; restart: still On.
