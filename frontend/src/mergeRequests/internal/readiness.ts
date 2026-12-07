import { counted } from "./size";

type NamedReason =
  | "draft"
  | "discussions"
  | "approvals"
  | "pipelineMustPass"
  | "pipelineRunning"
  | "changesRequested"
  | "dependencies"
  | "statusChecks"
  | "jiraIssue"
  | "lockedFiles"
  | "lockedPaths"
  | "mergeTime"
  | "notOpen"
  | "sourceBranch"
  | "securityPolicies"
  | "securityPipelines"
  | "titleRule";

export type BlockedReason =
  | { readonly kind: NamedReason }
  | { readonly kind: "other"; readonly status: string };

type NotCountedReason = {
  readonly kind:
    | "checking"
    | "gitTooOld"
    | "noRemote"
    | "remoteUnreachable"
    | "commitsUnknown"
    | "headMoved"
    | "fetchFailed"
    | "gitFailed"
    | "tooSlow";
};

type LineCounts = {
  readonly added: number;
  readonly deleted: number;
  readonly conflicting: number;
};

type CountedConflicts = {
  readonly kind: "counted";
  readonly lines: LineCounts;
  readonly paths: readonly string[];
  readonly morePaths: number;
  readonly notText: number;
};

type ConflictCount =
  | CountedConflicts
  | { readonly kind: "notCounted"; readonly why: NotCountedReason };

export type Readiness =
  | { readonly kind: "ready" }
  | {
      readonly kind: "conflicts";
      readonly also: readonly BlockedReason[];
      readonly count: ConflictCount;
    }
  | { readonly kind: "needsRebase" }
  | { readonly kind: "checking" }
  | { readonly kind: "blocked"; readonly reason: BlockedReason }
  | { readonly kind: "mergesCleanly" };

export type ReadinessIcon =
  | "circle-check"
  | "git-merge-conflict"
  | "git-compare-arrows"
  | "hourglass"
  | "circle-slash"
  | "circle-dashed-check";

const REASON_TEXTS: Readonly<Record<NamedReason, string>> = {
  draft: "it is a draft",
  discussions: "discussions are unresolved",
  approvals: "approvals are missing",
  pipelineMustPass: "the pipeline must pass",
  pipelineRunning: "the pipeline is still running",
  changesRequested: "a reviewer requested changes",
  dependencies: "merge requests it depends on must be merged first",
  statusChecks: "status checks must pass",
  jiraIssue: "the title or description must name a Jira issue",
  lockedFiles: "it changes LFS files someone locked",
  lockedPaths: "it changes paths someone locked",
  mergeTime: "it may not be merged at this time",
  notOpen: "it is not open",
  sourceBranch: "its source branch is missing or has no commits",
  securityPolicies: "security policies are not satisfied",
  securityPipelines: "security policy pipelines must pass",
  titleRule: "its title does not match the project's rule",
};

const ICONS: Readonly<Record<Readiness["kind"], ReadinessIcon>> = {
  ready: "circle-check",
  conflicts: "git-merge-conflict",
  needsRebase: "git-compare-arrows",
  checking: "hourglass",
  blocked: "circle-slash",
  mergesCleanly: "circle-dashed-check",
};

const NOT_COUNTED = "yamt could not count its lines: ";

const NOT_COUNTED_TEXTS: Readonly<Record<NotCountedReason["kind"], string>> = {
  checking: "yamt is still merging it to count its lines",
  gitTooOld: `${NOT_COUNTED}git 2.38 or newer is needed`,
  noRemote: `${NOT_COUNTED}no remote of this checkout is the GitLab project`,
  remoteUnreachable: `${NOT_COUNTED}the remote could not be reached`,
  commitsUnknown: `${NOT_COUNTED}GitLab or the remote does not name its latest commit`,
  headMoved: `${NOT_COUNTED}its branch changed since GitLab last looked`,
  fetchFailed: `${NOT_COUNTED}its commits could not be fetched`,
  gitFailed: `${NOT_COUNTED}git could not merge or read it`,
  tooSlow: `${NOT_COUNTED}merging and counting took too long`,
};

function reasonText(reason: BlockedReason): string {
  return reason.kind === "other" ? `GitLab says "${reason.status}"` : REASON_TEXTS[reason.kind];
}

function countedLines(count: CountedConflicts): string[] {
  const files = count.paths.length + count.morePaths;
  if (files === 0) {
    return ["git names no conflicting file"];
  }
  const { added, deleted, conflicting } = count.lines;
  return [
    `To resolve: ${counted(added, "line added", "lines added")}, ${deleted} removed, ${counted(conflicting, "conflict line", "conflict lines")}`,
    `${counted(files, "conflicting file", "conflicting files")}:`,
    ...count.paths,
    ...(count.morePaths > 0 ? [`and ${count.morePaths} more`] : []),
    ...(count.notText > 0
      ? [`${counted(count.notText, "file not counted", "files not counted")}: not text`]
      : []),
  ];
}

function conflictsText(also: readonly BlockedReason[], count: ConflictCount): string {
  const first =
    also.length === 0
      ? "Has conflicts"
      : `Has conflicts. Also blocked: ${also.map(reasonText).join("; ")}`;
  const lines =
    count.kind === "counted" ? countedLines(count) : [NOT_COUNTED_TEXTS[count.why.kind]];
  return [first, ...lines].join("\n");
}

export function readinessText(readiness: Readiness): string {
  switch (readiness.kind) {
    case "ready":
      return "Ready to merge";
    case "conflicts":
      return conflictsText(readiness.also, readiness.count);
    case "needsRebase":
      return "Needs a rebase";
    case "checking":
      return "GitLab is still checking whether it can be merged";
    case "blocked":
      return `Blocked: ${reasonText(readiness.reason)}`;
    case "mergesCleanly":
      return "No conflicts (checked locally). GitLab has not checked the rest yet";
    default: {
      const _exhaustive: never = readiness;
      return _exhaustive;
    }
  }
}

export function readinessIcon(readiness: Readiness): ReadinessIcon {
  return ICONS[readiness.kind];
}

export function rechecked<R extends { readonly iid: number; readonly readiness: Readiness }>(
  rows: readonly R[],
  checked: Pick<R, "iid" | "readiness">,
): readonly R[] {
  return rows.map((row) =>
    row.iid === checked.iid ? { ...row, readiness: checked.readiness } : row,
  );
}
