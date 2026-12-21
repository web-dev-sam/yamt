# MrCopyBranchWebCorrectness

Agent output (`agent://MrCopyBranchWebCorrectness`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-21T08-34-25-773Z_01a297bc-d96d-757b-8965-8fe0f3ad2402/MrCopyBranchWebCorrectness.md), collected 2026-12-21T09:04:46.775Z.

{
  "verdict": "pass",
  "checked": [
    "Survivors per VF7: fixture:289 `+`→single is (a) equivalent, since no TITLES entry has two separators in a row and the slug uses the bare title, not `Draft: `; useBranchCopy.ts:44 `never` default is unreachable (a). Run present.",
    "Composable tests kill the plausible bugs: copying the title instead of the bare branch (writeText calls [[BRANCH]]); no restart on a second click (1000+1999 ms still copied); failure state/words/2 s; timer cleared on scope stop.",
    "Page test fails if any row lacks the button (count rows*2+1), if it sits before </p> or after the labels, or if data-row-control, shrink-0 or the shared words are missing. Rows keyed by iid (MergeRequestsView.vue:305).",
    "Accepted deviation: node SSR cannot click, so @click.stop is proven only by the WebKit smoke (the copy on !638 logs no fixture_page; the title click is the positive control). No other row control's stop has a node test.",
    "Accepted open risk: tooltip.ts hides on pointerdown, so Copied/Copy failed show on re-hover. That is the app-wide directive; the aria-label updates at once (smoke). updated() re-renders a shown tip. Rule 4's words are the hover words.",
    "copyOrSelect never rejects; failure path is warn + error colour; useTimeoutFn start() clears before rearming; risk-register has no row for clipboard/row controls; no editor/ or merge-core touched (CM1–9, §3.1 n/a)."
  ],
  "findings": []
}
