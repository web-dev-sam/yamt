import type { StorageLike } from "@vueuse/core";
import { afterEach, beforeAll, expect, test, vi } from "vitest";
import { shallowRef, type ShallowRef } from "vue";

import {
  createFixtureCompareSource,
  log,
  type ActivityAnswer,
  type ActivityEntry,
  type MergeRequestIid,
  type MergeRequestRow,
  type Person,
  type RowActivity,
  type SourceResult,
} from "../ipc";
import type { Viewer } from "../mergeRequests";
import { createActivity, type Activity } from "./mergeRequestActivity";

type Call = {
  readonly username: string;
  readonly iids: readonly MergeRequestIid[];
  readonly answer: (result: SourceResult<readonly RowActivity[]>) => void;
};
type MemoryStorage = StorageLike & { readonly items: Map<string, string> };
type Rig = {
  readonly activity: Activity & { readonly rowsReplaced: () => void };
  readonly calls: Call[];
  readonly repository: ShallowRef<string | null>;
  readonly me: ShallowRef<string | null>;
  readonly shownRows: ShallowRef<readonly MergeRequestRow[]>;
  readonly storage: MemoryStorage;
};

const MICROTASKS = 10;
const REPOSITORY = "/home/sam/taskboard/.git";
const OTHER_REPOSITORY = "/home/sam/notes/.git";
const KEY = "yamt.mergeRequests.activity";
const ANNA: Viewer = { kind: "person", username: "anna", name: "Anna Berg" };
const BEN: Viewer = { kind: "person", username: "ben", name: "Ben Okafor" };
const ME: Viewer = { kind: "me", username: "sam" };
const APPROVED: ActivityEntry = { at: 1000, what: { kind: "approved" } };

let ROWS: readonly MergeRequestRow[] = [];

beforeAll(async () => {
  const rows: MergeRequestRow[] = [];
  await createFixtureCompareSource(log, "?mr=list", {}).listMergeRequests(
    (page) => {
      rows.push(...page.rows);
    },
    () => undefined,
  );
  ROWS = rows;
});

afterEach(() => {
  vi.restoreAllMocks();
});

function memoryStorage(): MemoryStorage {
  const items = new Map<string, string>();
  return {
    items,
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => {
      items.set(key, value);
    },
    removeItem: (key) => {
      items.delete(key);
    },
  };
}

async function settled(): Promise<void> {
  for (let turn = 0; turn < MICROTASKS; turn += 1) {
    await Promise.resolve();
  }
}

function rowsAt(...iids: number[]): readonly MergeRequestRow[] {
  return iids.map((iid) => {
    const row = ROWS.find((each) => each.iid === iid);
    if (row === undefined) {
      throw new Error(`no row ${iid}`);
    }
    return row;
  });
}

function rig({
  rows = rowsAt(640, 639, 638),
  me = "sam",
  storage = memoryStorage(),
  writers = [],
}: {
  rows?: readonly MergeRequestRow[];
  me?: string | null;
  storage?: MemoryStorage;
  writers?: readonly (Person | null)[];
} = {}): Rig {
  const calls: Call[] = [];
  const repository = shallowRef<string | null>(REPOSITORY);
  const meRef = shallowRef<string | null>(me);
  const shownRows = shallowRef<readonly MergeRequestRow[]>(rows);
  const activity = createActivity({
    source: {
      readActivity: (username, iids) =>
        new Promise((resolve) => {
          calls.push({ username, iids: [...iids], answer: resolve });
        }),
    },
    repository,
    me: meRef,
    shownRows,
    writers: () => writers,
    storage,
  });
  return { activity, calls, repository, me: meRef, shownRows, storage };
}

function callAt(calls: readonly Call[], index: number): Call {
  const call = calls[index];
  if (call === undefined) {
    throw new Error(`no call ${index}; ${calls.length} sent`);
  }
  return call;
}

function asked(calls: readonly Call[]): (readonly [string, readonly number[]])[] {
  return calls.map((call) => [call.username, call.iids]);
}

async function answered(
  call: Call,
  answerOf: (iid: MergeRequestIid) => ActivityAnswer | null = () => ({
    kind: "read",
    entries: [APPROVED],
  }),
): Promise<void> {
  const rows = call.iids.flatMap((iid) => {
    const answer = answerOf(iid);
    return answer === null ? [] : [{ iid, answer }];
  });
  call.answer({ ok: true, value: rows });
  await settled();
}

function entryKeys(live: Rig): number[] {
  return [...live.activity.activityEntries.value.keys()];
}

test("nothing_is_asked_while_off", async () => {
  const live = rig();
  await settled();

  expect(live.calls).toEqual([]);
  expect(live.activity.activity.value).toBeNull();
});

test("only_shown_rows_are_asked_in_shown_order", async () => {
  const live = rig({ rows: ROWS.slice(0, 12) });

  live.activity.pickActivityPerson(ANNA);
  await settled();
  expect(asked(live.calls)).toEqual([["anna", ROWS.slice(0, 10).map((row) => row.iid)]]);
  await answered(callAt(live.calls, 0));

  expect(asked(live.calls)).toEqual([
    ["anna", ROWS.slice(0, 10).map((row) => row.iid)],
    ["anna", [ROWS[10]?.iid, ROWS[11]?.iid]],
  ]);
});

test("rows_the_answer_left_out_are_asked_again", async () => {
  const live = rig();
  live.activity.pickActivityPerson(ANNA);
  await settled();

  await answered(callAt(live.calls, 0), (iid) =>
    iid === 640 ? { kind: "read", entries: [] } : null,
  );

  expect(asked(live.calls)).toEqual([
    ["anna", [640, 639, 638]],
    ["anna", [639, 638]],
  ]);
  expect(live.activity.activity.value?.status).toEqual({ kind: "loading", answered: 1, asked: 3 });
});

test("a_filter_change_asks_only_rows_never_read", async () => {
  const live = rig();
  live.activity.pickActivityPerson(ANNA);
  await settled();
  await answered(callAt(live.calls, 0));

  live.shownRows.value = rowsAt(637, 639, 636);
  await settled();

  expect(asked(live.calls)).toEqual([
    ["anna", [640, 639, 638]],
    ["anna", [637, 636]],
  ]);
  live.shownRows.value = rowsAt(640, 638);
  await settled();
  expect(live.calls).toHaveLength(2);
  expect(entryKeys(live)).toEqual([640, 638]);
});

test("a_range_change_asks_nothing", async () => {
  const live = rig();
  live.activity.pickActivityPerson(ANNA);
  await settled();
  await answered(callAt(live.calls, 0));

  live.activity.pickActivityRange({ kind: "months", count: 3 });
  await settled();

  expect(live.calls).toHaveLength(1);
  expect(live.activity.activity.value?.range).toEqual({ kind: "months", count: 3 });
  expect(entryKeys(live)).toEqual([640, 639, 638]);
});

test("a_range_pick_while_off_does_nothing", async () => {
  const live = rig();

  live.activity.pickActivityRange({ kind: "months", count: 3 });
  await settled();

  expect(live.activity.activity.value).toBeNull();
  expect(live.storage.items.size).toBe(0);
});

test("a_late_answer_for_the_previous_person_is_dropped", async () => {
  const live = rig();
  live.activity.pickActivityPerson(ANNA);
  await settled();

  live.activity.pickActivityPerson(BEN);
  await settled();
  expect(live.calls).toHaveLength(1);
  await answered(callAt(live.calls, 0));

  expect(entryKeys(live)).toEqual([]);
  expect(asked(live.calls)).toEqual([
    ["anna", [640, 639, 638]],
    ["ben", [640, 639, 638]],
  ]);
  await answered(callAt(live.calls, 1));
  expect(entryKeys(live)).toEqual([640, 639, 638]);
});

test("picking_the_same_person_again_keeps_the_entries", async () => {
  const live = rig();
  live.activity.pickActivityPerson(ME);
  await settled();
  await answered(callAt(live.calls, 0));

  live.activity.pickActivityPerson({ kind: "person", username: "sam", name: "Sam Weller" });
  await settled();

  expect(live.calls).toHaveLength(1);
  expect(entryKeys(live)).toEqual([640, 639, 638]);
  expect(live.activity.activity.value?.person).toEqual(ME);
});

test("refresh_reads_the_shown_rows_again", async () => {
  const live = rig();
  live.activity.pickActivityPerson(ANNA);
  await settled();
  await answered(callAt(live.calls, 0));

  live.activity.rowsReplaced();
  await settled();

  expect(entryKeys(live)).toEqual([]);
  expect(asked(live.calls)).toEqual([
    ["anna", [640, 639, 638]],
    ["anna", [640, 639, 638]],
  ]);
});

test("an_answer_from_before_a_refresh_is_dropped", async () => {
  const live = rig();
  live.activity.pickActivityPerson(ANNA);
  await settled();

  live.activity.rowsReplaced();
  await answered(callAt(live.calls, 0));

  expect(entryKeys(live)).toEqual([]);
  expect(live.calls).toHaveLength(2);
});

test("off_forgets_the_choice_and_the_entries", async () => {
  const live = rig();
  live.activity.pickActivityPerson(ANNA);
  live.activity.pickActivityRange({ kind: "weeks", count: 3 });
  await settled();
  await answered(callAt(live.calls, 0));

  live.activity.turnActivityOff();
  await settled();
  expect(live.activity.activity.value).toBeNull();
  expect(live.storage.items.get(KEY)).toBe("{}");
  expect(entryKeys(live)).toEqual([]);

  live.activity.pickActivityPerson(ANNA);
  await settled();
  expect(live.activity.activity.value?.range).toEqual({ kind: "weeks", count: 1 });
  expect(live.calls).toHaveLength(2);
  expect(entryKeys(live)).toEqual([]);
});

test("the_choice_is_remembered_per_repository", async () => {
  const storage = memoryStorage();
  const first = rig({ storage });
  first.activity.pickActivityPerson(ANNA);
  first.activity.pickActivityRange({ kind: "days", count: 10 });

  expect(JSON.parse(storage.items.get(KEY) ?? "null")).toEqual({
    [REPOSITORY]: { person: "user:anna", name: "Anna Berg", range: "10d" },
  });
  const again = rig({ storage });
  expect(again.activity.activity.value).toMatchObject({
    person: ANNA,
    range: { kind: "days", count: 10 },
  });
  again.repository.value = OTHER_REPOSITORY;
  expect(again.activity.activity.value).toBeNull();
});

test("a_person_is_named_by_the_stored_name_before_any_row_lists_them", () => {
  const storage = memoryStorage();
  storage.setItem(
    KEY,
    JSON.stringify({ [REPOSITORY]: { person: "user:erik", name: "Erik Lund", range: "2w" } }),
  );
  const live = rig({ storage, rows: [] });

  expect(live.activity.activity.value).toEqual({
    person: { kind: "person", username: "erik", name: "Erik Lund" },
    range: { kind: "weeks", count: 2 },
    line: null,
    status: { kind: "done" },
  });
});

test("opened_comes_from_the_row", async () => {
  const [annas, nobodys] = rowsAt(640, 637);
  if (nobodys === undefined) {
    throw new Error("no row 637");
  }
  const live = rig({ rows: [...rowsAt(640, 639), { ...nobodys, author: null }] });
  live.activity.pickActivityPerson(ANNA);
  await settled();

  await answered(callAt(live.calls, 0), (iid) =>
    iid === 640 ? { kind: "read", entries: [APPROVED] } : { kind: "read", entries: [] },
  );

  expect(annas?.author?.username).toBe("anna");
  expect(live.activity.activityEntries.value).toEqual(
    new Map([
      [640, [{ at: annas?.createdAt, what: { kind: "opened" } }, APPROVED]],
      [639, []],
      [637, []],
    ]),
  );
});

test("a_failed_row_is_named_in_the_status_and_read_rows_keep_their_entries", async () => {
  const live = rig();
  live.activity.pickActivityPerson(ANNA);
  await settled();

  await answered(callAt(live.calls, 0), (iid) =>
    iid === 639
      ? { kind: "failed", message: "glab timed out" }
      : { kind: "read", entries: [APPROVED] },
  );

  expect(live.activity.activity.value?.status).toEqual({
    kind: "failed",
    row: rowsAt(639)[0],
    failure: { kind: "refused", answer: { kind: "failed", message: "glab timed out" } },
  });
  expect(entryKeys(live)).toEqual([640, 638]);
  expect(live.calls).toHaveLength(1);
});

test("a_failed_call_fails_each_sent_row_until_a_refresh", async () => {
  const live = rig({ rows: rowsAt(640, 639) });
  live.activity.pickActivityPerson(ANNA);
  await settled();

  callAt(live.calls, 0).answer({ ok: false, failure: { kind: "WorkerStopped" } });
  await settled();

  expect(live.activity.activity.value?.status).toEqual({
    kind: "failed",
    row: rowsAt(640)[0],
    failure: { kind: "failed", cause: { kind: "WorkerStopped" } },
  });
  expect(live.calls).toHaveLength(1);
  live.activity.rowsReplaced();
  await settled();
  expect(live.calls).toHaveLength(2);
});

test("the_status_counts_answered_rows_then_is_done", async () => {
  const live = rig();
  live.activity.pickActivityPerson(ANNA);
  await settled();
  expect(live.activity.activity.value?.status).toEqual({ kind: "loading", answered: 0, asked: 3 });

  await answered(callAt(live.calls, 0));

  expect(live.activity.activity.value?.status).toEqual({ kind: "done" });
});

test("nothing_is_asked_before_me_is_known", async () => {
  const live = rig({ me: null });
  live.activity.pickActivityPerson({ kind: "me", username: null });
  await settled();
  expect(live.calls).toEqual([]);
  expect(live.activity.activity.value?.status).toEqual({ kind: "loading", answered: 0, asked: 3 });

  live.me.value = "sam";
  await settled();

  expect(asked(live.calls)).toEqual([["sam", [640, 639, 638]]]);
  expect(live.activity.activity.value?.person).toEqual(ME);
});

test("the_people_are_the_discussions_views_and_the_line_is_the_chosen_one", async () => {
  const erik: Person = { username: "erik", name: "Erik Lund", picture: null };
  const live = rig({ rows: rowsAt(640), writers: [erik, null] });

  expect(live.activity.activityPeople.value.find((line) => line.chosen)?.value).toEqual(ME);
  live.activity.pickActivityPerson({ kind: "person", username: "erik", name: "Erik Lund" });
  await settled();

  expect(live.activity.activityPeople.value.map((line) => line.label)).toContain("Erik Lund");
  expect(live.activity.activity.value?.line?.person).toEqual(erik);
});

test("each_read_is_logged_with_counts_only", async () => {
  const info = vi.spyOn(log, "info");
  const [notSent] = rowsAt(630);
  const live = rig();
  vi.spyOn(performance, "now").mockReturnValueOnce(100).mockReturnValueOnce(350.4);
  live.activity.pickActivityPerson(ANNA);
  await settled();
  const [first, second, third] = callAt(live.calls, 0).iids;
  if (first === undefined || second === undefined || third === undefined || notSent === undefined) {
    throw new Error("three rows were not asked");
  }

  callAt(live.calls, 0).answer({
    ok: true,
    value: [
      { iid: first, answer: { kind: "notLoggedIn", detail: "x" } },
      { iid: second, answer: { kind: "glabMissing" } },
      { iid: third, answer: { kind: "read", entries: [] } },
      { iid: notSent.iid, answer: { kind: "read", entries: [] } },
    ],
  });
  await settled();

  expect(info).toHaveBeenLastCalledWith("mergeRequests.activity_read", {
    asked: 3,
    answered: 3,
    failed: 2,
    ms: 250,
  });
});

test("a_person_change_hides_the_previous_persons_entries_at_once", async () => {
  const live = rig();
  live.activity.pickActivityPerson(ANNA);
  await settled();
  await answered(callAt(live.calls, 0));

  live.activity.pickActivityPerson(BEN);

  expect(entryKeys(live)).toEqual([]);
  expect(live.activity.activity.value?.status).toEqual({ kind: "loading", answered: 0, asked: 3 });
});

test("a_stored_choice_is_read_at_once_when_me_is_known", async () => {
  const storage = memoryStorage();
  storage.setItem(KEY, JSON.stringify({ [REPOSITORY]: { person: "me", range: "1w" } }));
  const live = rig({ storage });
  await settled();

  expect(asked(live.calls)).toEqual([["sam", [640, 639, 638]]]);
});

test("without_a_repository_nothing_is_stored", async () => {
  const live = rig();
  live.repository.value = null;

  live.activity.pickActivityPerson(ANNA);
  live.activity.turnActivityOff();
  await settled();

  expect(live.storage.items.size).toBe(0);
  expect(live.activity.activity.value).toBeNull();
});

test("a_storage_failure_is_logged", () => {
  const warn = vi.spyOn(log, "warn");
  const storage = memoryStorage();
  const live = rig({
    storage: {
      ...storage,
      setItem: () => {
        throw new Error("quota");
      },
    },
  });

  live.activity.pickActivityPerson(ANNA);

  expect(warn).toHaveBeenCalledWith("mergeRequests.activity_storage_failed", expect.anything());
});

test("a_failed_call_is_logged_as_every_row_failed", async () => {
  const info = vi.spyOn(log, "info");
  const live = rig();
  live.activity.pickActivityPerson(ANNA);
  await settled();

  callAt(live.calls, 0).answer({ ok: false, failure: { kind: "WorkerStopped" } });
  await settled();

  expect(info).toHaveBeenCalledWith("mergeRequests.activity_read", {
    asked: 3,
    answered: 0,
    failed: 3,
    ms: expect.any(Number),
  });
});
