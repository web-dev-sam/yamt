import { expect, test } from "vitest";

import { isMergeRequestIid, type MergeRequestIid } from "../ipc";
import { ACTIVITY_RANGES, daysRange, type ActivityRange, type Viewer } from "../mergeRequests";
import type { TimelineEntry } from "./mergeRequestActivity";
import {
  activityDotLabel,
  activityFailedText,
  activityFailureText,
  activityLoadingText,
  activityName,
  activityTitle,
  activityWords,
  moreCommitsText,
  rangeLabel,
  rangeText,
} from "./mergeRequestActivityText";

const ANNA: Viewer = { kind: "person", username: "anna", name: "Anna Berg" };
const ME: Viewer = { kind: "me", username: "sam" };
const TWO_WEEKS: ActivityRange = { kind: "weeks", count: 2 };
const CARD = { kind: "file", path: "src/board/card.ts", line: 12 } as const;
const OVERVIEW = { kind: "overview" } as const;

function iid(value: number): MergeRequestIid {
  if (!isMergeRequestIid(value)) {
    throw new Error(`${value} is not an iid`);
  }
  return value;
}

function days(count: number): ActivityRange {
  const range = daysRange(count);
  if (range === null) {
    throw new Error(`${count} days is no range`);
  }
  return range;
}

test("every_listed_range_has_its_menu_words_and_its_tooltip_words", () => {
  expect(ACTIVITY_RANGES.map((range) => [rangeLabel(range), rangeText(range)])).toEqual([
    ["1 week", "last week"],
    ["2 weeks", "last 2 weeks"],
    ["3 weeks", "last 3 weeks"],
    ["4 weeks", "last 4 weeks"],
    ["1 month", "last month"],
    ["2 months", "last 2 months"],
    ["3 months", "last 3 months"],
  ]);
});

test("one_day_reads_last_24_hours_and_more_days_read_their_count", () => {
  expect([rangeText(days(1)), rangeText(days(10)), rangeText(days(365))]).toEqual([
    "last 24 hours",
    "last 10 days",
    "last 365 days",
  ]);
  expect([rangeLabel(days(1)), rangeLabel(days(3))]).toEqual(["1 day", "3 days"]);
});

test("the_button_names_a_person_or_you_with_the_range", () => {
  expect(activityTitle(ANNA, TWO_WEEKS)).toBe("Activity of Anna Berg, last 2 weeks");
  expect(activityTitle(ME, TWO_WEEKS)).toBe("Your activity, last 2 weeks");
  expect(activityTitle({ kind: "me", username: null }, days(1))).toBe(
    "Your activity, last 24 hours",
  );
});

test("while_reading_the_button_counts_the_merge_requests_read", () => {
  expect(activityLoadingText(ANNA, TWO_WEEKS, 3, 12)).toBe(
    "Activity of Anna Berg, last 2 weeks: 3 of 12 merge requests read",
  );
  expect(activityLoadingText(ME, days(10), 0, 1)).toBe(
    "Your activity, last 10 days: 0 of 1 merge request read",
  );
});

test("a_failed_row_is_named_with_why_and_ends_in_one_full_stop", () => {
  const timeout = activityFailureText(
    { kind: "refused", answer: { kind: "failed", message: "glab: Timeout" } },
    "Linux x86_64",
  );
  expect(timeout).toBe("glab failed: glab: Timeout");
  expect(activityFailedText(ANNA, TWO_WEEKS, { iid: iid(640) }, timeout)).toBe(
    "Activity of Anna Berg, last 2 weeks. !640 was not read: glab failed: glab: Timeout. Refresh to try again.",
  );
  const stopped = activityFailureText(
    { kind: "failed", cause: { kind: "WorkerStopped" } },
    "Linux x86_64",
  );
  expect(activityFailedText(ME, TWO_WEEKS, { iid: iid(7) }, stopped)).toBe(
    "Your activity, last 2 weeks. !7 was not read: Could not read the activity: yamt's worker stopped; try again. Refresh to try again.",
  );
});

test("a_refused_row_says_what_glab_said", () => {
  const platform = "Linux x86_64";
  expect(activityFailureText({ kind: "refused", answer: { kind: "glabMissing" } }, platform)).toBe(
    "glab is not installed (not found on PATH) — install glab, then Refresh.",
  );
  expect(
    activityFailureText(
      { kind: "refused", answer: { kind: "notLoggedIn", detail: "gitlab.example.com" } },
      platform,
    ),
  ).toBe(
    "glab is not logged in: gitlab.example.com — run glab auth login in a terminal, then Refresh.",
  );
});

test("the_dot_names_whose_activity_it_shows", () => {
  expect(activityDotLabel(ANNA)).toBe("Anna Berg's activity on this merge request");
  expect(activityDotLabel(ME)).toBe("Your activity on this merge request");
});

test("every_kind_has_its_words", () => {
  const kinds: readonly (readonly [TimelineEntry["what"], string])[] = [
    [{ kind: "opened" }, "Opened the merge request"],
    [{ kind: "commits", count: 3, titles: [] }, "Added 3 commits"],
    [{ kind: "commits", count: 1, titles: ["Fix"] }, "Added 1 commit"],
    [
      { kind: "comment", role: "started", place: CARD, text: "x", page: null },
      "Commented on src/board/card.ts:12",
    ],
    [
      { kind: "comment", role: "started", place: OVERVIEW, text: "x", page: null },
      "Commented on Overview",
    ],
    [
      { kind: "comment", role: "replied", place: OVERVIEW, text: "x", page: null },
      "Replied on Overview",
    ],
    [{ kind: "resolved", place: CARD, page: null }, "Resolved a thread on src/board/card.ts:12"],
    [{ kind: "approved" }, "Approved"],
    [{ kind: "unapproved" }, "Revoked approval"],
    [{ kind: "requestedChanges" }, "Requested changes"],
    [{ kind: "markedReady" }, "Marked as ready"],
    [{ kind: "markedDraft" }, "Marked as draft"],
    [{ kind: "editedTitle" }, "Edited the title"],
    [{ kind: "editedDescription" }, "Edited the description"],
    [{ kind: "reviewers", text: "requested review from @anna" }, "Requested review from @anna"],
    [{ kind: "assignees", text: "assigned to @ben" }, "Assigned to @ben"],
    [
      { kind: "labels", added: ["ui", "frontend"], removed: ["bug"] },
      "Labels: added ui, frontend; removed bug",
    ],
    [{ kind: "labels", added: ["frontend"], removed: [] }, "Labels: added frontend"],
    [{ kind: "labels", added: [], removed: ["bug", "ui"] }, "Labels: removed bug, ui"],
  ];
  expect(kinds.map(([what]) => activityWords(what))).toEqual(kinds.map(([, words]) => words));
});

test("the_box_header_names_the_person_or_me_by_my_picture", () => {
  const sam = { username: "sam", name: "Sam Weller", picture: null };
  const unnamed = { username: "sam", name: " ", picture: null };
  expect(activityName(ANNA, null)).toBe("Anna Berg");
  expect(activityName(ANNA, sam)).toBe("Anna Berg");
  expect(activityName(ME, sam)).toBe("Sam Weller");
  expect(activityName(ME, unnamed)).toBe("sam");
  expect(activityName(ME, null)).toBe("Me");
});

test("commits_past_the_titles_shown_are_counted", () => {
  expect(moreCommitsText(2)).toBe("and 2 more");
});
