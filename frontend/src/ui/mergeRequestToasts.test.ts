import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { isMergeRequestIid, type MergeRequestIid, type MergeRequestRow } from "../ipc";
import { createToasts, type Toasts } from "./mergeRequestToasts";

const SUCCESS_SHOWN_MS = 2_000;
const REFUSAL_SHOWN_MS = 5_000;

function iid(value: number): MergeRequestIid {
  if (!isMergeRequestIid(value)) {
    throw new Error(`not an iid: ${value}`);
  }
  return value;
}

function titled(value: number): Pick<MergeRequestRow, "iid" | "title"> {
  return { iid: iid(value), title: `Title of ${value}` };
}

function toasts(rows: readonly Pick<MergeRequestRow, "iid" | "title">[] = []): Toasts {
  return createToasts(() => rows);
}

function shown(live: Toasts): [number, string, boolean][] {
  return live.toasts.value.map((toast) => [toast.iid, toast.text, toast.refused]);
}

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

test("a toast carries its row's title, read when shown; a row not listed has none", () => {
  const live = toasts([titled(640)]);
  live.show({ iid: iid(640), text: "merging", refused: false });
  live.show({ iid: iid(639), text: "gone", refused: true });
  expect(live.toasts.value.map((toast) => [toast.iid, toast.title])).toEqual([
    [640, "Title of 640"],
    [639, ""],
  ]);
});

test("a message for the same merge request replaces its toast, newest last (catches a pile of stale toasts)", () => {
  const live = toasts();
  live.show({ iid: iid(640), text: "first", refused: true });
  live.show({ iid: iid(639), text: "other", refused: true });
  live.show({ iid: iid(640), text: "second", refused: true });
  expect(shown(live)).toEqual([
    [639, "other", true],
    [640, "second", true],
  ]);
  const ids = live.toasts.value.map((toast) => toast.id);
  expect(new Set(ids).size).toBe(ids.length);
});

test("a fifth toast drops the oldest (catches no cap or the newest dropped)", () => {
  const live = toasts();
  for (const value of [601, 602, 603, 604, 605]) {
    live.show({ iid: iid(value), text: `t${value}`, refused: true });
  }
  expect(live.toasts.value.map((toast) => toast.iid)).toEqual([602, 603, 604, 605]);
});

test("a success closes by itself after 2 s, a refusal after 5 s (catches a missing, early or swapped timer)", () => {
  const live = toasts();
  live.show({ iid: iid(640), text: "merging", refused: false });
  live.show({ iid: iid(639), text: "refused", refused: true });
  vi.advanceTimersByTime(SUCCESS_SHOWN_MS - 1);
  expect(shown(live)).toHaveLength(2);
  vi.advanceTimersByTime(1);
  expect(shown(live)).toEqual([[639, "refused", true]]);
  vi.advanceTimersByTime(REFUSAL_SHOWN_MS - SUCCESS_SHOWN_MS - 1);
  expect(shown(live)).toEqual([[639, "refused", true]]);
  vi.advanceTimersByTime(1);
  expect(shown(live)).toEqual([]);
  expect(vi.getTimerCount()).toBe(0);
});

test("dismiss closes only its toast and clears its timer, a refusal's too", () => {
  const live = toasts();
  live.show({ iid: iid(640), text: "merging", refused: false });
  live.show({ iid: iid(639), text: "refused", refused: true });
  const [first, second] = live.toasts.value;
  if (first === undefined || second === undefined) {
    throw new Error("two toasts shown");
  }
  live.dismiss(first.id);
  expect(shown(live)).toEqual([[639, "refused", true]]);
  expect(vi.getTimerCount()).toBe(1);
  live.dismiss(second.id);
  expect(shown(live)).toEqual([]);
  expect(vi.getTimerCount()).toBe(0);
});

test("a replaced or dropped toast's timer is cleared, so it never closes its successor", () => {
  const live = toasts();
  live.show({ iid: iid(640), text: "merging", refused: false });
  vi.advanceTimersByTime(SUCCESS_SHOWN_MS / 2);
  live.show({ iid: iid(640), text: "again", refused: false });
  expect(vi.getTimerCount()).toBe(1);
  vi.advanceTimersByTime(SUCCESS_SHOWN_MS / 2);
  expect(shown(live)).toEqual([[640, "again", false]]);
  vi.advanceTimersByTime(SUCCESS_SHOWN_MS / 2);
  expect(shown(live)).toEqual([]);

  live.show({ iid: iid(639), text: "refused", refused: true });
  vi.advanceTimersByTime(REFUSAL_SHOWN_MS - 1);
  live.show({ iid: iid(639), text: "refused again", refused: true });
  expect(vi.getTimerCount()).toBe(1);
  vi.advanceTimersByTime(1);
  expect(shown(live)).toEqual([[639, "refused again", true]]);

  for (const value of [601, 602, 603, 604]) {
    live.show({ iid: iid(value), text: `t${value}`, refused: true });
  }
  expect(live.toasts.value.map((toast) => toast.iid)).toEqual([601, 602, 603, 604]);
  expect(vi.getTimerCount()).toBe(4);
});
