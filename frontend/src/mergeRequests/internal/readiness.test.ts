import { expect, test } from "vitest";

import {
  readinessIcon,
  readinessText,
  rechecked,
  type BlockedReason,
  type Readiness,
  type ReadinessIcon,
} from "../index";

test.each<[BlockedReason, string]>([
  [{ kind: "draft" }, "Blocked: it is a draft"],
  [{ kind: "discussions" }, "Blocked: discussions are unresolved"],
  [{ kind: "approvals" }, "Blocked: approvals are missing"],
  [{ kind: "pipelineMustPass" }, "Blocked: the pipeline must pass"],
  [{ kind: "pipelineRunning" }, "Blocked: the pipeline is still running"],
  [{ kind: "changesRequested" }, "Blocked: a reviewer requested changes"],
  [{ kind: "dependencies" }, "Blocked: merge requests it depends on must be merged first"],
  [{ kind: "statusChecks" }, "Blocked: status checks must pass"],
  [{ kind: "jiraIssue" }, "Blocked: the title or description must name a Jira issue"],
  [{ kind: "lockedFiles" }, "Blocked: it changes LFS files someone locked"],
  [{ kind: "lockedPaths" }, "Blocked: it changes paths someone locked"],
  [{ kind: "mergeTime" }, "Blocked: it may not be merged at this time"],
  [{ kind: "notOpen" }, "Blocked: it is not open"],
  [{ kind: "sourceBranch" }, "Blocked: its source branch is missing or has no commits"],
  [{ kind: "securityPolicies" }, "Blocked: security policies are not satisfied"],
  [{ kind: "securityPipelines" }, "Blocked: security policy pipelines must pass"],
  [{ kind: "titleRule" }, "Blocked: its title does not match the project's rule"],
  [{ kind: "other", status: "MERGE_TRAIN_STUCK" }, 'Blocked: GitLab says "MERGE_TRAIN_STUCK"'],
])("a row blocked by %j says why, with the blocked icon", (reason, text) => {
  const blocked: Readiness = { kind: "blocked", reason };
  expect(readinessText(blocked)).toBe(text);
  expect(readinessIcon(blocked)).toBe("circle-slash");
});

test.each<[Readiness, string, ReadinessIcon]>([
  [{ kind: "ready" }, "Ready to merge", "circle-check"],
  [{ kind: "needsRebase" }, "Needs a rebase", "git-compare-arrows"],
  [{ kind: "checking" }, "GitLab is still checking whether it can be merged", "hourglass"],
])("readiness %j has its own words and icon", (readiness, text, icon) => {
  expect(readinessText(readiness)).toBe(text);
  expect(readinessIcon(readiness)).toBe(icon);
});

test("a row yamt merged cleanly says so in its own words and icon, not ready's (catches a local check shown as GitLab's ready)", () => {
  const local: Readiness = { kind: "mergesCleanly" };
  const ready: Readiness = { kind: "ready" };
  expect(readinessText(local)).toBe(
    "No conflicts (checked locally). GitLab has not checked the rest yet",
  );
  expect(readinessIcon(local)).toBe("circle-dashed-check");
  expect(readinessText(local)).not.toBe(readinessText(ready));
  expect(readinessIcon(local)).not.toBe(readinessIcon(ready));
});

type ConflictCount = Extract<Readiness, { kind: "conflicts" }>["count"];
type NotCountedKind = Extract<ConflictCount, { kind: "notCounted" }>["why"]["kind"];

const CHECKING: ConflictCount = { kind: "notCounted", why: { kind: "checking" } };

const FIVE_PATHS = [
  "src/board/card.ts",
  "src/board/column.ts",
  "src/board/lane.ts",
  "src/api/tasks.ts",
  "docs/board.md",
];

function conflicts(also: readonly BlockedReason[], count: ConflictCount): Readiness {
  return { kind: "conflicts", also, count };
}

function counts(
  lines: { added: number; deleted: number; conflicting: number },
  paths: readonly string[],
  more: { morePaths: number; notText: number },
): ConflictCount {
  return { kind: "counted", lines, paths, ...more };
}

test("a counted conflict lists its line counts, its five paths, the paths beyond them and the files not counted (catches the files' total missing the paths beyond the five)", () => {
  const count = counts({ added: 12, deleted: 3, conflicting: 8 }, FIVE_PATHS, {
    morePaths: 2,
    notText: 2,
  });
  expect(readinessText(conflicts([], count))).toBe(
    [
      "Has conflicts",
      "To resolve: 12 lines added, 3 removed, 8 conflict lines",
      "7 conflicting files:",
      ...FIVE_PATHS,
      "and 2 more",
      "2 files not counted: not text",
    ].join("\n"),
  );
});

test("exactly five paths and none beyond have no 'more' line (catches 'and 0 more')", () => {
  const count = counts({ added: 2, deleted: 0, conflicting: 6 }, FIVE_PATHS, {
    morePaths: 0,
    notText: 0,
  });
  expect(readinessText(conflicts([], count))).toBe(
    [
      "Has conflicts",
      "To resolve: 2 lines added, 0 removed, 6 conflict lines",
      "5 conflicting files:",
      ...FIVE_PATHS,
    ].join("\n"),
  );
});

test("one of each count reads in the singular, and 'removed' never changes (catches '1 lines added', '1 conflicting files:')", () => {
  const count = counts({ added: 1, deleted: 1, conflicting: 1 }, ["src/board/card.ts"], {
    morePaths: 0,
    notText: 1,
  });
  expect(readinessText(conflicts([], count))).toBe(
    [
      "Has conflicts",
      "To resolve: 1 line added, 1 removed, 1 conflict line",
      "1 conflicting file:",
      "src/board/card.ts",
      "1 file not counted: not text",
    ].join("\n"),
  );
});

test("no file left out as not text leaves no not-text line, also when paths lie beyond the five (catches '0 files not counted')", () => {
  const count = counts({ added: 0, deleted: 4, conflicting: 2 }, ["a.ts"], {
    morePaths: 1,
    notText: 0,
  });
  expect(readinessText(conflicts([], count))).toBe(
    [
      "Has conflicts",
      "To resolve: 0 lines added, 4 removed, 2 conflict lines",
      "2 conflicting files:",
      "a.ts",
      "and 1 more",
    ].join("\n"),
  );
});

test("a count naming no file says git names none instead of zero counts (catches '0 conflicting files:')", () => {
  const count = counts({ added: 0, deleted: 0, conflicting: 0 }, [], { morePaths: 0, notText: 0 });
  expect(readinessText(conflicts([], count))).toBe("Has conflicts\ngit names no conflicting file");
});

test("only paths beyond the five still list the counts (catches the files' total read from the paths alone)", () => {
  const count = counts({ added: 3, deleted: 1, conflicting: 2 }, [], { morePaths: 3, notText: 0 });
  expect(readinessText(conflicts([], count))).toBe(
    [
      "Has conflicts",
      "To resolve: 3 lines added, 1 removed, 2 conflict lines",
      "3 conflicting files:",
      "and 3 more",
    ].join("\n"),
  );
});

test("line 1 keeps its other blocker above the counts (catches the counts replacing 'Also blocked')", () => {
  const count = counts({ added: 1, deleted: 2, conflicting: 4 }, ["a.ts"], {
    morePaths: 0,
    notText: 0,
  });
  expect(readinessText(conflicts([{ kind: "discussions" }], count))).toBe(
    [
      "Has conflicts. Also blocked: discussions are unresolved",
      "To resolve: 1 line added, 2 removed, 4 conflict lines",
      "1 conflicting file:",
      "a.ts",
    ].join("\n"),
  );
});

test("a conflicting row's two blockers are joined by a semicolon, in GitLab's order", () => {
  const readiness = conflicts([{ kind: "pipelineMustPass" }, { kind: "draft" }], CHECKING);
  expect(readinessText(readiness).split("\n")[0]).toBe(
    "Has conflicts. Also blocked: the pipeline must pass; it is a draft",
  );
});

test("an unknown blocker beside a conflict quotes GitLab's word", () => {
  const readiness = conflicts([{ kind: "other", status: "MERGE_TRAIN_STUCK" }], CHECKING);
  expect(readinessText(readiness).split("\n")[0]).toBe(
    'Has conflicts. Also blocked: GitLab says "MERGE_TRAIN_STUCK"',
  );
});

test("a conflict GitLab found and yamt has not counted yet says yamt is still merging it (catches a missing count shown as a failure)", () => {
  expect(readinessText(conflicts([], CHECKING))).toBe(
    "Has conflicts\nyamt is still merging it to count its lines",
  );
});

test.each<[NotCountedKind, string]>([
  ["checking", "yamt is still merging it to count its lines"],
  ["gitTooOld", "yamt could not count its lines: git 2.38 or newer is needed"],
  ["noRemote", "yamt could not count its lines: no remote of this checkout is the GitLab project"],
  ["remoteUnreachable", "yamt could not count its lines: the remote could not be reached"],
  [
    "commitsUnknown",
    "yamt could not count its lines: GitLab or the remote does not name its latest commit",
  ],
  ["headMoved", "yamt could not count its lines: its branch changed since GitLab last looked"],
  ["fetchFailed", "yamt could not count its lines: its commits could not be fetched"],
  ["gitFailed", "yamt could not count its lines: git could not merge or read it"],
  ["tooSlow", "yamt could not count its lines: merging and counting took too long"],
])(
  "a conflict not counted because of %s says why on line 2 (catches one reason's words lost)",
  (kind, words) => {
    const readiness = conflicts([], { kind: "notCounted", why: { kind } });
    expect(readinessText(readiness)).toBe(`Has conflicts\n${words}`);
  },
);

test.each<ConflictCount>([
  CHECKING,
  { kind: "notCounted", why: { kind: "tooSlow" } },
  counts({ added: 1, deleted: 1, conflicting: 1 }, ["a.ts"], { morePaths: 0, notText: 0 }),
  counts({ added: 0, deleted: 0, conflicting: 0 }, [], { morePaths: 0, notText: 0 }),
])("a conflicting row keeps the conflict icon whatever its count (%j)", (count) => {
  expect(readinessIcon(conflicts([], count))).toBe("git-merge-conflict");
  expect(readinessIcon(conflicts([{ kind: "draft" }], count))).toBe("git-merge-conflict");
});

test("a checked row replaces only its own row's readiness and keeps the row and the order (catches another row or field changed)", () => {
  const rows: { iid: number; title: string; readiness: Readiness }[] = [
    { iid: 640, title: "newest", readiness: conflicts([], CHECKING) },
    { iid: 638, title: "older", readiness: { kind: "checking" } },
  ];
  expect(rechecked(rows, { iid: 640, readiness: { kind: "mergesCleanly" } })).toEqual([
    { iid: 640, title: "newest", readiness: { kind: "mergesCleanly" } },
    { iid: 638, title: "older", readiness: { kind: "checking" } },
  ]);
});

test("a checked row whose iid is not listed changes nothing", () => {
  const rows: { iid: number; readiness: Readiness }[] = [
    { iid: 640, readiness: { kind: "ready" } },
  ];
  expect(rechecked(rows, { iid: 1, readiness: { kind: "mergesCleanly" } })).toEqual(rows);
});
