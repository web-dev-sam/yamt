import { afterEach, expect, test, vi } from "vitest";

import { createFixtureCompareSource, log, type TabId } from "../ipc";
import { logProblem, type Problem } from "./problem";

const TAB = await openedTab();

async function openedTab(): Promise<TabId> {
  const reply = await createFixtureCompareSource(log, "", {}).openCompare();
  if (!reply.ok) {
    throw new Error("the fixture opened no tab");
  }
  return reply.value.list.shown;
}

afterEach(() => {
  vi.restoreAllMocks();
});

function logged(problem: Problem): string[] {
  const lines: string[] = [];
  for (const level of ["info", "error"] as const) {
    vi.spyOn(console, level).mockImplementation((line: string) => {
      lines.push(line);
    });
  }
  logProblem(problem);
  return lines;
}

test.each([
  [
    { action: "tabs", cause: { kind: "UnknownTab", tab: 3 } },
    '[error] store.tabs_failed {kind: "UnknownTab", tab: 3}',
  ],
  [
    { action: "loadTab", name: "Compare 2", cause: { kind: "WorkerStopped" } },
    '[error] store.loadTab_failed {name: "Compare 2", kind: "WorkerStopped"}',
  ],
  [
    {
      action: "saveTab",
      tab: TAB,
      column: "right",
      name: "Compare 2",
      cause: { kind: "ColumnTooLarge", limit: 8 },
    },
    '[error] store.saveTab_failed {name: "Compare 2", kind: "ColumnTooLarge", limit: 8}',
  ],
] satisfies [Problem, string][])(
  "a failed compare call is logged with the tab's name and the cause: %o (catches a log line without its tab)",
  (problem, line) => {
    expect(logged(problem)).toEqual([line]);
  },
);

test("a settings failure logs its cause, and only the file's path for key problems (catches a log line without the cause)", () => {
  expect(
    logged({ action: "settings", cause: { kind: "Unexpected", message: "ipc gone" } }),
  ).toEqual(['[error] store.settings_failed {kind: "Unexpected", message: "ipc gone"}']);
  vi.restoreAllMocks();
  expect(
    logged({
      action: "settings",
      cause: { kind: "Keys", path: "/home/me/settings.json", problems: [] },
    }),
  ).toEqual(['[error] store.settings_failed {kind: "Keys", path: "/home/me/settings.json"}']);
});

test("a failed openRange logs its cause under its own event (catches a log line without the cause)", () => {
  expect(logged({ action: "openRange", cause: { kind: "Git", message: "bad revision" } })).toEqual([
    '[error] store.openRange_failed {kind: "Git", message: "bad revision"}',
  ]);
});

test("a failed thread call logs its step and cause (catches a log line without the step)", () => {
  expect(logged({ action: "threads", step: "queue", cause: { kind: "EmptyMessage" } })).toEqual([
    '[error] store.threads_failed {step: "queue", kind: "EmptyMessage"}',
  ]);
});

test("a failed Reviewed call logs its step, its file when it has one, and its cause", () => {
  const cause = { kind: "WorkerStopped" } as const;
  expect(logged({ action: "reviewed", step: "mark", path: "src/a.ts", cause })).toEqual([
    '[error] store.reviewed_failed {step: "mark", path: "src/a.ts", kind: "WorkerStopped"}',
  ]);
  expect(logged({ action: "reviewed", step: "list", path: null, cause })).toEqual([
    '[error] store.reviewed_failed {step: "list", kind: "WorkerStopped"}',
  ]);
});

test("a failed AI call logs its step and cause (catches a log line without the step)", () => {
  expect(logged({ action: "ai", step: "discard", cause: { kind: "AiOff" } })).toEqual([
    '[error] store.ai_failed {step: "discard", kind: "AiOff"}',
  ]);
});

test("the page asked for without a project logs why under its own event", () => {
  expect(
    logged({ action: "openMergeRequests", why: { kind: "folderGone", folder: "/home/sam/gone" } }),
  ).toEqual([
    '[info] store.mergeRequests_without_project {kind: "folderGone", folder: "/home/sam/gone"}',
  ]);
});

test("a failed merge-request call logs its step and cause (catches a log line without the step)", () => {
  expect(
    logged({ action: "mergeRequests", step: "open", cause: { kind: "WorkerStopped" } }),
  ).toEqual(['[error] store.mergeRequests_failed {step: "open", kind: "WorkerStopped"}']);
});

test("a failed push logs its branch and cause under its own event (catches a push filed as a continue)", () => {
  expect(
    logged({ action: "push", branch: "feature/due-dates", cause: { kind: "WorkerStopped" } }),
  ).toEqual(['[error] store.push_failed {branch: "feature/due-dates", kind: "WorkerStopped"}']);
});

test("a failed close of the ended merge logs the merge and cause under its own event, never a push", () => {
  const merge = {
    branch: "feature/due-dates",
    target: "main",
    returnTo: null,
    branchBefore: { kind: "movedFrom", id: "3f1c2a9" },
  } as const;
  const cause = { kind: "WorkerStopped" } as const;
  expect(logged({ action: "closeMerge", merge, cause })).toEqual([
    '[error] store.closeMerge_failed {target: "main", branch: "feature/due-dates", kind: "WorkerStopped"}',
  ]);
  vi.restoreAllMocks();
  expect(logged({ action: "closeMerge", merge: null, cause })).toEqual([
    '[error] store.closeMerge_failed {kind: "WorkerStopped"}',
  ]);
});

test.each(["open", "finish", "save", "take", "reset"] as const)(
  "a failed %s logs the file and the cause (catches a log line without the path)",
  (action) => {
    expect(logged({ action, path: "a.ts", cause: { kind: "WorkerStopped" } })).toEqual([
      `[error] store.${action}_failed {path: "a.ts", kind: "WorkerStopped"}`,
    ]);
  },
);

test("a stop without files and a refused close are logged as information, not as failures", () => {
  expect(logged({ action: "stopped", operation: null, message: "Stopped at c92a5e1" })).toEqual([
    '[info] store.stopped {operation: "none", message: "Stopped at c92a5e1"}',
  ]);
  vi.restoreAllMocks();
  expect(logged({ action: "stopped", operation: "Rebase", message: "m" })).toEqual([
    '[info] store.stopped {operation: "Rebase", message: "m"}',
  ]);
  vi.restoreAllMocks();
  expect(logged({ action: "close" })).toEqual([
    '[info] store.close_refused {reason: "git_running"}',
  ]);
});
