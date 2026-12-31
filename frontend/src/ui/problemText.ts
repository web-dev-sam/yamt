import { keyLabel, type KeyProblem, type MergeView } from "../ipc";
import { columnLimitText } from "./compareText";
import { ACTION_NAMES } from "./keyText";
import { noProjectText } from "./noProjectText";
import { continueAction, mergeOfText, operationName } from "./operationText";
import type {
  AiAttempt,
  MergeRequestStep,
  Problem,
  ProblemCause,
  ReviewedStep,
  ThreadStep,
} from "./problem";

type CausedProblem = Exclude<Problem, { action: "stopped" | "close" | "openMergeRequests" }>;

type SteppedProblem = Extract<
  CausedProblem,
  { action: "threads" | "ai" | "mergeRequests" | "reviewed" }
>;

type UnsupportedReason = Extract<ProblemCause, { kind: "Unsupported" }>["reason"];

type Cause = CausedProblem["cause"];

type FixedKind =
  | "NoConfigFolder"
  | "MergeAborted"
  | "UnknownTab"
  | "UnknownRangeFile"
  | "WorkerStopped"
  | "UnknownThread"
  | "UnknownMessage"
  | "EmptyMessage"
  | "NotANote"
  | "MessagePending"
  | "SendRunning"
  | "AiOff";

const AT_POSITION = /^(.*) at line (\d+) column (\d+)$/s;

const OPERATION_STATE_WORDS: Readonly<
  Record<"StopMovedOn" | "GitRunning" | "MergeFinished" | "NoOperation", string>
> = {
  StopMovedOn: "The operation moved on; the list is being read again.",
  GitRunning: "Git is still running; try again when it is done.",
  MergeFinished: "The operation is finished.",
  NoOperation: "Git has no operation to continue or abort.",
};

const FIXED_REASONS: Readonly<Record<FixedKind, string>> = {
  NoConfigFolder: "this system has no config folder to keep it in.",
  MergeAborted: "the merge was aborted.",
  UnknownTab: "that tab was closed.",
  UnknownRangeFile: "that file is not part of this range.",
  WorkerStopped: "yamt's worker stopped; try again.",
  UnknownThread: "that thread is not on a file of this range.",
  UnknownMessage: "that message is not on a file of this range.",
  EmptyMessage: "the message is empty.",
  MessagePending: "that message is already pending on GitLab.",
  NotANote: "that message is an AI answer; only your own comments can be changed.",
  SendRunning: "a send to GitLab is still running; try again when it is done.",
  AiOff: "the AI is off; turn it on in Settings, then open the window again.",
};

const THREAD_STEP_WORDS: Readonly<Record<ThreadStep, string>> = {
  list: "Could not load the threads",
  add: "Could not add the thread",
  note: "Could not add the note",
  queue: "Could not queue the message",
  unqueue: "Could not unqueue the message",
  edit: "Could not edit the comment",
  delete: "Could not delete the comment",
  check: "Could not check GitLab",
  send: "Could not send to GitLab",
  session: "Could not store the AI's conversation",
  answer: "Could not store the AI's answer",
};

const AI_ATTEMPT_WORDS: Readonly<Record<AiAttempt, string>> = {
  ask: "The AI could not answer",
  diff: "Could not show the diff",
  discard: "The AI's checkout could not be removed",
};

const MERGE_REQUEST_STEP_WORDS: Readonly<Record<MergeRequestStep, string>> = {
  find: "Could not look for the GitLab project",
  list: "Could not list the merge requests",
  open: "Could not open the merge request's changes",
  job: "Could not open the job's page",
  jobLog: "Could not read the job's log",
  mergeRequest: "Could not open the merge request's page",
  resolve: "Could not resolve the merge request's conflicts",
  continue: "Could not continue the merge request's merge",
  localMerge: "Could not check for an unfinished merge",
  rerequestReview: "Could not re-request the review",
  discussions: "Could not read the discussions",
  activity: "Could not read the activity",
  discussion: "Could not open the comment's page",
  searchPeople: "Could not search people",
  changePeople: "Could not change the merge request's people",
  description: "Could not read the description",
  link: "Could not open the link",
  links: "Could not read the links",
  thread: "Could not read the thread",
  reply: "Could not add the comment",
  draft: "Could not add the review comment",
  resolveThread: "Could not resolve the thread",
  unresolveThread: "Could not unresolve the thread",
  submitReview: "Could not submit the review",
  preview: "Could not preview",
};

const FIXED_ATTEMPT_WORDS: Readonly<
  Record<"list" | "settings" | "tabs" | "openRange" | "search", string>
> = {
  list: "Could not list the conflicted files",
  settings: "Could not use the settings file",
  tabs: "Could not update the tabs",
  openRange: "Could not open the range",
  search: "Search stopped",
};

function closeMergeText(merge: MergeView | null): string {
  return merge === null ? "Could not close the merge" : `Could not close the ${mergeOfText(merge)}`;
}

function reviewedText(step: ReviewedStep, path: string | null): string {
  const file = path ?? "the file";
  switch (step) {
    case "list":
      return "Could not read the Reviewed marks";
    case "mark":
      return `Could not mark ${file} reviewed`;
    case "unmark":
      return `Could not unmark ${file}`;
    case "since":
      return `Could not show what changed in ${file} since the review`;
  }
}

function steppedText(problem: SteppedProblem): string {
  switch (problem.action) {
    case "threads":
      return THREAD_STEP_WORDS[problem.step];
    case "ai":
      return AI_ATTEMPT_WORDS[problem.step];
    case "mergeRequests":
      return MERGE_REQUEST_STEP_WORDS[problem.step];
    case "reviewed":
      return reviewedText(problem.step, problem.path);
  }
}

function attempted(problem: CausedProblem): string {
  switch (problem.action) {
    case "open":
      return `Could not open ${problem.path}`;
    case "finish":
      return `Could not mark ${problem.path} as resolved`;
    case "save":
      return `Could not save ${problem.path}`;
    case "take":
      return `Could not resolve ${problem.path} with one side`;
    case "reset":
      return `Could not reset ${problem.path}`;
    case "abort":
      return `Could not abort the ${operationName(problem.operation)}`;
    case "continue": {
      const { verb, object } = continueAction(problem.operation);
      return `Could not ${verb.toLowerCase()} ${object}`;
    }
    case "push":
      return `Could not push ${problem.branch}`;
    case "closeMerge":
      return closeMergeText(problem.merge);
    case "list":
    case "settings":
    case "tabs":
    case "openRange":
    case "search":
      return FIXED_ATTEMPT_WORDS[problem.action];
    case "loadTab":
      return `Could not load ${problem.name}`;
    case "saveTab":
      return `Could not save ${problem.name}`;
    case "threads":
    case "ai":
    case "mergeRequests":
    case "reviewed":
      return steppedText(problem);
  }
}

function unsupportedBecause(reason: UnsupportedReason): string {
  switch (reason) {
    case "Binary":
      return "it is a binary file";
    case "NonUtf8":
      return "it is not UTF-8 text";
    case "TooLarge":
      return "it is larger than 8 MiB";
    case "LocalDeleted":
      return "it was deleted in your branch";
    case "RemoteDeleted":
      return "it was deleted in theirs";
    case "Symlink":
      return "it is a symbolic link";
    case "Submodule":
      return "it is a submodule";
    default: {
      const _exhaustive: never = reason;
      return _exhaustive;
    }
  }
}

// serde_json ends a syntax error with " at line L column C" (serde_json src/error.rs Display).
function brokenText(path: string, message: string): string {
  const found = AT_POSITION.exec(message.trim());
  const [, what = message.trim(), line, column] = found ?? [];
  const where = line === undefined ? "" : ` at line ${line}, column ${column}`;
  return `The settings file ${path} has an error${where}: ${what}. Fix it or choose another file.`;
}

function keyProblemText(path: string, problem: KeyProblem, platform: string): string {
  switch (problem.kind) {
    case "unreadable": {
      const name = ACTION_NAMES[problem.action];
      return `The settings file ${path} gives ${name} the key "${problem.text}", which yamt cannot read; ${name} keeps its default keys.`;
    }
    case "twice": {
      const [keeps, loses] = problem.actions.map((action) => ACTION_NAMES[action]);
      return `The settings file ${path} gives ${keyLabel(problem.key, platform)} to both ${keeps} and ${loses}; only ${keeps} uses it.`;
    }
    default: {
      const _exhaustive: never = problem;
      return _exhaustive;
    }
  }
}

function hasFixedReason(cause: Cause): cause is Extract<Cause, { kind: FixedKind }> {
  return Object.hasOwn(FIXED_REASONS, cause.kind);
}

function causedText(problem: CausedProblem, platform: string): string {
  const { cause } = problem;
  if (hasFixedReason(cause)) {
    return `${attempted(problem)}: ${FIXED_REASONS[cause.kind]}`;
  }
  switch (cause.kind) {
    case "Git":
    case "Unexpected":
      return `${attempted(problem)}: ${cause.message.trim()}`;
    case "UnknownPath":
      return `${attempted(problem)}: ${cause.path} is not one of the conflicted files.`;
    case "Unsupported":
      return `${cause.path} cannot be shown in the editor: ${unsupportedBecause(cause.reason)}.`;
    case "WriteFailed":
      return `${attempted(problem)}: writing ${cause.path} failed: ${cause.message.trim()}`;
    case "NotAFile":
      return `${attempted(problem)}: ${cause.path} is not a regular file on disk; nothing was written`;
    case "ReadFailed":
      return `${attempted(problem)}: reading ${cause.path} failed: ${cause.message.trim()}`;
    case "SettingsBroken":
      return brokenText(cause.path, cause.message);
    case "NotAbsolute":
      return `${attempted(problem)}: ${cause.path} is not an absolute path; start it with / or ~/.`;
    case "RemoveFailed":
      return `${attempted(problem)}: removing ${cause.folder} failed: ${cause.message.trim()}`;
    case "StopMovedOn":
    case "GitRunning":
    case "MergeFinished":
    case "NoOperation":
      return OPERATION_STATE_WORDS[cause.kind];
    case "Keys":
      return cause.problems.map((each) => keyProblemText(cause.path, each, platform)).join(" ");
    case "ColumnTooLarge":
      return `${attempted(problem)}: ${columnLimitText(cause.limit)}.`;
  }
}

export function problemText(problem: Problem, platform: string): string {
  if (problem.action === "close") {
    return "Git is still running; close yamt when it is done.";
  }
  if (problem.action === "openMergeRequests") {
    return `Could not open the merge requests: ${noProjectText(problem.why)}`;
  }
  if (problem.action !== "stopped") {
    return causedText(problem, platform);
  }
  const who = problem.operation === null ? "Git" : `The ${operationName(problem.operation)}`;
  return `${who} stopped: ${problem.message.trim()}`;
}
