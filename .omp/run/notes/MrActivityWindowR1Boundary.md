# MrActivityWindowR1Boundary

Agent output (`agent://MrActivityWindowR1Boundary`, /home/wds/.omp/agent/sessions/-Projects-yamt/2026-12-31T21-12-25-171Z_01a2cdf2-6753-73bc-b30e-c504e70edacf/MrActivityWindowR1Boundary.md), collected 2027-01-01T00:12:33.363Z.

{
  "verdict": "pass",
  "checked": [
    "#2719 fixed: activityDotLabel uses viewerPossessive(person,'start'), exported at mergeRequests/index.ts:116. Output is unchanged for Me and for a person (discussions.ts:181). The out-of-Owned export is accepted.",
    "#2720 fixed: typed is a number ref, with :value and @input reading valueAsNumber (no cast). NaN gives daysRange null (activity.ts:50). Accepted risk: invalid text like '-' clears the field, but it is invalid anyway.",
    "#2721 fixed: the preset ranges emit pickRange directly and pickDays has no Off guard, so pickActivityRange alone applies the Off rule. aria-disabled is kept.",
    "#2722 fixed: the tail is dropped, one full stop stays, and the test strings are updated. For the docs keeper: mr-activity-design.md:457 still has the tail, and mergeRequests/AGENTS.md:23 should name activityDotLabel.",
    "#2723 fixed: the contrast.ts:56 doc names MINIMUMS, the panel and WCAG 1.4.11, with no ratio numbers. #2724 fixed: ui/AGENTS.md:107 matches the finding's fix, and the keyboard sentence matches daysItemKey.",
    "New keys are safe: daysItemKey skips keys from the field, so Enter in the field fires pickDays once. stepMenuItem ignores digits and ArrowRight (menuKeys.ts:15). Escape and Tab still close the menu."
  ],
  "findings": []
}
