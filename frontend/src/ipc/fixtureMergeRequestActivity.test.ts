import { afterEach, expect, test, vi } from "vitest";

import type { ActivityAnswer, ActivityWhat, RowActivity } from "./activityDomain";
import { isMergeRequestIid } from "./domain";
import { activityScript } from "./fixtureMergeRequestActivity";
import { createFixtureMergeRequests } from "./fixtureMergeRequests";
import type { Log } from "./log";
import { branded } from "./validate";

const PAUSE_MS = 400;
const NOW = Date.parse("2027-01-01T12:00:00Z");
const MINUTE_MS = 60_000;
const DAY_MS = 86_400_000;

afterEach(() => {
  vi.useRealTimers();
});

function quietLog(lines: string[]): Log {
  function keep(event: string, fields: Record<string, string | number | boolean> = {}): void {
    lines.push(`${event} ${JSON.stringify(fields)}`);
  }
  return { debug: keep, info: keep, warn: keep, error: keep };
}

async function read(
  username: string,
  iids: readonly number[],
  { withEntries = true, lines = [] }: { withEntries?: boolean; lines?: string[] } = {},
): Promise<readonly RowActivity[]> {
  vi.useFakeTimers();
  vi.setSystemTime(NOW - PAUSE_MS);
  const asked = iids.map((iid) => branded(iid, isMergeRequestIid, "iid"));
  const answer = activityScript(quietLog(lines), withEntries).readActivity(username, asked);
  await vi.advanceTimersByTimeAsync(PAUSE_MS);
  const result = await answer;
  if (!result.ok) {
    throw new Error("the fixture failed");
  }
  return result.value;
}

function times(answer: ActivityAnswer | undefined): readonly number[] {
  if (answer?.kind !== "read") {
    throw new Error("not read");
  }
  return answer.entries.map((entry) => NOW - entry.at);
}

test("sams_edges_sit_one_minute_either_side_of_a_week_three_days_and_three_months", async () => {
  const rows = await read("sam", [639, 638, 637, 635, 630, 629]);

  expect(rows.map((row) => [row.iid, times(row.answer)])).toEqual([
    [639, [7 * DAY_MS - MINUTE_MS]],
    [638, [7 * DAY_MS + MINUTE_MS]],
    [637, [3 * DAY_MS - MINUTE_MS]],
    [635, [3 * DAY_MS + MINUTE_MS]],
    [630, [89 * DAY_MS]],
    [629, [91 * DAY_MS]],
  ]);
});

test("sam_on_640_has_every_kind_within_six_days_and_comment_pages_on_the_origin", async () => {
  const [row] = await read("sam", [640]);
  if (row?.answer.kind !== "read") {
    throw new Error("640 did not read");
  }
  const { entries } = row.answer;

  expect(new Set(entries.map((entry) => entry.what.kind))).toEqual(
    new Set([
      "commits",
      "comment",
      "resolved",
      "approved",
      "unapproved",
      "requestedChanges",
      "markedReady",
      "markedDraft",
      "editedTitle",
      "editedDescription",
      "reviewers",
      "assignees",
      "labels",
    ]),
  );
  expect(entries.every((entry) => NOW - entry.at < 6 * DAY_MS)).toBe(true);
  expect(
    entries.flatMap((entry) =>
      entry.what.kind === "comment" || entry.what.kind === "resolved" ? [entry.what.page] : [],
    ),
  ).toEqual([
    "https://gitlab.example/taskboard/taskboard/-/merge_requests/640#note_8001",
    "https://gitlab.example/taskboard/taskboard/-/merge_requests/640#note_8002",
    "https://gitlab.example/taskboard/taskboard/-/merge_requests/640#note_8003",
  ]);
});

test("dmitris_640_fails_and_his_other_rows_read_empty", async () => {
  const rows = await read("dmitri", [640, 639]);

  expect(rows).toEqual([
    { iid: 640, answer: { kind: "failed", message: "glab: Timeout on MergeRequest.iid" } },
    { iid: 639, answer: { kind: "read", entries: [] } },
  ]);
});

test("only_the_first_ten_distinct_iids_are_answered_and_the_ask_is_logged", async () => {
  const lines: string[] = [];
  const asked = [640, 640, 639, 638, 637, 636, 635, 634, 633, 632, 631, 630];
  const rows = await read("chiara", asked, { lines });

  expect(rows.map((row) => row.iid)).toEqual([640, 639, 638, 637, 636, 635, 634, 633, 632, 631]);
  expect(rows.every((row) => row.answer.kind === "read" && row.answer.entries.length === 0)).toBe(
    true,
  );
  expect(lines).toEqual([
    `mergeRequests.fixture_activity {"username":"chiara","asked":"${asked.join(",")}"}`,
  ]);
});

test("without_entries_sams_rows_read_empty", async () => {
  const rows = await read("sam", [640], { withEntries: false });

  expect(rows).toEqual([{ iid: 640, answer: { kind: "read", entries: [] } }]);
});

function whats(answer: ActivityAnswer | undefined): readonly ActivityWhat[] {
  if (answer?.kind !== "read") {
    throw new Error("not read");
  }
  return answer.entries.map((entry) => entry.what);
}

test("sams_edges_hold_their_kinds", async () => {
  const rows = await read("sam", [639, 638, 637, 635, 630, 629]);

  expect(rows.map((row) => whats(row.answer).map((what) => what.kind))).toEqual([
    ["comment"],
    ["editedTitle"],
    ["approved"],
    ["approved"],
    ["commits"],
    ["comment"],
  ]);
});

test("sams_640_entries_are_newest_first_six_hours_apart_with_their_places", async () => {
  const [row] = await read("sam", [640]);
  if (row?.answer.kind !== "read") {
    throw new Error("640 did not read");
  }
  const { entries } = row.answer;

  expect(entries.map((entry) => (NOW - entry.at) / 3_600_000)).toEqual(
    entries.map((_, index) => (index + 1) * 6),
  );
  expect(
    entries.flatMap(({ what }): unknown[][] => {
      switch (what.kind) {
        case "commits":
          return [[what.kind, what.count, what.titles.length]];
        case "comment":
          return [[what.kind, what.role, what.place]];
        case "resolved":
          return [[what.kind, what.place]];
        case "reviewers":
        case "assignees":
          return [[what.kind, what.text]];
        case "labels":
          return [[what.kind, what.added, what.removed]];
        case "approved":
        case "unapproved":
        case "requestedChanges":
        case "markedReady":
        case "markedDraft":
        case "editedTitle":
        case "editedDescription":
          return [];
      }
    }),
  ).toEqual([
    ["commits", 3, 3],
    ["commits", 12, 10],
    ["comment", "started", { kind: "file", path: "src/board/card.ts", line: 12 }],
    ["comment", "replied", { kind: "overview" }],
    ["resolved", { kind: "file", path: "src/board/lane.ts", line: 4 }],
    ["reviewers", "requested review from @anna"],
    ["assignees", "assigned to @ben"],
    ["labels", ["ui"], ["bug"]],
  ]);
});

test("anna_and_ben_have_their_own_entries", async () => {
  const anna = await read("anna", [640, 636, 633, 634]);
  const ben = await read("ben", [640, 633, 620]);

  expect(anna.map((row) => [row.iid, times(row.answer), whats(row.answer)])).toEqual([
    [640, [30 * MINUTE_MS], [{ kind: "labels", added: ["frontend"], removed: [] }]],
    [
      636,
      [2 * DAY_MS],
      [
        {
          kind: "comment",
          role: "started",
          place: { kind: "overview" },
          text: "Looks good to me.",
          page: "https://gitlab.example/taskboard/taskboard/-/merge_requests/636#note_8001",
        },
      ],
    ],
    [633, [10 * DAY_MS], [{ kind: "reviewers", text: "requested review from @sam" }]],
    [634, [], []],
  ]);
  expect(ben.map((row) => [row.iid, times(row.answer)])).toEqual([
    [640, []],
    [633, [DAY_MS]],
    [620, [400 * DAY_MS]],
  ]);
  expect(whats(ben[1]?.answer)).toEqual([
    {
      kind: "commits",
      count: 2,
      titles: ["Move the menu into the header", "Sort lanes by due date"],
    },
  ]);
});

test.each([
  ["?mr=list", 15],
  ["?mr=local", 15],
  ["?mr=many", 0],
])("the_page_script_%s_answers_sams_640_with_%d_entries", async (search, count) => {
  vi.useFakeTimers();
  const source = createFixtureMergeRequests(quietLog([]), search);
  const answer = source.readActivity("sam", [branded(640, isMergeRequestIid, "iid")]);
  await vi.advanceTimersByTimeAsync(PAUSE_MS);
  const result = await answer;
  if (!result.ok) {
    throw new Error("the fixture failed");
  }

  expect(whats(result.value[0]?.answer)).toHaveLength(count);
});
