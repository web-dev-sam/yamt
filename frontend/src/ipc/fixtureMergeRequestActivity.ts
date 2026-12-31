import { toRowActivity } from "./activityDomain";
import type * as Generated from "./bindings";
import { pause } from "./fixture";
import { FIXTURE_ME, ORIGIN } from "./fixtureMergeRequestData";
import type { Log } from "./log";
import type { MergeRequestSource } from "./MergeRequestSource";

/** The entries of one person, per iid, at `now`; an iid not in it reads with none. */
type Planned = Readonly<Record<number, readonly Generated.ActivityEntry[]>>;

const ACTIVITY_PAUSE_MS = 400;
const FIXTURE_ANSWERED = 10;
const MINUTE_MS = 60_000;
const DAY_MS = 86_400_000;
const WEEK_MS = 604_800_000;
const EVERY_KIND_SPACING_MS = 21_600_000;
const FEW_COMMITS = 3;
const EVERY_KIND_NOTES = { card: 1, reply: 2, lane: 3 };
const EVERY_KIND_IID = 640;
const DMITRI_FAILS_IID = 640;
const DMITRI_FAILED = "glab: Timeout on MergeRequest.iid";
const FIRST_NOTE = 8000;
const NONE: Generated.ActivityAnswer = { kind: "read", entries: [] };

const EDGES = {
  weekInside: 639,
  weekOutside: 638,
  daysInside: 637,
  daysOutside: 635,
  monthsInside: 630,
  monthsOutside: 629,
};
const EDGE_DAYS = { short: 3, months: 90 };

const ANNA = { labels: 640, comment: 636, reviewers: 633 };
const ANNA_AGO_MS = { labels: 1_800_000, comment: 172_800_000, reviewers: 864_000_000 };
const BEN = { commits: 634, comment: 620 };
const BEN_AGO_MS = { commits: DAY_MS, comment: 34_560_000_000 };
const BEN_TITLES = ["Move the menu into the header", "Sort lanes by due date"];

const COMMIT_TITLES = [
  "Snooze from the card menu",
  "Keep the snooze time on reload",
  "Show the snoozed badge",
  "Move the menu into the header",
  "Sort lanes by due date",
  "Fix the week view on Sundays",
  "Speed up the board query",
  "Drop the old export",
  "Let a card belong to two lists",
  "Document the import format",
];

function notePage(iid: number, note: number): string {
  return `${ORIGIN}/-/merge_requests/${iid}#note_${FIRST_NOTE + note}`;
}

function comment(iid: number, note: number): Generated.Activity {
  return {
    kind: "comment",
    role: "started",
    place: { kind: "overview" },
    text: "Looks good to me.",
    page: notePage(iid, note),
  };
}

function everyKind(): readonly Generated.Activity[] {
  const iid = EVERY_KIND_IID;
  const card: Generated.DiscussionPlace = { kind: "file", path: "src/board/card.ts", line: 12 };
  const lane: Generated.DiscussionPlace = { kind: "file", path: "src/board/lane.ts", line: 4 };
  return [
    { kind: "commits", count: FEW_COMMITS, titles: COMMIT_TITLES.slice(0, FEW_COMMITS) },
    { kind: "commits", count: 12, titles: COMMIT_TITLES },
    {
      kind: "comment",
      role: "started",
      place: card,
      text: "Could the snooze keep its time?\nIt resets on reload.",
      page: notePage(iid, EVERY_KIND_NOTES.card),
    },
    {
      kind: "comment",
      role: "replied",
      place: { kind: "overview" },
      text: "Done, see the new commit.",
      page: notePage(iid, EVERY_KIND_NOTES.reply),
    },
    { kind: "resolved", place: lane, page: notePage(iid, EVERY_KIND_NOTES.lane) },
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
  ];
}

function at(now: number, agoMs: number, what: Generated.Activity): Generated.ActivityEntry {
  return { at: new Date(now - agoMs).toISOString(), what };
}

function samActivity(now: number): Planned {
  return {
    [EVERY_KIND_IID]: everyKind().map((what, index) =>
      at(now, (index + 1) * EVERY_KIND_SPACING_MS, what),
    ),
    [EDGES.weekInside]: [at(now, WEEK_MS - MINUTE_MS, comment(EDGES.weekInside, 1))],
    [EDGES.weekOutside]: [at(now, WEEK_MS + MINUTE_MS, { kind: "editedTitle" })],
    [EDGES.daysInside]: [at(now, EDGE_DAYS.short * DAY_MS - MINUTE_MS, { kind: "approved" })],
    [EDGES.daysOutside]: [at(now, EDGE_DAYS.short * DAY_MS + MINUTE_MS, { kind: "approved" })],
    [EDGES.monthsInside]: [
      at(now, (EDGE_DAYS.months - 1) * DAY_MS, {
        kind: "commits",
        count: 1,
        titles: ["Fix the week view on Sundays"],
      }),
    ],
    [EDGES.monthsOutside]: [
      at(now, (EDGE_DAYS.months + 1) * DAY_MS, comment(EDGES.monthsOutside, 1)),
    ],
  };
}

function annaActivity(now: number): Planned {
  return {
    [ANNA.labels]: [
      at(now, ANNA_AGO_MS.labels, { kind: "labels", added: ["frontend"], removed: [] }),
    ],
    [ANNA.comment]: [at(now, ANNA_AGO_MS.comment, comment(ANNA.comment, 1))],
    [ANNA.reviewers]: [
      at(now, ANNA_AGO_MS.reviewers, { kind: "reviewers", text: "requested review from @sam" }),
    ],
  };
}

function benActivity(now: number): Planned {
  return {
    [BEN.commits]: [
      at(now, BEN_AGO_MS.commits, {
        kind: "commits",
        count: BEN_TITLES.length,
        titles: BEN_TITLES,
      }),
    ],
    [BEN.comment]: [at(now, BEN_AGO_MS.comment, comment(BEN.comment, 1))],
  };
}

function planned(username: string, now: number): Planned {
  switch (username) {
    case FIXTURE_ME:
      return samActivity(now);
    case "anna":
      return annaActivity(now);
    case "ben":
      return benActivity(now);
    default:
      return {};
  }
}

function answerOf(username: string, iid: number, now: number): Generated.ActivityAnswer {
  if (username === "dmitri" && iid === DMITRI_FAILS_IID) {
    return { kind: "failed", message: DMITRI_FAILED };
  }
  return { kind: "read", entries: [...(planned(username, now)[iid] ?? [])] };
}

/** Answers the first FIXTURE_ANSWERED distinct iids, as Rust answers a prefix of ACTIVITY_BATCH; entries are timed
 *  from the answer's `Date.now()`. Without `withEntries` every row reads with none. */
export function activityScript(
  log: Log,
  withEntries: boolean,
): Pick<MergeRequestSource, "readActivity"> {
  return {
    async readActivity(username, iids) {
      log.info("mergeRequests.fixture_activity", { username, asked: iids.join(",") });
      await pause(ACTIVITY_PAUSE_MS);
      const now = Date.now();
      const answered = [...new Set(iids)].slice(0, FIXTURE_ANSWERED);
      const rows = answered.map((iid) => ({
        iid,
        answer: withEntries ? answerOf(username, iid, now) : NONE,
      }));
      return { ok: true, value: rows.map((row, index) => toRowActivity(row, index)) };
    },
  };
}
