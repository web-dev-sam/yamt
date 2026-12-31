import { expect, test } from "vitest";

import { toRowActivity } from "./activityDomain";
import type * as Generated from "./bindings";

const AT = "2026-12-30T08:00:00Z";
const NOTE = "https://gitlab.example/x/-/merge_requests/640#note_8001";

test("toRowActivity_brands_the_iid_and_turns_times_into_ms", () => {
  const kept: Generated.Activity[] = [
    { kind: "commits", count: 12, titles: ["a", "b"] },
    { kind: "approved" },
    { kind: "unapproved" },
    { kind: "requestedChanges" },
    { kind: "markedReady" },
    { kind: "markedDraft" },
    { kind: "editedTitle" },
    { kind: "editedDescription" },
    { kind: "reviewers", text: "requested review from @anna" },
    { kind: "assignees", text: "assigned to @ben" },
    { kind: "labels", added: ["ui"], removed: ["bug"] },
    { kind: "comment", role: "started", place: { kind: "overview" }, text: "x", page: null },
    { kind: "resolved", place: { kind: "file", path: "a.ts", line: 4 }, page: NOTE },
  ];
  const raw: Generated.RowActivity = {
    iid: 640,
    answer: { kind: "read", entries: kept.map((what) => ({ at: AT, what })) },
  };

  expect(toRowActivity(raw, 0)).toEqual({
    iid: 640,
    answer: { kind: "read", entries: kept.map((what) => ({ at: Date.parse(AT), what })) },
  });
});

test.each<Generated.ActivityAnswer>([
  { kind: "glabMissing" },
  { kind: "notLoggedIn", detail: "gitlab.example" },
  { kind: "failed", message: "glab: Timeout on MergeRequest.iid" },
])("an answer that is not read comes back as sent: %o", (answer) => {
  expect(toRowActivity({ iid: 7, answer }, 3)).toEqual({ iid: 7, answer });
});

test("a bad entry throws naming its row and entry", () => {
  const raw: Generated.RowActivity = {
    iid: 640,
    answer: {
      kind: "read",
      entries: [
        { at: AT, what: { kind: "approved" } },
        { at: "soon", what: { kind: "approved" } },
      ],
    },
  };

  expect(() => toRowActivity(raw, 2)).toThrow(/rows\[2\]\.answer\.entries\[1\]\.at/u);
});
