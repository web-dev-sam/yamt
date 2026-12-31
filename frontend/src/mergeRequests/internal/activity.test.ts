import { expect, test } from "vitest";

import {
  ACTIVITY_RANGES,
  activityFrom,
  activityViewer,
  daysRange,
  FIRST_RANGE,
  rangeMs,
  sameRange,
  storedActivity,
  timeline,
  type ActivityChoice,
  type ActivityRange,
} from "./activity";

const NOW = Date.parse("2027-01-01T12:00:00Z");
const DAY_MS = 86_400_000;

function days(count: number): ActivityRange {
  const range = daysRange(count);
  if (range === null) {
    throw new Error(`${count} is not a days range`);
  }
  return range;
}

test.each<[ActivityRange, number]>([
  [{ kind: "weeks", count: 1 }, 7],
  [{ kind: "weeks", count: 4 }, 28],
  [{ kind: "months", count: 1 }, 30],
  [{ kind: "months", count: 3 }, 90],
  [days(1), 1],
  [days(365), 365],
])(
  "an_entry_at_the_start_of_the_range_is_inside_and_one_ms_older_is_not: %o",
  (range, dayCount) => {
    const start = { at: NOW - dayCount * DAY_MS, name: "start" };
    const older = { at: start.at - 1, name: "older" };
    const newer = { at: NOW + 1, name: "ahead of now" };

    expect(timeline([older, start, newer], NOW, range)).toEqual([newer, start]);
  },
);

test("a_month_is_thirty_days_of_24_hours", () => {
  const beforeDst = Date.parse("2027-03-31T12:00:00+02:00");

  expect(rangeMs({ kind: "months", count: 1 })).toBe(30 * 24 * 3_600_000);
  expect(new Date(beforeDst - rangeMs({ kind: "months", count: 1 })).toISOString()).toBe(
    "2027-03-01T10:00:00.000Z",
  );
  expect(rangeMs({ kind: "weeks", count: 2 })).toBe(14 * 24 * 3_600_000);
  expect(rangeMs(days(10))).toBe(10 * 24 * 3_600_000);
});

test.each<[number, ActivityRange | null]>([
  [0, null],
  [1, { kind: "days", count: 1 }],
  [365, { kind: "days", count: 365 }],
  [366, null],
  [2.5, null],
  [Number.NaN, null],
  [-3, null],
])("days_range_takes_whole_days_from_1_to_365: %d", (typed, range) => {
  expect(daysRange(typed)).toEqual(range);
});

test("the_timeline_is_newest_first", () => {
  const first = { at: NOW - 10, name: "first at -10" };
  const second = { at: NOW - 10, name: "second at -10" };
  const newest = { at: NOW - 1, name: "newest" };
  const oldest = { at: NOW - 100, name: "oldest" };

  expect(timeline([oldest, first, newest, second], NOW, FIRST_RANGE)).toEqual([
    newest,
    first,
    second,
    oldest,
  ]);
});

test("the_ranges_are_the_menus_in_order_and_the_first_is_a_week", () => {
  expect(ACTIVITY_RANGES.map(rangeMs)).toEqual(
    [7, 14, 21, 28, 30, 60, 90].map((count) => count * DAY_MS),
  );
  expect(sameRange(FIRST_RANGE, { kind: "weeks", count: 1 })).toBe(true);
});

test.each<ActivityRange>([
  { kind: "weeks", count: 2 },
  { kind: "months", count: 1 },
  { kind: "days", count: 7 },
])("same_range_needs_the_kind_and_the_count: %o", (other) => {
  expect(sameRange({ kind: "weeks", count: 1 }, other)).toBe(false);
  expect(sameRange(other, other)).toBe(true);
});

test.each<[ActivityChoice, object]>([
  [
    { person: { kind: "me" }, name: null, range: { kind: "weeks", count: 1 } },
    { person: "me", range: "1w" },
  ],
  [
    {
      person: { kind: "person", username: "anna" },
      name: "Anna Berg",
      range: { kind: "weeks", count: 4 },
    },
    { person: "user:anna", name: "Anna Berg", range: "4w" },
  ],
  [
    {
      person: { kind: "person", username: "ben" },
      name: null,
      range: { kind: "months", count: 3 },
    },
    { person: "user:ben", range: "3m" },
  ],
  [
    { person: { kind: "me" }, name: null, range: { kind: "days", count: 365 } },
    { person: "me", range: "365d" },
  ],
])("a_stored_choice_round_trips: %o", (choice, stored) => {
  expect(storedActivity(choice)).toEqual(stored);
  expect(activityFrom(JSON.parse(JSON.stringify(storedActivity(choice))))).toEqual(choice);
});

test("every_listed_range_round_trips", () => {
  for (const range of ACTIVITY_RANGES) {
    const choice: ActivityChoice = { person: { kind: "me" }, name: null, range };
    expect(activityFrom(storedActivity(choice))).toEqual(choice);
  }
});

test.each<unknown>([
  null,
  "me",
  [],
  {},
  { person: "me" },
  { range: "1w" },
  { person: "none", range: "1w" },
  { person: "user:", range: "1w" },
  { person: "anna", range: "1w" },
  { person: 3, range: "1w" },
  { person: "me", range: "5w" },
  { person: "me", range: "4m" },
  { person: "me", range: "0d" },
  { person: "me", range: "366d" },
  { person: "me", range: "07d" },
  { person: "me", range: "2.5d" },
  { person: "me", range: "7dx" },
  { person: "me", range: "1wx" },
  { person: "me", range: "x1w" },
  { person: "me", range: 7 },
  { person: "me", range: ["7d"] },
])("a_broken_stored_choice_reads_as_off: %o", (stored) => {
  expect(activityFrom(stored)).toBeNull();
});

test("the_activity_viewer_is_me_while_off_or_for_my_own_username", () => {
  const anna: ActivityChoice = {
    person: { kind: "person", username: "anna" },
    name: "Anna Berg",
    range: FIRST_RANGE,
  };
  const unnamed: ActivityChoice = { ...anna, name: null };
  const me: ActivityChoice = { ...anna, person: { kind: "me" } };

  expect(activityViewer(null, "sam")).toEqual({ kind: "me", username: "sam" });
  expect(activityViewer(me, null)).toEqual({ kind: "me", username: null });
  expect(activityViewer(anna, "anna")).toEqual({ kind: "me", username: "anna" });
  expect(activityViewer(anna, "sam")).toEqual({
    kind: "person",
    username: "anna",
    name: "Anna Berg",
  });
  expect(activityViewer(unnamed, "sam")).toEqual({
    kind: "person",
    username: "anna",
    name: "anna",
  });
});

test("a_name_that_is_not_text_reads_as_none", () => {
  expect(activityFrom({ person: "user:anna", name: 5, range: "2w" })).toEqual({
    person: { kind: "person", username: "anna" },
    name: null,
    range: { kind: "weeks", count: 2 },
  });
});
