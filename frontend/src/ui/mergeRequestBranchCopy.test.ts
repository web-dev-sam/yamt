import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { effectScope, shallowRef } from "vue";

import { log } from "../ipc";
import { useBranchCopy } from "./mergeRequestBranchCopy";
import { COPY_FAILED_WORD } from "./rangeText";

const SHOWN_MS = 2_000;
const BRANCH = "639-show-overdue-cards-in-red";

const writeText = vi.fn<(text: string) => Promise<void>>();

vi.hoisted(() => {
  vi.stubGlobal("document", { createElement: () => ({}) });
  vi.stubGlobal("window", new EventTarget());
});

beforeEach(() => {
  vi.useFakeTimers();
  writeText.mockReset();
  writeText.mockResolvedValue(undefined);
  vi.stubGlobal("navigator", { clipboard: { writeText } });
  vi.spyOn(log, "warn").mockImplementation(() => undefined);
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

function mounted(branch: () => string) {
  const scope = effectScope();
  const copy = scope.run(() => useBranchCopy(branch));
  if (copy === undefined) {
    throw new Error("the scope ran nothing");
  }
  return { scope, ...copy };
}

function shown(copy: {
  readonly outcome: { readonly value: string };
  readonly title: { readonly value: string };
}): [string, string] {
  return [copy.outcome.value, copy.title.value];
}

test("a copy writes the bare branch, shows Copied for two seconds, then the copy words again", async () => {
  const copy = mounted(() => BRANCH);
  expect(shown(copy)).toEqual(["ready", `Copy source branch name: ${BRANCH}`]);

  await copy.copy();
  expect(writeText.mock.calls).toEqual([[BRANCH]]);
  expect(shown(copy)).toEqual(["copied", `Copied ${BRANCH}`]);
  vi.advanceTimersByTime(SHOWN_MS - 1);
  expect(copy.outcome.value).toBe("copied");
  vi.advanceTimersByTime(1);
  expect(shown(copy)).toEqual(["ready", `Copy source branch name: ${BRANCH}`]);
  expect(log.warn).not.toHaveBeenCalled();
});

test("a second copy while Copied shows restarts the two seconds", async () => {
  const copy = mounted(() => BRANCH);
  await copy.copy();
  vi.advanceTimersByTime(SHOWN_MS / 2);
  await copy.copy();
  vi.advanceTimersByTime(SHOWN_MS - 1);
  expect(copy.outcome.value).toBe("copied");
  vi.advanceTimersByTime(1);
  expect(copy.outcome.value).toBe("ready");
  expect(writeText).toHaveBeenCalledTimes(2);
});

test("a refused clipboard shows Copy failed for two seconds and logs it", async () => {
  writeText.mockRejectedValue(new Error("not allowed"));
  const copy = mounted(() => BRANCH);

  await copy.copy();
  expect(shown(copy)).toEqual(["failed", COPY_FAILED_WORD]);
  expect(log.warn).toHaveBeenCalledWith("mergeRequests.copy_branch_failed");
  vi.advanceTimersByTime(SHOWN_MS - 1);
  expect(copy.outcome.value).toBe("failed");
  vi.advanceTimersByTime(1);
  expect(shown(copy)).toEqual(["ready", `Copy source branch name: ${BRANCH}`]);
});

test("the words follow the row's branch, and stopping the scope clears the pending timer", async () => {
  const branch = shallowRef(BRANCH);
  const copy = mounted(() => branch.value);
  expect(vi.getTimerCount()).toBe(0);
  await copy.copy();
  branch.value = "week-view";
  expect(copy.title.value).toBe("Copied week-view");

  expect(vi.getTimerCount()).toBe(1);
  copy.scope.stop();
  expect(vi.getTimerCount()).toBe(0);
});
