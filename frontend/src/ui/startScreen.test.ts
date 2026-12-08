import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { shallowRef } from "vue";

import {
  createFixtureCompareSource,
  log,
  type GitLabProject,
  type NoProject,
  type SourceResult,
} from "../ipc";
import { createMergeRequests } from "./mergeRequests";
import type { Problem } from "./problem";
import type { Screen } from "./screen";
import { openAtStart, startScreenOf, type StartScreen } from "./startScreen";

const FOUND: GitLabProject = { kind: "found", repository: "/home/sam/taskboard/.git" };
const STOPPED = { kind: "WorkerStopped" } as const;
const WHYS: readonly NoProject[] = [
  { kind: "notRemembered" },
  { kind: "folderGone", folder: "/home/sam/gone" },
  { kind: "notOnGitLab", folder: "/home/sam/notes" },
];

beforeEach(() => {
  vi.spyOn(console, "info").mockImplementation(() => undefined);
  vi.spyOn(console, "error").mockImplementation(() => undefined);
});

afterEach(() => {
  vi.restoreAllMocks();
});

async function started(
  answer: SourceResult<GitLabProject>,
  screen: StartScreen,
): Promise<{ readonly reported: readonly Problem[]; readonly shown: Screen }> {
  const shown = shallowRef<Screen>({ kind: "files" });
  const sliceProblems: Problem[] = [];
  const mergeRequests = createMergeRequests({
    source: { ...createFixtureCompareSource(log, "", {}), findGitLabProject: async () => answer },
    screen: shown,
    report: (problem) => sliceProblems.push(problem),
    discussionDetails: () => "off",
  });
  const reported: Problem[] = [];
  await openAtStart(mergeRequests, screen, (problem) => {
    reported.push(problem);
  });
  return { reported: [...sliceProblems, ...reported], shown: shown.value };
}

test("only the marker mergeRequests starts a window on its merge-request page (catches any other value read as --mr)", () => {
  expect(startScreenOf("mergeRequests")).toBe("mergeRequests");
  expect(startScreenOf(undefined)).toBe("files");
  expect(startScreenOf(null)).toBe("files");
  expect(startScreenOf("")).toBe("files");
  expect(startScreenOf("mergerequests")).toBe("files");
});

test("asked_for_the_page_without_a_project_the_window_says_why", async () => {
  for (const why of WHYS) {
    const start = await started({ ok: true, value: { kind: "none", why } }, "mergeRequests");
    expect(start.reported).toEqual([{ action: "openMergeRequests", why }]);
    expect(start.shown).toEqual({ kind: "files" });
  }
});

test("a_files_start_without_a_project_reports_nothing", async () => {
  for (const why of WHYS) {
    const start = await started({ ok: true, value: { kind: "none", why } }, "files");
    expect(start.reported).toEqual([]);
    expect(start.shown).toEqual({ kind: "files" });
  }
});

test("a_found_project_opens_the_page_and_reports_nothing", async () => {
  const start = await started({ ok: true, value: FOUND }, "mergeRequests");
  expect(start.reported).toEqual([]);
  expect(start.shown).toEqual({ kind: "mergeRequests" });

  const files = await started({ ok: true, value: FOUND }, "files");
  expect(files.shown).toEqual({ kind: "files" });
});

test("a_failed_find_reports_only_its_own_problem", async () => {
  const start = await started({ ok: false, failure: STOPPED }, "mergeRequests");
  expect(start.reported).toEqual([{ action: "mergeRequests", step: "find", cause: STOPPED }]);
  expect(start.shown).toEqual({ kind: "files" });
});
