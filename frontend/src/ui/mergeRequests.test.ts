import type { StorageLike } from "@vueuse/core";
import { afterEach, beforeAll, expect, test, vi } from "vitest";
import { nextTick, shallowRef, type ShallowRef } from "vue";

import {
  createFixtureCompareSource,
  isDiscussionId,
  isMergeRequestIid,
  log,
  type CheckedRow,
  type ContinueMergeReply,
  type DescriptionReply,
  type DiscussionDetails,
  type GitLabProject,
  type ListEnd,
  type LocalMerge,
  type MergeRequestIid,
  type MergeRequestPage,
  type MergeRequestPeople,
  type MergeRequestRow,
  type MergeRequestSource,
  type OpenReply,
  type PageOpened,
  type PeopleChangeReply,
  type PeopleSearchReply,
  type RerequestReply,
  type ResolveReply,
  type Person,
  type Reviewer,
  type RowActivity,
  type RowDiscussions,
  type DiscussionsAnswer,
  type OpenDiscussion,
  type SourceFailure,
  type SourceResult,
  type WebPage,
} from "../ipc";
import { NO_FILTERS, type ReviewFor } from "../mergeRequests";
import { RECHECK_PAUSE_MS } from "./glab";
import type { RowActing } from "./mergeRequestActions";
import { SEARCH_PAUSE_MS } from "./mergeRequestPeople";
import { rowReplyText } from "./mergeRequestRowReplyText";
import {
  createMergeRequests,
  type ListLoad,
  type MergeRequests,
  type Opening,
  type ProjectState,
} from "./mergeRequests";
import type { ReviewSort } from "./mergeRequestsShown";
import { registerMergeRequests, useMergeRequests, windowMergeRequests } from "./mergeRequestsStore";
import { openReplyText, type PageKind } from "./mergeRequestsText";
import type { Toast } from "./mergeRequestToasts";
import type { MergeRequestStep, Problem } from "./problem";
import type { Screen } from "./screen";

type Load = {
  readonly send: (page: MergeRequestPage) => void;
  readonly check: (row: CheckedRow) => void;
  readonly end: (result: SourceResult<ListEnd>) => void;
};

type Open = {
  readonly iid: MergeRequestIid;
  readonly answer: (result: SourceResult<OpenReply>) => void;
};

type Asked<T> = {
  readonly iid: MergeRequestIid;
  readonly answer: (result: SourceResult<T>) => void;
};

type DiscussionCall = {
  readonly iids: readonly MergeRequestIid[];
  readonly answer: (result: SourceResult<readonly RowDiscussions[]>) => void;
};

type ActivityCall = {
  readonly username: string;
  readonly iids: readonly MergeRequestIid[];
  readonly answer: (result: SourceResult<readonly RowActivity[]>) => void;
};

type Rig = {
  readonly slice: MergeRequests;
  readonly screen: ShallowRef<Screen>;
  readonly problems: Problem[];
  readonly loads: Load[];
  readonly opens: Open[];
  readonly resolves: Asked<ResolveReply>[];
  readonly continues: Asked<ContinueMergeReply>[];
  readonly localMerges: LocalMerge[];
  readonly rerequests: Asked<RerequestReply>[];
  readonly peopleChanges: Asked<PeopleChangeReply>[];
  readonly storage: MemoryStorage;
  readonly mode: ShallowRef<DiscussionDetails>;
  readonly discussionCalls: DiscussionCall[];
  readonly activityCalls: ActivityCall[];
  readonly calls: string[];
};

type MemoryStorage = StorageLike & { readonly items: Map<string, string> };

type Edit = Partial<MergeRequestSource>;

const T0 = 1_767_225_600_000;
const MICROTASKS = 10;
const REPOSITORY = "/home/sam/taskboard/.git";
const STOPPED: SourceFailure = { kind: "WorkerStopped" };
const FREE: LocalMerge = { kind: "free" };
const LOADED: SourceResult<ListEnd> = { ok: true, value: { kind: "loaded" } };
const JOB = "https://gitlab.example/taskboard/taskboard/-/jobs/9001";
const MR = "https://gitlab.example/taskboard/taskboard/-/merge_requests/639";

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
  vi.useRealTimers();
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

function iid(value: number): MergeRequestIid {
  if (!isMergeRequestIid(value)) {
    throw new Error(`${value} is not an iid`);
  }
  return value;
}

function webPage(address: string): WebPage {
  const page = [
    ...ROWS.map((row) => row.page),
    ...ROWS.flatMap((row) => row.pipeline?.failedJobs ?? []).map((job) => job.page),
  ].find((offered) => offered === address);
  if (page === undefined || page === null) {
    throw new Error(`the fixture offers no page ${address}`);
  }
  return page;
}

async function settled(): Promise<void> {
  for (let turn = 0; turn < MICROTASKS; turn += 1) {
    await Promise.resolve();
  }
}

function rig(edit: Edit = {}, storage = memoryStorage()): Rig {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(T0);
  const loads: Load[] = [];
  const opens: Open[] = [];
  const resolves: Asked<ResolveReply>[] = [];
  const continues: Asked<ContinueMergeReply>[] = [];
  const localMerges: LocalMerge[] = [];
  const rerequests: Asked<RerequestReply>[] = [];
  const peopleChanges: Asked<PeopleChangeReply>[] = [];
  const problems: Problem[] = [];
  const discussionCalls: DiscussionCall[] = [];
  const activityCalls: ActivityCall[] = [];
  const calls: string[] = [];
  const mode = shallowRef<DiscussionDetails>("full");
  const source: MergeRequestSource = {
    findGitLabProject: async () => ({ ok: true, value: { kind: "found", repository: REPOSITORY } }),
    askGitLabAgain: async () => {
      calls.push("askGitLabAgain");
      return { ok: true, value: null };
    },
    listMergeRequests: (onPage, onChecked) =>
      new Promise((resolve) => {
        calls.push("listMergeRequests");
        loads.push({ send: onPage, check: onChecked, end: resolve });
      }),
    openMergeRequest: (asked) =>
      new Promise((resolve) => {
        opens.push({ iid: asked, answer: resolve });
      }),
    openPage: async () => ({ ok: true, value: { kind: "opened" } }),
    resolveMergeRequest: (asked) =>
      new Promise((resolve) => {
        resolves.push({ iid: asked, answer: resolve });
      }),
    continueMergeRequest: (asked) =>
      new Promise((resolve) => {
        continues.push({ iid: asked, answer: resolve });
      }),
    findLocalMerge: async () => {
      const found = localMerges.shift() ?? FREE;
      return { ok: true, value: found };
    },
    rerequestReview: (asked) =>
      new Promise((resolve) => {
        rerequests.push({ iid: asked, answer: resolve });
      }),
    readJobLog: async () => ({ ok: true, value: { kind: "noLog" } }),
    readDiscussions: (asked) =>
      new Promise((resolve) => {
        calls.push("readDiscussions");
        discussionCalls.push({ iids: [...asked], answer: resolve });
      }),
    readActivity: (username, asked) =>
      new Promise((resolve) => {
        calls.push("readActivity");
        activityCalls.push({ username, iids: [...asked], answer: resolve });
      }),
    searchPeople: async () => ({ ok: true, value: { kind: "found", people: [] } }),
    changePeople: (asked) =>
      new Promise((resolve) => {
        peopleChanges.push({ iid: asked, answer: resolve });
      }),
    readDescription: async () => ({
      ok: true,
      value: { kind: "read", description: { blocks: [] } },
    }),
    uploadedImage: (key) => key,
    readLinks: async () => ({
      ok: true,
      value: { kind: "read", links: { epics: [], issues: [], commits: [] } },
    }),
    readDiscussionThread: async () => ({ ok: true, value: { kind: "notFound" } }),
    replyToDiscussion: async () => ({ ok: true, value: { kind: "sent" } }),
    resolveDiscussion: async () => ({ ok: true, value: { kind: "sent" } }),
    submitReview: async () => ({ ok: true, value: { kind: "sent" } }),
    previewMarkdown: async () => ({ ok: true, value: { kind: "read", preview: { blocks: [] } } }),
    ...edit,
  };
  const screen = shallowRef<Screen>({ kind: "files" });
  const slice = createMergeRequests({
    source,
    screen,
    report: (problem) => problems.push(problem),
    storage,
    discussionDetails: () => mode.value,
  });
  return {
    slice,
    screen,
    problems,
    loads,
    opens,
    resolves,
    continues,
    localMerges,
    rerequests,
    peopleChanges,
    storage,
    mode,
    discussionCalls,
    activityCalls,
    calls,
  };
}

function loadAt(live: Rig, index: number): Load {
  const load = live.loads[index];
  if (load === undefined) {
    throw new Error(`no load ${index}; ${live.loads.length} started`);
  }
  return load;
}

async function loaded(live: Rig, rows: readonly MergeRequestRow[] = ROWS): Promise<void> {
  live.slice.show();
  const load = loadAt(live, live.loads.length - 1);
  load.send({ me: "sam", rows });
  load.end(LOADED);
  await settled();
}

function iids(rows: readonly MergeRequestRow[]): number[] {
  return rows.map((row) => row.iid);
}

const CLEAN: CheckedRow["readiness"] = { kind: "mergesCleanly" };
const CONFLICTING: CheckedRow["readiness"] = {
  kind: "conflicts",
  also: [],
  count: { kind: "notCounted", why: { kind: "checking" } },
};

function checkedRow(value: number, readiness: CheckedRow["readiness"] = CLEAN): CheckedRow {
  return { iid: iid(value), readiness };
}

function readinessOf(live: Rig, value: number): MergeRequestRow["readiness"] | undefined {
  return live.slice.rows.value.find((row) => row.iid === value)?.readiness;
}

test("the seam refuses use before a slice is registered", () => {
  expect(() => useMergeRequests()).toThrow(
    "useMergeRequests() called before registerMergeRequests()",
  );
});

test("findProject shows the GitLab project; a failed call is reported and leaves it looking (catches an IPC failure not reported)", async () => {
  const found = rig();
  await found.slice.findProject();
  expect(found.slice.project.value).toEqual({ kind: "found", repository: REPOSITORY });

  const failing = rig({ findGitLabProject: async () => ({ ok: false, failure: STOPPED }) });
  await failing.slice.findProject();
  expect(failing.slice.project.value).toEqual({ kind: "looking" });
  expect(failing.problems).toEqual([{ action: "mergeRequests", step: "find", cause: STOPPED }]);
});

test("the_project_is_looking_until_the_first_answer", async () => {
  const none: GitLabProject = {
    kind: "none",
    why: { kind: "folderGone", folder: "/home/sam/gone" },
  };
  const looking: ProjectState = { kind: "looking" };
  const live = rig({ findGitLabProject: async () => ({ ok: true, value: none }) });
  expect(live.slice.project.value).toEqual(looking);

  await live.slice.findProject();

  expect(live.slice.project.value).toEqual(none);
  expect(live.problems).toEqual([]);
});

test("show opens the page and starts the first load; close returns to the files", () => {
  const live = rig();
  live.slice.show();
  expect(live.screen.value).toEqual({ kind: "mergeRequests" });
  const firstLoad: ListLoad = { kind: "loading", first: true };
  expect(live.slice.listing.value).toEqual(firstLoad);
  expect(live.loads).toHaveLength(1);

  live.slice.close();
  expect(live.screen.value).toEqual({ kind: "files" });
});

test("the first load shows each page as it arrives, then ends with its time (catches pages held back)", async () => {
  const live = rig();
  live.slice.show();
  const load = loadAt(live, 0);
  const [first, second] = [ROWS.slice(0, 20), ROWS.slice(20)];

  load.send({ me: "sam", rows: second });
  expect(iids(live.slice.rows.value)).toEqual(iids(second));
  expect(live.slice.me.value).toBe("sam");
  expect(live.slice.summary.value).toBe("20 of 20 merge requests");
  load.send({ me: "sam", rows: first });
  expect(iids(live.slice.rows.value)).toEqual(iids(ROWS));
  expect(live.slice.listing.value).toEqual({ kind: "loading", first: true });

  vi.setSystemTime(T0 + 5);
  load.end(LOADED);
  await settled();
  expect(live.slice.listing.value).toEqual({ kind: "done", end: { kind: "loaded" }, at: T0 + 5 });
});

test("no reload on show before 30 s; a show at 30 s reloads in the background (catches a reload on every show)", async () => {
  const live = rig();
  await loaded(live);
  live.slice.close();

  vi.setSystemTime(T0 + RECHECK_PAUSE_MS - 1);
  live.slice.show();
  expect(live.loads).toHaveLength(1);
  expect(live.screen.value).toEqual({ kind: "mergeRequests" });

  vi.setSystemTime(T0 + RECHECK_PAUSE_MS);
  live.slice.show();
  expect(live.loads).toHaveLength(2);
  expect(live.slice.listing.value).toEqual({ kind: "loading", first: false });
  expect(iids(live.slice.rows.value)).toEqual(iids(ROWS));
});

test("a reload keeps the old rows until its end, then swaps them in (catches a reload emptying the list)", async () => {
  const live = rig();
  await loaded(live);
  const kept = ROWS.slice(1);

  const reloading = live.slice.refresh();
  await settled();
  const reload = loadAt(live, 1);
  reload.send({ me: "anna", rows: kept.slice(0, 5) });
  reload.send({ me: "anna", rows: kept.slice(5) });
  expect(iids(live.slice.rows.value)).toEqual(iids(ROWS));
  expect(live.slice.me.value).toBe("sam");

  reload.end(LOADED);
  await reloading;
  expect(iids(live.slice.rows.value)).toEqual(iids(kept));
  expect(live.slice.me.value).toBe("anna");
});

function glabMissing(iidList: readonly MergeRequestIid[]): SourceResult<readonly RowDiscussions[]> {
  return {
    ok: true,
    value: iidList.map((each) => ({ iid: each, answer: { kind: "glabMissing" } })),
  };
}

test("a_buffered_refresh_replaces_details_only_at_its_swap", async () => {
  const live = rig();
  await loaded(live);
  const open = iids(ROWS.filter((row) => row.openDiscussions > 0));
  const [first] = live.discussionCalls;
  expect(first?.iids).toEqual(open);
  first?.answer(glabMissing(first.iids));
  await settled();
  const details = live.slice.discussions.value;
  expect(details.get(iid(639))?.kind).toBe("refused");

  const reloading = live.slice.refresh();
  await settled();
  const reload = loadAt(live, 1);
  reload.send({ me: "sam", rows: ROWS });
  expect(live.slice.discussions.value).toBe(details);
  expect(live.discussionCalls).toHaveLength(1);

  reload.end(LOADED);
  await reloading;
  expect(live.slice.discussions.value.get(iid(639))).toEqual({ kind: "loading" });
  expect(live.discussionCalls.map((call) => call.iids)).toEqual([open, open]);
});

test.each<ListEnd>([
  { kind: "failed", message: "glab timed out" },
  { kind: "glabMissing" },
  { kind: "notLoggedIn", detail: "no token" },
])(
  "a reload ending %j keeps the old rows and shows its end (catches a failure losing the list)",
  async (end) => {
    const live = rig();
    await loaded(live);

    const reloading = live.slice.refresh();
    await settled();
    const reload = loadAt(live, 1);
    reload.send({ me: "sam", rows: ROWS.slice(0, 3) });
    reload.end({ ok: true, value: end });
    await reloading;
    expect(iids(live.slice.rows.value)).toEqual(iids(ROWS));
    expect(live.slice.listing.value).toEqual({ kind: "done", end, at: T0 });
  },
);

test("a first load that fails after a page keeps that page (the sent pages stay)", async () => {
  const live = rig();
  live.slice.show();
  const load = loadAt(live, 0);
  load.send({ me: "sam", rows: ROWS.slice(0, 20) });
  load.end({ ok: true, value: { kind: "failed", message: "502" } });
  await settled();
  expect(live.slice.rows.value).toHaveLength(20);
});

test.each<ListEnd>([
  { kind: "notLoggedIn", detail: "no token" },
  { kind: "failed", message: "glab timed out" },
])(
  "Retry after a first load ending %j streams its pages as the first does (catches a buffered retry showing nothing)",
  async (end) => {
    const live = rig();
    live.slice.show();
    loadAt(live, 0).end({ ok: true, value: end });
    await settled();

    const retrying = live.slice.refresh();
    expect(live.slice.listing.value).toEqual({ kind: "loading", first: true });
    await settled();
    loadAt(live, 1).send({ me: "sam", rows: ROWS.slice(0, 20) });
    expect(iids(live.slice.rows.value)).toEqual(iids(ROWS.slice(0, 20)));
    expect(live.slice.me.value).toBe("sam");
    loadAt(live, 1).end(LOADED);
    await retrying;
    expect(iids(live.slice.rows.value)).toEqual(iids(ROWS.slice(0, 20)));
  },
);

test("Refresh of a loaded empty list streams its pages (catches the page blank until the end)", async () => {
  const live = rig();
  await loaded(live, []);

  const refreshing = live.slice.refresh();
  expect(live.slice.listing.value).toEqual({ kind: "loading", first: true });
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS.slice(0, 3) });
  expect(live.slice.rows.value).toHaveLength(3);
  loadAt(live, 1).end(LOADED);
  await refreshing;
});

test.each<[ListEnd, string | null]>([
  [{ kind: "loaded" }, null],
  [{ kind: "cut", limit: 500 }, null],
  [
    { kind: "glabMissing" },
    "glab is not installed (not found on PATH) — install glab, then Refresh.",
  ],
  [{ kind: "failed", message: "502" }, "glab failed: 502"],
])(
  "a load ending %j shows the failure %j, and none while the next load runs (catches the list end decided twice)",
  async (end, failure) => {
    const live = rig();
    expect(live.slice.failure.value).toBeNull();
    live.slice.show();
    loadAt(live, 0).end({ ok: true, value: end });
    await settled();
    expect(live.slice.failure.value).toBe(failure);

    const again = live.slice.refresh();
    expect(live.slice.failure.value).toBeNull();
    await settled();
    loadAt(live, 1).end(LOADED);
    await again;
  },
);

test("one load at a time: Refresh and show while loading start nothing (catches two loads racing)", async () => {
  const live = rig();
  live.slice.show();
  const refreshing = live.slice.refresh();
  vi.setSystemTime(T0 + RECHECK_PAUSE_MS * 2);
  live.slice.show();
  expect(live.loads).toHaveLength(1);
  expect(live.calls).toEqual(["listMergeRequests"]);
  await refreshing;
});

function gitLabCalls(live: Rig): string[] {
  return live.calls.filter((call) => call !== "readDiscussions");
}

test("refresh_asks_gitlab_again_before_listing", async () => {
  const live = rig();
  await loaded(live);
  vi.setSystemTime(T0 + RECHECK_PAUSE_MS);
  live.slice.show();
  loadAt(live, 1).end(LOADED);
  await settled();
  expect(gitLabCalls(live)).toEqual(["listMergeRequests", "listMergeRequests"]);

  const refreshing = live.slice.refresh();
  await settled();
  expect(gitLabCalls(live).slice(2)).toEqual(["askGitLabAgain", "listMergeRequests"]);
  loadAt(live, 2).end(LOADED);
  await refreshing;

  const info = vi.spyOn(log, "info");
  const asks: ((result: SourceResult<null>) => void)[] = [];
  const held = rig({
    askGitLabAgain: () =>
      new Promise((resolve) => {
        asks.push(resolve);
      }),
  });
  await loaded(held);
  const retrying = held.slice.refresh();
  expect(held.slice.listing.value).toEqual({ kind: "loading", first: false });
  await settled();
  expect(held.loads).toHaveLength(1);
  expect(held.slice.listing.value).toEqual({ kind: "loading", first: false });
  await held.slice.refresh();
  expect(asks).toHaveLength(1);
  asks[0]?.({ ok: false, failure: STOPPED });
  await settled();
  expect(held.loads).toHaveLength(2);
  expect(info).toHaveBeenCalledWith("mergeRequests.ask_again_failed", { kind: "WorkerStopped" });
  loadAt(held, 1).end(LOADED);
  await retrying;
  expect(held.slice.listing.value.kind).toBe("done");
});

test("a failed first list call is reported and leaves nothing loaded, so the next show tries again", async () => {
  const live = rig();
  live.slice.show();
  loadAt(live, 0).send({ me: "sam", rows: ROWS.slice(0, 2) });
  loadAt(live, 0).end({ ok: false, failure: STOPPED });
  await settled();

  expect(live.problems).toEqual([{ action: "mergeRequests", step: "list", cause: STOPPED }]);
  expect(live.slice.listing.value).toEqual({ kind: "notLoaded" });
  expect(live.slice.rows.value).toEqual([]);
  live.slice.show();
  expect(live.loads).toHaveLength(2);
});

test("a_failed_first_load_drops_the_details_so_the_next_load_asks_its_rows_again", async () => {
  const live = rig();
  const page = ROWS.slice(0, 20);
  const open = iids(page.filter((row) => row.openDiscussions > 0));
  live.slice.show();
  loadAt(live, 0).send({ me: "sam", rows: page });
  live.discussionCalls[0]?.answer({ ok: false, failure: STOPPED });
  await settled();
  expect(live.slice.discussions.value.get(iid(open[0] ?? 0))?.kind).toBe("failed");
  loadAt(live, 0).end({ ok: false, failure: STOPPED });
  await settled();
  expect(live.slice.discussions.value.size).toBe(0);

  live.slice.show();
  loadAt(live, 1).send({ me: "sam", rows: page });
  expect(live.discussionCalls.map((call) => call.iids)).toEqual([open, open]);
  expect(live.slice.discussions.value.get(iid(open[0] ?? 0))).toEqual({ kind: "loading" });
});

test("a_refresh_drops_every_rows_links", async () => {
  const live = rig();
  await loaded(live);
  live.slice.askLinks(iid(640));
  await settled();
  live.slice.askLinks(iid(639));
  await settled();
  const read = { kind: "read", links: { epics: [], issues: [], commits: [] } };
  expect([...live.slice.links.value.values()]).toEqual([read, read]);

  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS });
  expect(live.slice.links.value.size).toBe(2);
  loadAt(live, 1).end({ ok: true, value: { kind: "failed", message: "502" } });
  await reloading;
  expect(live.slice.links.value.size).toBe(2);

  const swapping = live.slice.refresh();
  await settled();
  loadAt(live, 2).send({ me: "sam", rows: ROWS });
  loadAt(live, 2).end(LOADED);
  await swapping;
  expect(live.slice.links.value.size).toBe(0);
});

test("a_failed_first_load_drops_the_links", async () => {
  const live = rig();
  live.slice.show();
  loadAt(live, 0).send({ me: "sam", rows: ROWS.slice(0, 2) });
  live.slice.askLinks(iid(640));
  await settled();
  expect(live.slice.links.value.get(iid(640))?.kind).toBe("read");

  loadAt(live, 0).end({ ok: false, failure: STOPPED });
  await settled();
  expect(live.slice.links.value.size).toBe(0);
});

test("the_slice_holds_only_the_public_part_of_the_link_queue", () => {
  expect("dropped" in rig().slice).toBe(false);
});

test("switching_to_full_asks_one_round_and_only_a_show_after_30_s_reloads_and_asks_it_again", async () => {
  const live = rig();
  live.mode.value = "off";
  await loaded(live);
  live.slice.close();
  const open = ROWS.filter((row) => row.openDiscussions > 0);
  live.mode.value = "full";
  await nextTick();
  expect(live.discussionCalls.map((call) => call.iids)).toEqual([iids(open)]);
  live.discussionCalls[0]?.answer({
    ok: true,
    value: open.map((row) => ({ iid: row.iid, answer: { kind: "open", discussions: [] } })),
  });
  await settled();

  vi.setSystemTime(T0 + RECHECK_PAUSE_MS - 1);
  live.slice.show();
  await settled();
  expect([live.loads.length, live.discussionCalls.length]).toEqual([1, 1]);

  live.slice.close();
  vi.setSystemTime(T0 + RECHECK_PAUSE_MS);
  live.slice.show();
  loadAt(live, 1).send({ me: "sam", rows: ROWS });
  expect(live.discussionCalls).toHaveLength(1);
  loadAt(live, 1).end(LOADED);
  await settled();
  expect(live.discussionCalls.map((call) => call.iids)).toEqual([iids(open), iids(open)]);
});

test("the_slice_holds_only_the_public_part_of_the_discussion_queue", () => {
  const live = rig();
  expect("listed" in live.slice).toBe(false);
  expect("replaced" in live.slice).toBe(false);
  live.mode.value = "lazy";
  live.slice.askDiscussions(iid(639));
  expect(live.discussionCalls.map((call) => call.iids)).toEqual([[639]]);
});

test("a failed reload call is reported and keeps the list and its last end", async () => {
  const live = rig();
  await loaded(live);

  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).end({ ok: false, failure: STOPPED });
  await reloading;

  expect(live.problems).toEqual([{ action: "mergeRequests", step: "list", cause: STOPPED }]);
  expect(live.slice.listing.value).toEqual({ kind: "done", end: { kind: "loaded" }, at: T0 });
  expect(iids(live.slice.rows.value)).toEqual(iids(ROWS));
});

test("listedAt is null through the first load and its end's time once listed (catches an age before the list)", async () => {
  const live = rig();
  live.slice.show();
  loadAt(live, 0).send({ me: "sam", rows: ROWS });
  expect(live.slice.listedAt.value).toBeNull();
  vi.setSystemTime(T0 + 5);
  loadAt(live, 0).end({ ok: true, value: { kind: "cut", limit: 100 } });
  await settled();
  expect(live.slice.listedAt.value).toBe(T0 + 5);
});

test.each<SourceResult<ListEnd>>([
  { ok: true, value: { kind: "failed", message: "502" } },
  { ok: true, value: { kind: "notLoggedIn", detail: "no token" } },
  { ok: false, failure: STOPPED },
])("a first load ending %j leaves listedAt null", async (end) => {
  const live = rig();
  live.slice.show();
  loadAt(live, 0).send({ me: "sam", rows: ROWS.slice(0, 20) });
  loadAt(live, 0).end(end);
  await settled();
  expect(live.slice.listedAt.value).toBeNull();
});

test("a refresh keeps listedAt while it runs and writes its end's time once listed (catches the age reset at the click)", async () => {
  const live = rig();
  await loaded(live);
  vi.setSystemTime(T0 + 7);
  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS });
  expect(live.slice.listedAt.value).toBe(T0);
  vi.setSystemTime(T0 + 9);
  loadAt(live, 1).end(LOADED);
  await reloading;
  expect(live.slice.listedAt.value).toBe(T0 + 9);
});

test.each<SourceResult<ListEnd>>([
  { ok: true, value: { kind: "failed", message: "glab timed out" } },
  { ok: false, failure: STOPPED },
])(
  "a refresh ending %j keeps the shown list's listedAt (catches the age of a list never shown)",
  async (end) => {
    const live = rig();
    await loaded(live);
    vi.setSystemTime(T0 + 9);
    const reloading = live.slice.refresh();
    await settled();
    loadAt(live, 1).end(end);
    await reloading;
    expect(live.slice.listedAt.value).toBe(T0);
  },
);

test("a refresh whose call throws keeps listedAt", async () => {
  let calls = 0;
  const live = rig({
    listMergeRequests: async () => {
      calls += 1;
      if (calls > 1) {
        throw new Error("unreadable page");
      }
      return { ok: true, value: { kind: "loaded" } };
    },
  });
  await live.slice.refresh();
  vi.setSystemTime(T0 + 9);
  await live.slice.refresh();
  expect(live.problems).toHaveLength(1);
  expect(live.slice.listedAt.value).toBe(T0);
});

test("a thrown list call is reported as unexpected", async () => {
  const live = rig({
    listMergeRequests: () => Promise.reject(new Error("unreadable page")),
  });
  await live.slice.refresh();
  expect(live.problems).toEqual([
    {
      action: "mergeRequests",
      step: "list",
      cause: { kind: "Unexpected", message: "unreadable page" },
    },
  ]);
});

test("a first load's checked row changes that row's readiness, also with the page closed, and nothing else (catches a local result never shown)", async () => {
  const live = rig();
  await loaded(live);
  const others = live.slice.rows.value.filter((row) => row.iid !== 640);
  expect(readinessOf(live, 640)).toEqual(CONFLICTING);

  loadAt(live, 0).check(checkedRow(640));
  expect(readinessOf(live, 640)).toEqual(CLEAN);
  expect(live.slice.rows.value.filter((row) => row.iid !== 640)).toEqual(others);

  live.slice.close();
  const counted: CheckedRow["readiness"] = {
    kind: "conflicts",
    also: [],
    count: {
      kind: "counted",
      lines: { added: 0, deleted: 0, conflicting: 4 },
      paths: ["src/board/card.ts"],
      morePaths: 0,
      notText: 0,
    },
  };
  loadAt(live, 0).check(checkedRow(638, counted));
  expect(readinessOf(live, 638)).toEqual(counted);
  expect(live.problems).toEqual([]);
});

test("a refresh's checked row arriving while it is buffered lands in the swapped rows, and one after the swap in the rows (catches results applied to the old rows)", async () => {
  const live = rig();
  await loaded(live);
  const reloading = live.slice.refresh();
  await settled();
  const reload = loadAt(live, 1);
  reload.send({ me: "sam", rows: ROWS });
  reload.check(checkedRow(640));
  expect(readinessOf(live, 640)).toEqual(CONFLICTING);

  reload.end(LOADED);
  await reloading;
  expect(readinessOf(live, 640)).toEqual(CLEAN);
  reload.check(checkedRow(635));
  expect(readinessOf(live, 635)).toEqual(CLEAN);
  expect(live.problems).toEqual([]);
});

test("an older load's checked row lands while its rows are shown and is dropped once a newer load's rows are (catches a stale result over fresh rows)", async () => {
  const live = rig();
  await loaded(live);
  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS });
  loadAt(live, 0).check(checkedRow(640));
  expect(readinessOf(live, 640)).toEqual(CLEAN);

  loadAt(live, 1).end(LOADED);
  await reloading;
  loadAt(live, 0).check(checkedRow(635));
  expect(readinessOf(live, 640)).toEqual(CONFLICTING);
  expect(readinessOf(live, 635)).toEqual({ kind: "checking" });
  expect(live.problems).toEqual([]);
});

test.each<SourceResult<ListEnd>>([
  { ok: true, value: { kind: "failed", message: "502" } },
  { ok: false, failure: STOPPED },
])(
  "a refresh ending %j never lets its checked rows touch the shown rows (catches a failed load's results shown)",
  async (result) => {
    const live = rig();
    await loaded(live);
    const reloading = live.slice.refresh();
    await settled();
    const reload = loadAt(live, 1);
    reload.send({ me: "sam", rows: ROWS });
    reload.check(checkedRow(640));
    reload.end(result);
    await reloading;
    reload.check(checkedRow(635));

    expect(readinessOf(live, 640)).toEqual(CONFLICTING);
    expect(readinessOf(live, 635)).toEqual({ kind: "checking" });
  },
);

test("a checked row with an iid that is not listed changes nothing and reports nothing", async () => {
  const live = rig();
  await loaded(live);
  const before = live.slice.rows.value;
  loadAt(live, 0).check(checkedRow(1));
  expect(live.slice.rows.value).toEqual(before);
  expect(live.problems).toEqual([]);
});

test("the summary counts shown and loaded rows and says when the list was cut, also through a failed reload", async () => {
  const live = rig();
  live.slice.show();
  loadAt(live, 0).send({ me: "sam", rows: ROWS });
  loadAt(live, 0).end({ ok: true, value: { kind: "cut", limit: 500 } });
  await settled();
  const cut = live.slice.summary.value;
  expect(cut).toContain("40 of 40 merge requests");
  expect(cut).not.toBe("40 of 40 merge requests");

  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).end({ ok: true, value: { kind: "failed", message: "502" } });
  await reloading;
  expect(live.slice.summary.value).toBe(cut);

  const again = live.slice.refresh();
  await settled();
  loadAt(live, 2).send({ me: "sam", rows: ROWS });
  loadAt(live, 2).end(LOADED);
  await again;
  expect(live.slice.summary.value).toBe("40 of 40 merge requests");
});

test("filters narrow the shown rows and the choices, and are remembered through createRememberedFilters per repository", async () => {
  const storage = memoryStorage();
  const live = rig({}, storage);
  await live.slice.findProject();
  await loaded(live);

  live.slice.click("assignee", { kind: "me" }, false);
  const mine = ROWS.filter((row) => row.assignees.some((person) => person.username === "sam"));
  expect(iids(live.slice.shownRows.value)).toEqual(iids(mine));
  expect(live.slice.summary.value).toBe(`${mine.length} of 40 merge requests`);
  expect(live.slice.choices.value.assignee[0]).toEqual({
    value: { kind: "me" },
    label: "Me",
    count: mine.length,
    state: "included",
  });
  live.slice.setDraft("ready");
  live.slice.click("label", { kind: "none" }, false);
  expect(live.slice.choices.value.label[0]?.state).toBe("included");
  expect(live.slice.shownRows.value.every((row) => !row.draft && row.labels.length === 0)).toBe(
    true,
  );
  expect(JSON.parse(storage.items.get("yamt.mergeRequests.filters") ?? "null")).toEqual({
    [REPOSITORY]: { assignee: ["me"], reviewer: [], label: ["none"], draft: "ready" },
  });

  const reopened = rig({}, storage);
  expect(reopened.slice.filters.value.draft).toBe("all");
  await reopened.slice.findProject();
  expect(reopened.slice.filters.value).toEqual(live.slice.filters.value);

  live.slice.clear("label");
  expect(live.slice.filters.value.label).toEqual([]);
  expect(live.slice.filters.value.draft).toBe("ready");
  live.slice.clearAll();
  expect(live.slice.shownRows.value).toHaveLength(40);
  expect(storage.items.get("yamt.mergeRequests.filters")).toBe("{}");
});

test("shift_click_excludes_and_the_filter_is_stored_with_not; a plain click on it turns it off", async () => {
  const storage = memoryStorage();
  const live = rig({}, storage);
  await live.slice.findProject();
  await loaded(live);

  live.slice.click("assignee", { kind: "me" }, true);
  live.slice.click("label", { kind: "label", title: "frontend" }, false);
  expect(iids(live.slice.shownRows.value)).toEqual([639, 627, 623, 619, 607, 603]);
  expect(live.slice.choices.value.assignee[0]?.state).toBe("excluded");
  expect(JSON.parse(storage.items.get("yamt.mergeRequests.filters") ?? "null")).toEqual({
    [REPOSITORY]: { assignee: ["not:me"], reviewer: [], label: ["label:frontend"], draft: "all" },
  });

  live.slice.click("assignee", { kind: "me" }, false);
  expect(live.slice.filters.value.assignee).toEqual([]);
});

test("without a GitLab project a filter is not remembered (catches filters stored under no repository)", async () => {
  const live = rig();
  await loaded(live);
  live.slice.click("assignee", { kind: "me" }, false);
  expect(live.slice.filters.value.assignee).toEqual([]);
  expect(live.storage.items.size).toBe(0);
});

test("a reviewer choice counts reviewers, not assignees", async () => {
  const live = rig();
  await loaded(live);
  const none = live.slice.choices.value.reviewer.find((choice) => choice.value.kind === "none");
  expect(none?.count).toBe(ROWS.filter((row) => row.reviewers.length === 0).length);
});

function titleOf(value: number): string {
  return ROWS.find((row) => row.iid === value)?.title ?? "";
}

function shownToasts(live: Rig): Omit<Toast, "id">[] {
  return live.slice.toasts.value.map(({ id: _id, ...toast }) => toast);
}

test("opening shows fetching, then nothing in the row; a refusal is a toast (catches the row staying busy)", async () => {
  const live = rig();
  await loaded(live);
  const [first, second] = [iid(640), iid(639)];

  const opening = live.slice.openChanges(first);
  const refusing = live.slice.openChanges(second);
  const fetching: Opening = { kind: "fetching" };
  expect(live.slice.openings.value.get(first)).toEqual(fetching);
  await live.slice.openChanges(first);
  expect(live.opens.map((open) => open.iid)).toEqual([first, second]);

  live.opens[0]?.answer({ ok: true, value: { kind: "opened" } });
  live.opens[1]?.answer({ ok: true, value: { kind: "alreadyOpen" } });
  await Promise.all([opening, refusing]);
  expect(live.slice.openings.value.size).toBe(0);
  expect(shownToasts(live)).toEqual([
    {
      iid: second,
      title: titleOf(639),
      text: openReplyText({ kind: "alreadyOpen" }, second),
      refused: true,
    },
  ]);

  const again = live.slice.openChanges(second);
  expect(live.slice.openings.value.get(second)).toEqual({ kind: "fetching" });
  live.opens[2]?.answer({ ok: true, value: { kind: "opened" } });
  await again;
  expect(live.slice.openings.value.has(second)).toBe(false);
  expect(shownToasts(live)).toHaveLength(1);
});

test("a failed open call is reported and clears the row's state", async () => {
  const live = rig();
  const asked = iid(638);
  const opening = live.slice.openChanges(asked);
  live.opens[0]?.answer({ ok: false, failure: STOPPED });
  await opening;
  expect(live.problems).toEqual([{ action: "mergeRequests", step: "open", cause: STOPPED }]);
  expect(live.slice.openings.value.has(asked)).toBe(false);
  expect(live.slice.toasts.value).toEqual([]);
});

test.each<[PageKind, string, PageOpened, string | null]>([
  ["job", JOB, { kind: "opened" }, null],
  [
    "job",
    JOB,
    { kind: "notOffered" },
    "This job's page was not listed by GitLab, so yamt did not open it.",
  ],
  ["job", JOB, { kind: "failed", message: "no opener" }, "Could not open the browser: no opener"],
  ["mergeRequest", MR, { kind: "opened" }, null],
  [
    "mergeRequest",
    MR,
    { kind: "notOffered" },
    "This merge request's page was not listed by GitLab, so yamt did not open it.",
  ],
  [
    "mergeRequest",
    MR,
    { kind: "failed", message: "no opener" },
    "Could not open the browser: no opener",
  ],
])(
  "a %s click on %s answered %j leaves the page problem %j",
  async (clicked, address, answer, words) => {
    const pages: WebPage[] = [];
    const live = rig({
      openPage: async (page) => {
        pages.push(page);
        return { ok: true, value: answer };
      },
    });
    await live.slice.openPage(clicked, webPage(address));
    expect(pages).toEqual([address]);
    expect(live.slice.pageProblem.value).toBe(words);
    live.slice.dismissPageProblem();
    expect(live.slice.pageProblem.value).toBeNull();
  },
);

test("an opened page clears an earlier page problem, whichever kind it was", async () => {
  let answer: SourceResult<PageOpened> = { ok: true, value: { kind: "notOffered" } };
  const live = rig({ openPage: async () => answer });
  await live.slice.openPage("job", webPage(JOB));
  answer = { ok: true, value: { kind: "opened" } };
  await live.slice.openPage("mergeRequest", webPage(MR));
  expect(live.slice.pageProblem.value).toBeNull();
});

test.each<[PageKind, string, MergeRequestStep]>([
  ["job", JOB, "job"],
  ["mergeRequest", MR, "mergeRequest"],
])(
  "a failed %s page call is reported at its own step and leaves no page problem",
  async (clicked, address, step) => {
    const live = rig({ openPage: async () => ({ ok: false, failure: STOPPED }) });
    await live.slice.openPage(clicked, webPage(address));
    expect(live.problems).toEqual([{ action: "mergeRequests", step, cause: STOPPED }]);
    expect(live.slice.pageProblem.value).toBeNull();
  },
);

test("the seam hands every header and the page the window's one slice; problems reach the window's bar", async () => {
  registerMergeRequests(rig().slice);
  const problem = shallowRef<Problem | null>(null);
  const screen = shallowRef<Screen>({ kind: "files" });
  const failing: MergeRequestSource = {
    ...createFixtureCompareSource(log, "", {}),
    findGitLabProject: async () => ({ ok: false, failure: STOPPED }),
  };
  vi.spyOn(console, "error").mockImplementation(() => undefined);

  const settings = shallowRef<{ readonly discussionDetails: DiscussionDetails }>({
    discussionDetails: "full",
  });
  const slice = windowMergeRequests(failing, { screen, problem, settings });
  expect(useMergeRequests()).toBe(slice);
  await slice.findProject();
  expect(problem.value).toEqual({ action: "mergeRequests", step: "find", cause: STOPPED });
  slice.show();
  expect(screen.value).toEqual({ kind: "mergeRequests" });
});

test("the_window_setting_drives_the_slice", async () => {
  const asked: MergeRequestIid[][] = [];
  const source: MergeRequestSource = {
    ...createFixtureCompareSource(log, "?mr=list", {}),
    readDiscussions: async (iidList) => {
      asked.push([...iidList]);
      return glabMissing(iidList);
    },
  };
  const settings = shallowRef<{ readonly discussionDetails: DiscussionDetails }>({
    discussionDetails: "off",
  });
  const slice = windowMergeRequests(source, {
    screen: shallowRef<Screen>({ kind: "files" }),
    problem: shallowRef<Problem | null>(null),
    settings,
  });

  await slice.refresh();
  expect(slice.rows.value).toHaveLength(ROWS.length);
  expect(slice.discussionDetails.value).toBe("off");
  expect(asked).toEqual([]);

  settings.value = { discussionDetails: "full" };
  await nextTick();
  await settled();
  expect(slice.discussionDetails.value).toBe("full");
  expect(asked).toEqual([iids(ROWS.filter((row) => row.openDiscussions > 0))]);
  expect(slice.discussions.value.get(iid(639))).toEqual({
    kind: "refused",
    answer: { kind: "glabMissing" },
  });
});

const MERGING_640: LocalMerge = { kind: "merging", iid: 640, windowOpen: false };
const STARTED_640: ResolveReply = {
  kind: "started",
  started: { branch: "feature/fixture-640", target: "main", conflicts: true },
};

function askedAt<T>(asked: readonly Asked<T>[], index: number): Asked<T> {
  const found = asked[index];
  if (found === undefined) {
    throw new Error(`no call ${index}; ${asked.length} made`);
  }
  return found;
}

test("a resolve runs, then frees the row with its reply as a toast, and the local merge is read after the reply (catches a stale Resolve after a start)", async () => {
  const live = rig();
  await loaded(live);
  live.localMerges.push(MERGING_640);
  const asked = iid(640);
  const resolving = live.slice.resolve(asked);
  const running: RowActing = { kind: "running" };
  expect(live.slice.actions.value.get(asked)).toEqual(running);
  expect(live.slice.localMerge.value).toEqual(FREE);

  askedAt(live.resolves, 0).answer({ ok: true, value: STARTED_640 });
  await resolving;
  expect(live.slice.actions.value.has(asked)).toBe(false);
  expect(shownToasts(live)).toEqual([
    {
      iid: asked,
      title: titleOf(640),
      ...rowReplyText({ kind: "resolve", reply: STARTED_640 }, asked),
    },
  ]);
  expect(live.slice.localMerge.value).toEqual(MERGING_640);
  expect(live.resolves.map((each) => each.iid)).toEqual([asked]);
});

test("a continue runs, then frees the row with its reply as a toast, and the local merge is read after the reply", async () => {
  const live = rig();
  const open: LocalMerge = { ...MERGING_640, windowOpen: true };
  live.localMerges.push(open);
  const asked = iid(640);
  const continuing = live.slice.continueMerge(asked);
  expect(live.slice.actions.value.get(asked)).toEqual({ kind: "running" });

  const opened: ContinueMergeReply = {
    kind: "opened",
    branch: "feature/fixture-640",
    target: "main",
  };
  askedAt(live.continues, 0).answer({ ok: true, value: opened });
  await continuing;
  expect(live.slice.actions.value.has(asked)).toBe(false);
  expect(shownToasts(live)).toEqual([
    { iid: asked, title: "", ...rowReplyText({ kind: "continue", reply: opened }, asked) },
  ]);
  expect(live.slice.localMerge.value).toEqual(open);
  expect(live.continues.map((each) => each.iid)).toEqual([asked]);
});

test("a second click while the row runs sends nothing; another row runs beside it", async () => {
  const live = rig();
  const [first, second] = [iid(640), iid(636)];
  const resolving = live.slice.resolve(first);
  await live.slice.resolve(first);
  await live.slice.continueMerge(first);
  const other = live.slice.resolve(second);
  expect(live.resolves.map((each) => each.iid)).toEqual([first, second]);
  expect(live.continues).toEqual([]);

  askedAt(live.resolves, 0).answer({ ok: true, value: STARTED_640 });
  const refused: ResolveReply = {
    kind: "refused",
    refusal: { kind: "alreadyMerging", iid: 640 },
  };
  askedAt(live.resolves, 1).answer({ ok: true, value: refused });
  await Promise.all([resolving, other]);
  expect(live.slice.toasts.value.map((toast) => [toast.iid, toast.refused])).toEqual([
    [first, false],
    [second, true],
  ]);
});

test("the next click runs the row again and its reply replaces the row's toast", async () => {
  const live = rig();
  const asked = iid(640);
  const resolving = live.slice.resolve(asked);
  askedAt(live.resolves, 0).answer({ ok: true, value: STARTED_640 });
  await resolving;
  const continuing = live.slice.continueMerge(asked);
  expect(live.slice.actions.value.get(asked)).toEqual({ kind: "running" });
  askedAt(live.continues, 0).answer({ ok: true, value: { kind: "ended" } });
  await continuing;
  expect(shownToasts(live)).toEqual([
    {
      iid: asked,
      title: "",
      ...rowReplyText({ kind: "continue", reply: { kind: "ended" } }, asked),
    },
  ]);
});

test.each(["resolve", "continue"] as const)(
  "a failed %s call is reported, clears the row and reads no local merge",
  async (step) => {
    const live = rig();
    live.localMerges.push(MERGING_640);
    const asked = iid(640);
    const acting = step === "resolve" ? live.slice.resolve(asked) : live.slice.continueMerge(asked);
    if (step === "resolve") {
      askedAt(live.resolves, 0).answer({ ok: false, failure: STOPPED });
    } else {
      askedAt(live.continues, 0).answer({ ok: false, failure: STOPPED });
    }
    await acting;
    expect(live.problems).toEqual([{ action: "mergeRequests", step, cause: STOPPED }]);
    expect(live.slice.actions.value.has(asked)).toBe(false);
    expect(live.slice.toasts.value).toEqual([]);
    expect(live.slice.localMerge.value).toEqual(FREE);
  },
);

test("the local merge is read at show and at checkLocalMerge (catches a merge window closed meanwhile)", async () => {
  const live = rig();
  live.localMerges.push(MERGING_640, { kind: "free" });
  live.slice.show();
  await settled();
  expect(live.slice.localMerge.value).toEqual(MERGING_640);
  await live.slice.checkLocalMerge();
  expect(live.slice.localMerge.value).toEqual(FREE);
});

test("a failed local merge read is reported and keeps what was known", async () => {
  let answers: SourceResult<LocalMerge>[] = [
    { ok: true, value: MERGING_640 },
    { ok: false, failure: STOPPED },
  ];
  const live = rig({
    findLocalMerge: async () => {
      const [next, ...rest] = answers;
      answers = rest;
      return next ?? { ok: true, value: FREE };
    },
  });
  await live.slice.checkLocalMerge();
  await live.slice.checkLocalMerge();
  expect(live.slice.localMerge.value).toEqual(MERGING_640);
  expect(live.problems).toEqual([{ action: "mergeRequests", step: "localMerge", cause: STOPPED }]);
});

const NOV_5 = { year: 2026, month: 11, day: 5 };
const DEC_24 = { year: 2026, month: 12, day: 24 };
const DUE_KEY = "yamt.mergeRequests.dueDates";

function storedDueDates(live: Rig): unknown {
  return JSON.parse(live.storage.items.get(DUE_KEY) ?? "null");
}

async function dated(): Promise<Rig> {
  const live = rig();
  await live.slice.findProject();
  await loaded(live);
  live.slice.setDueDate(iid(640), NOV_5);
  live.slice.setDueDate(iid(630), DEC_24);
  return live;
}

test("a_complete_load_drops_due_dates_of_merge_requests_it_no_longer_lists, the first load and a swapped-in refresh alike", async () => {
  const storage = memoryStorage();
  storage.setItem(
    DUE_KEY,
    JSON.stringify({ [REPOSITORY]: { "1": "2026-11-05", "639": "2026-11-05" } }),
  );
  const first = rig({}, storage);
  await first.slice.findProject();
  expect([...first.slice.dueDates.value.keys()]).toEqual([1, 639]);
  await loaded(first);
  expect([...first.slice.dueDates.value.keys()]).toEqual([639]);

  const live = await dated();
  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS.filter((row) => row.iid !== 640) });
  expect([...live.slice.dueDates.value.keys()]).toEqual([630, 640]);
  loadAt(live, 1).end(LOADED);
  await reloading;
  expect(live.slice.dueDates.value).toEqual(new Map([[630, DEC_24]]));
  expect(storedDueDates(live)).toEqual({ [REPOSITORY]: { "630": "2026-12-24" } });
});

test.each<SourceResult<ListEnd>>([
  { ok: true, value: { kind: "cut", limit: 500 } },
  { ok: true, value: { kind: "failed", message: "502" } },
  { ok: true, value: { kind: "glabMissing" } },
  { ok: true, value: { kind: "notLoggedIn", detail: "no token" } },
  { ok: false, failure: STOPPED },
])("a_cut_or_failed_load_keeps_every_due_date: %j", async (result) => {
  const live = await dated();
  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS.slice(20) });
  loadAt(live, 1).end(result);
  await reloading;
  expect([...live.slice.dueDates.value.keys()]).toEqual([630, 640]);
  expect(storedDueDates(live)).toEqual({
    [REPOSITORY]: { "630": "2026-12-24", "640": "2026-11-05" },
  });
});

test("dated_rows_come_first_in_shown_rows, soonest first, and a cleared date puts its row back", async () => {
  const live = await dated();
  live.slice.setDueDate(iid(620), DEC_24);
  expect(iids(live.slice.shownRows.value).slice(0, 5)).toEqual([640, 630, 620, 639, 638]);

  live.slice.click("label", { kind: "label", title: "frontend" }, false);
  expect(iids(live.slice.shownRows.value).slice(0, 2)).toEqual([639, 635]);
  live.slice.clearAll();

  live.slice.setDueDate(iid(640), null);
  expect(iids(live.slice.shownRows.value).slice(0, 3)).toEqual([630, 620, 640]);
  expect(live.slice.rows.value).toEqual(ROWS);
});

const RE_REQUESTED: readonly Reviewer[] = [
  { person: { username: "chiara", name: "Chiara Rossi", picture: null }, state: "requested" },
];

function reviewersOf(rows: readonly MergeRequestRow[], value: number): readonly Reviewer[] {
  return rows.find((row) => row.iid === value)?.reviewers ?? [];
}

test("a_rerequest_reply_replaces_that_rows_reviewers_in_rows_and_in_a_buffering_refresh", async () => {
  const live = rig();
  await loaded(live);
  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS });

  const asking = live.slice.rerequestReview(iid(638), "chiara");
  askedAt(live.rerequests, 0).answer({
    ok: true,
    value: { kind: "requested", reviewers: RE_REQUESTED },
  });
  await asking;
  expect(reviewersOf(live.slice.rows.value, 638)).toEqual(RE_REQUESTED);
  expect(live.slice.rows.value.filter((row) => row.iid !== 638)).toEqual(
    ROWS.filter((row) => row.iid !== 638),
  );

  loadAt(live, 1).end(LOADED);
  await reloading;
  expect(reviewersOf(live.slice.rows.value, 638)).toEqual(RE_REQUESTED);
  expect(live.slice.rerequests.value.size).toBe(0);
});

test("a_rerequest_still_rewrites_only_the_reviewers", async () => {
  const live = rig();
  await loaded(live);
  const asking = live.slice.rerequestReview(iid(638), "chiara");
  askedAt(live.rerequests, 0).answer({
    ok: true,
    value: { kind: "requested", reviewers: RE_REQUESTED },
  });
  await asking;
  expect(rowOf(live.slice.rows.value, 638)).toEqual({
    ...rowOf(ROWS, 638),
    reviewers: RE_REQUESTED,
  });
});

const ERIK: Person = { username: "erik", name: "Erik Lund", picture: null };
const ADD_ERIK = { group: "reviewers", action: "add", username: "erik" } as const;

function rowOf(rows: readonly MergeRequestRow[], value: number): MergeRequestRow {
  const found = rows.find((row) => row.iid === value);
  if (found === undefined) {
    throw new Error(`no row !${value}`);
  }
  return found;
}

function erikReviews(value: number): MergeRequestPeople {
  return {
    assignees: rowOf(ROWS, value).assignees,
    reviewers: [{ person: ERIK, state: "requested" }],
  };
}

async function erikAdded(live: Rig, value: number, call: number): Promise<void> {
  const adding = live.slice.changePeople(iid(value), ADD_ERIK);
  await settled();
  askedAt(live.peopleChanges, call).answer({
    ok: true,
    value: { kind: "changed", people: erikReviews(value) },
  });
  await adding;
}

test("a_people_change_rewrites_both_lists_in_rows_and_in_a_buffering_refresh", async () => {
  const live = rig();
  await loaded(live);
  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS });

  const people: MergeRequestPeople = {
    assignees: [ERIK],
    reviewers: [{ person: ERIK, state: "requested" }],
  };
  const changing = live.slice.changePeople(iid(638), ADD_ERIK);
  await settled();
  askedAt(live.peopleChanges, 0).answer({ ok: true, value: { kind: "changed", people } });
  await changing;
  const changed = { ...rowOf(ROWS, 638), ...people };
  expect(rowOf(live.slice.rows.value, 638)).toEqual(changed);
  expect(live.slice.rows.value.filter((row) => row.iid !== 638)).toEqual(
    ROWS.filter((row) => row.iid !== 638),
  );

  loadAt(live, 1).end(LOADED);
  await reloading;
  expect(rowOf(live.slice.rows.value, 638)).toEqual(changed);
  expect(live.slice.peopleAsks.value.size).toBe(0);
});

test("the_filters_count_a_person_added_by_a_change", async () => {
  const live = rig();
  await loaded(live);
  function erikCount(): number | undefined {
    return live.slice.choices.value.reviewer.find(
      (choice) => choice.value.kind === "person" && choice.value.username === "erik",
    )?.count;
  }
  expect(erikCount()).toBeUndefined();
  await erikAdded(live, 640, 0);
  expect(erikCount()).toBe(1);
  await erikAdded(live, 637, 1);
  expect(erikCount()).toBe(2);
});

test("a_row_whose_people_box_is_open_stays_shown_after_a_change_drops_it_from_the_filters", async () => {
  const live = rig();
  await loaded(live);
  const unreviewed = ROWS.filter((row) => row.reviewers.length === 0).length;
  await live.slice.findProject();
  live.slice.click("reviewer", { kind: "none" }, false);
  expect(iids(live.slice.shownRows.value)).toContain(640);

  live.slice.peopleBoxOpened(iid(640));
  await erikAdded(live, 640, 0);
  expect(iids(live.slice.shownRows.value)).toContain(640);
  expect(live.slice.summary.value).toBe(`${unreviewed} of 40 merge requests`);

  await erikAdded(live, 637, 1);
  expect(iids(live.slice.shownRows.value)).not.toContain(637);

  live.slice.peopleBoxClosed(iid(640));
  expect(iids(live.slice.shownRows.value)).not.toContain(640);
  expect(live.slice.summary.value).toBe(`${unreviewed - 2} of 40 merge requests`);
});

test("a_row_whose_people_box_is_open_stays_shown_when_the_search_no_longer_matches", async () => {
  const live = rig();
  await loaded(live);
  live.slice.setSearch("!640");
  live.slice.peopleBoxOpened(iid(640));
  live.slice.setSearch("!630");
  expect(iids(live.slice.shownRows.value)).toEqual([640, 630]);
  live.slice.peopleBoxClosed(iid(640));
  expect(iids(live.slice.shownRows.value)).toEqual([630]);
});

test("an_open_box_does_not_bring_back_a_row_a_refresh_dropped", async () => {
  const live = rig();
  await loaded(live);
  live.slice.peopleBoxOpened(iid(640));
  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS.filter((row) => row.iid !== 640) });
  loadAt(live, 1).end(LOADED);
  await reloading;
  expect(iids(live.slice.shownRows.value)).toEqual(iids(ROWS).filter((value) => value !== 640));
  expect(live.slice.openPeopleBoxes.value).toEqual(new Set([640]));
});

test("the_people_box_and_mention_searches_never_touch_each_other", async () => {
  const searches: { text: string; answer: (result: SourceResult<PeopleSearchReply>) => void }[] =
    [];
  const live = rig({
    searchPeople: (text) =>
      new Promise((answer) => {
        searches.push({ text, answer });
      }),
  });
  vi.useFakeTimers();
  const { peopleSearch, mentionSearch } = live.slice;
  function answered(index: number, people: readonly Person[]): void {
    const call = searches[index];
    if (call === undefined) {
      throw new Error(`no search ${index}; ${searches.length} made`);
    }
    call.answer({ ok: true, value: { kind: "found", people } });
  }
  const anna: Person = { username: "anna", name: "Anna Berg", picture: null };

  peopleSearch.search("er");
  mentionSearch.search("an");
  await vi.advanceTimersByTimeAsync(SEARCH_PAUSE_MS);
  expect(searches.map((call) => call.text)).toEqual(["er", "an"]);
  answered(0, [ERIK]);
  answered(1, [anna]);
  await settled();
  expect(peopleSearch.state.value).toEqual({ kind: "found", text: "er", people: [ERIK] });
  expect(mentionSearch.state.value).toEqual({ kind: "found", text: "an", people: [anna] });

  peopleSearch.end();
  expect(peopleSearch.state.value).toEqual({ kind: "empty" });
  expect(mentionSearch.state.value).toEqual({ kind: "found", text: "an", people: [anna] });

  mentionSearch.search("ann");
  await vi.advanceTimersByTimeAsync(SEARCH_PAUSE_MS);
  peopleSearch.search("b");
  answered(2, [anna]);
  await settled();
  expect(mentionSearch.state.value).toEqual({ kind: "found", text: "ann", people: [anna] });
  expect(peopleSearch.state.value).toEqual({ kind: "searching", text: "b", people: [] });
});

test("a later refresh's rows replace a re-requested row's reviewers", async () => {
  const live = rig();
  await loaded(live);
  const asking = live.slice.rerequestReview(iid(630), "anna");
  askedAt(live.rerequests, 0).answer({
    ok: true,
    value: { kind: "requested", reviewers: RE_REQUESTED },
  });
  await asking;
  expect(reviewersOf(live.slice.rows.value, 630)).toEqual(RE_REQUESTED);

  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS });
  loadAt(live, 1).end(LOADED);
  await reloading;
  expect(reviewersOf(live.slice.rows.value, 630)).toEqual(reviewersOf(ROWS, 630));
});

test("a refused re-request leaves the rows as they were", async () => {
  const live = rig();
  await loaded(live);
  const asking = live.slice.rerequestReview(iid(638), "dmitri");
  askedAt(live.rerequests, 0).answer({ ok: true, value: { kind: "notOpen" } });
  await asking;
  expect(live.slice.rows.value).toEqual(ROWS);
  expect(live.slice.rerequests.value.get(iid(638))).toEqual(
    new Map([["dmitri", { kind: "refused", reply: { kind: "notOpen" } }]]),
  );
});

function titled(part: string): number[] {
  return iids(ROWS.filter((row) => row.title.toLowerCase().includes(part)));
}

test("the search narrows the shown rows and the summary, never the checklist counts (catches the search ignored or counted in the choices)", async () => {
  const live = rig();
  await loaded(live);
  const choices = live.slice.choices.value;

  live.slice.setSearch("!630");
  expect(live.slice.search.value).toBe("!630");
  expect(iids(live.slice.shownRows.value)).toEqual([630]);
  expect(live.slice.summary.value).toBe("1 of 40 merge requests");
  expect(live.slice.choices.value).toEqual(choices);

  live.slice.setSearch("SNOOZE");
  expect(iids(live.slice.shownRows.value)).toEqual(titled("snooze"));
  expect(live.slice.summary.value).toBe(`${titled("snooze").length} of 40 merge requests`);

  live.slice.setSearch(" ");
  expect(live.slice.shownRows.value).toHaveLength(40);
});

test("a row is shown only when it passes the filters and matches the search; Clear filters empties both (catches search OR filters, a kept search)", async () => {
  const live = rig();
  await live.slice.findProject();
  await loaded(live);
  expect(live.slice.clearable.value).toBe(false);
  live.slice.click("label", { kind: "label", title: "frontend" }, false);
  expect(live.slice.clearable.value).toBe(true);
  const frontend = iids(live.slice.shownRows.value);
  const outside = ROWS.find((row) => !frontend.includes(row.iid));
  const inside = frontend[0];
  if (outside === undefined || inside === undefined) {
    throw new Error("the fixture has rows with and without frontend");
  }

  live.slice.setSearch(`!${inside} !${outside.iid}`);
  expect(iids(live.slice.shownRows.value)).toEqual([inside]);

  live.slice.clearAll();
  expect(live.slice.search.value).toBe("");
  expect(live.slice.filters.value.label).toEqual([]);
  expect(live.slice.shownRows.value).toHaveLength(ROWS.length);
  expect(live.slice.clearable.value).toBe(false);
});

test("a search text alone offers Clear filters, which empties it (catches the button reading the filters only)", async () => {
  const live = rig();
  await loaded(live);
  live.slice.setSearch("640");
  expect(live.slice.clearable.value).toBe(true);
  live.slice.clearAll();
  expect([live.slice.search.value, live.slice.clearable.value]).toEqual(["", false]);
  expect(live.slice.shownRows.value).toHaveLength(ROWS.length);
});

test("searched rows keep dated rows first (catches the search dropping the due-date order)", async () => {
  const live = await dated();
  live.slice.setSearch("620 630 638 640");
  expect(iids(live.slice.shownRows.value)).toEqual([640, 630, 638, 620]);
});

test("Refresh keeps the search; show empties it (catches the text surviving a page visit or lost on reload)", async () => {
  const live = rig();
  await loaded(live);
  live.slice.setSearch("!630");

  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS });
  loadAt(live, 1).end(LOADED);
  await reloading;
  expect(live.slice.search.value).toBe("!630");
  expect(iids(live.slice.shownRows.value)).toEqual([630]);

  live.slice.close();
  live.slice.show();
  expect(live.slice.search.value).toBe("");
  expect(live.slice.shownRows.value).toHaveLength(40);
});

test("the slice shows a job's log through its source and remembers job searches in its storage (catches the job-log calls left out of the slice)", async () => {
  const pages: WebPage[] = [];
  const live = rig({
    readJobLog: async (page) => {
      pages.push(page);
      return {
        ok: true,
        value: { kind: "log", log: { text: "\u001b[31mError\u001b[0m", cut: false } },
      };
    },
  });
  const job = { name: "test:unit", page: webPage(JOB) };

  await live.slice.showJobLog(job);
  expect(pages).toEqual([JOB]);
  expect(live.slice.jobLog.value?.job).toEqual(job);
  expect(live.slice.jobLog.value?.load.kind).toBe("shown");
  live.slice.closeJobLog();
  expect(live.slice.jobLog.value).toBeNull();

  live.slice.setJobSearch("test:unit", "fail");
  expect(live.slice.jobSearch("test:unit")).toBe("fail");
  expect(live.storage.items.get("yamt.mergeRequests.jobSearches")).toBe('{"test:unit":"fail"}');
});

test("a_refresh_keeps_the_open_description", async () => {
  const answers: ((result: SourceResult<DescriptionReply>) => void)[] = [];
  const live = rig({
    readDescription: () =>
      new Promise((resolve) => {
        answers.push(resolve);
      }),
  });
  await loaded(live);
  const [first, second] = ROWS;
  if (first === undefined || second === undefined) {
    throw new Error("the fixture lists fewer than two rows");
  }
  const opening = live.slice.toggleDescription(first);
  const refreshing = live.slice.refresh();
  await settled();
  loadAt(live, live.loads.length - 1).send({ me: "sam", rows: [first, second] });
  loadAt(live, live.loads.length - 1).end(LOADED);
  await refreshing;
  expect(live.slice.description.value).toEqual({ row: first, load: { kind: "loading" } });
  answers[0]?.({ ok: true, value: { kind: "read", description: { blocks: [{ kind: "rule" }] } } });
  await opening;
  const shown = live.slice.description.value;
  expect(shown).toEqual({
    row: first,
    load: { kind: "shown", description: { blocks: [{ kind: "rule" }] } },
  });

  const again = live.slice.refresh();
  await settled();
  loadAt(live, live.loads.length - 1).send({ me: "sam", rows: [second] });
  loadAt(live, live.loads.length - 1).end(LOADED);
  await again;
  expect(iids(live.slice.rows.value)).toEqual([second.iid]);
  expect(live.slice.description.value).toBe(shown);
});

const FILTERS_KEY = "yamt.mergeRequests.filters";
const ANNA = { kind: "person", username: "anna" } as const;

function personOf(username: string): Person {
  const found = ROWS.flatMap((row) => row.reviewers).find(
    (reviewer) => reviewer.person.username === username,
  );
  if (found === undefined) {
    throw new Error(`the fixture has no reviewer ${username}`);
  }
  return found.person;
}

function reviewedBy(username: string): readonly MergeRequestRow[] {
  return ROWS.filter(
    (row) => !row.draft && row.reviewers.some((reviewer) => reviewer.person.username === username),
  );
}

function lastBy(author: Person): OpenDiscussion {
  const id = "0000000000000000000000000000000000000001";
  if (!isDiscussionId(id)) {
    throw new Error(`${id} is not a discussion id`);
  }
  return {
    id,
    place: { kind: "overview" },
    first: { createdAt: T0, body: { blocks: [] } },
    earlier: [],
    last: { author, createdAt: T0, text: "a comment", page: null, mentions: [] },
  };
}

function answerFirstCall(live: Rig, answerOf: (asked: MergeRequestIid) => DiscussionsAnswer): void {
  const [call] = live.discussionCalls;
  if (call === undefined) {
    throw new Error("no discussions call was sent");
  }
  call.answer({
    ok: true,
    value: call.iids.map((each) => ({ iid: each, answer: answerOf(each) })),
  });
}

async function reviewing(storage = memoryStorage()): Promise<Rig> {
  const live = rig({}, storage);
  await live.slice.findProject();
  await loaded(live);
  return live;
}

function reviewerReady(live: Rig, who: ReviewFor): void {
  live.slice.click("reviewer", who, false);
  live.slice.setDraft("ready");
}

test("review_mode_orders_the_shown_rows_and_a_late_answer_moves_them", async () => {
  const live = await reviewing();
  reviewerReady(live, { kind: "me" });
  live.slice.review({ kind: "me" });
  const mine = reviewedBy("sam");
  const discussed = mine.filter((row) => row.openDiscussions > 0);
  const quiet = mine.filter((row) => row.openDiscussions === 0);
  const [soonest, later, ...others] = discussed;
  if (soonest === undefined || later === undefined || quiet.length === 0) {
    throw new Error("the fixture lists too few of sam's reviews");
  }
  live.slice.setDueDate(soonest.iid, NOV_5);
  live.slice.setDueDate(later.iid, DEC_24);
  const normal = [soonest, later, ...mine.filter((row) => row !== soonest && row !== later)];
  expect(iids(live.slice.shownRows.value)).toEqual(iids(normal));
  expect(live.slice.reviewSort.value).toEqual({ kind: "sorted", loading: discussed.length });

  const other = personOf("anna");
  const answered: OpenDiscussion = {
    ...lastBy(other),
    earlier: [{ author: personOf("sam"), mentions: [] }],
  };
  answerFirstCall(live, (asked) => ({
    kind: "open",
    discussions: [asked === later.iid ? answered : lastBy(personOf("sam"))],
  }));
  await settled();

  expect(iids(live.slice.shownRows.value)).toEqual(iids([soonest, later, ...quiet, ...others]));
  expect(live.slice.reviewSort.value).toEqual({ kind: "sorted", loading: 0 });
});

test("clear_filters_returns_the_normal_order_and_the_viewer_me", async () => {
  const live = await reviewing();
  reviewerReady(live, ANNA);
  live.slice.review(ANNA);
  expect(iids(live.slice.shownRows.value)).toEqual(iids(reviewedBy("anna")));
  expect(live.slice.viewer.value).toEqual({ kind: "person", username: "anna", name: "Anna Berg" });

  live.slice.clearAll();

  expect(live.slice.filters.value.review).toBeNull();
  expect(live.slice.reviewSort.value).toBeNull();
  expect(live.slice.viewer.value).toEqual({ kind: "me", username: "sam" });
  expect(live.slice.shownRows.value).toEqual(ROWS);
  expect(live.storage.items.get(FILTERS_KEY)).toBe("{}");
});

test("the_viewer_follows_review_mode", async () => {
  const live = await reviewing();
  expect(live.slice.viewer.value).toEqual({ kind: "me", username: "sam" });
  expect(live.slice.reviewSort.value).toBeNull();

  reviewerReady(live, ANNA);
  live.slice.review(ANNA);
  expect(live.slice.viewer.value).toEqual({ kind: "person", username: "anna", name: "Anna Berg" });
  expect(
    live.slice.choices.value.review.find((choice) => choice.state === "included")?.value,
  ).toEqual(ANNA);
  live.slice.review({ kind: "person", username: "sam" });
  expect(live.slice.viewer.value).toEqual({ kind: "me", username: "sam" });

  live.slice.review(ANNA);
  live.mode.value = "lazy";
  await nextTick();
  expect(live.slice.viewer.value).toEqual({ kind: "me", username: "sam" });
  expect(live.slice.reviewSort.value).toBeNull();
  expect(iids(live.slice.shownRows.value)).toEqual(iids(reviewedBy("anna")));
});

test("a_failed_row_leaves_the_normal_order_with_reviewSort_failed", async () => {
  const live = await reviewing();
  reviewerReady(live, { kind: "me" });
  live.slice.review({ kind: "me" });
  const discussed = reviewedBy("sam").filter((row) => row.openDiscussions > 0);
  const [newer, , older] = discussed;
  if (newer === undefined || older === undefined) {
    throw new Error("the fixture lists too few of sam's discussed reviews");
  }
  live.slice.setDueDate(older.iid, NOV_5);
  const normal = [older, ...reviewedBy("sam").filter((row) => row !== older)];

  answerFirstCall(live, (asked) =>
    asked === newer.iid || asked === older.iid
      ? { kind: "glabMissing" }
      : { kind: "open", discussions: [lastBy(personOf("anna"))] },
  );
  await settled();

  expect(iids(live.slice.shownRows.value)).toEqual(iids(normal));
  const unsorted: ReviewSort = {
    kind: "failed",
    iid: older.iid,
    failure: { kind: "refused", answer: { kind: "glabMissing" } },
  };
  expect(live.slice.reviewSort.value).toEqual(unsorted);
});

test("an_ipc_failure_names_the_first_row_with_its_cause", async () => {
  const live = await reviewing();
  reviewerReady(live, { kind: "me" });
  live.slice.review({ kind: "me" });
  const [first] = reviewedBy("sam").filter((row) => row.openDiscussions > 0);
  live.discussionCalls[0]?.answer({ ok: false, failure: STOPPED });
  await settled();

  expect(live.slice.reviewSort.value).toEqual({
    kind: "failed",
    iid: first?.iid,
    failure: { kind: "failed", cause: STOPPED },
  });
  expect(iids(live.slice.shownRows.value)).toEqual(iids(reviewedBy("sam")));
});

test("review_mode_comes_back_on_a_new_slice_over_the_same_storage", async () => {
  const storage = memoryStorage();
  const live = await reviewing(storage);
  live.slice.review(ANNA);
  expect(JSON.parse(storage.items.get(FILTERS_KEY) ?? "null")).toEqual({
    [REPOSITORY]: {
      assignee: [],
      reviewer: [],
      label: [],
      draft: "all",
      review: "user:anna",
    },
  });

  const reopened = await reviewing(storage);

  expect(reopened.slice.filters.value.review).toEqual(ANNA);
  expect(reopened.slice.viewer.value).toEqual({
    kind: "person",
    username: "anna",
    name: "Anna Berg",
  });
  expect(reopened.slice.reviewSort.value?.kind).toBe("sorted");
});

test("a_review_pick_keeps_every_filter_and_the_search_and_sets_only_the_order", async () => {
  const live = await reviewing();
  live.slice.click("assignee", { kind: "me" }, false);
  live.slice.click("reviewer", { kind: "person", username: "bob" }, true);
  live.slice.setDraft("ready");
  live.slice.setSearch("e");
  const before = live.slice.filters.value;
  const shown = iids(live.slice.shownRows.value);
  expect(shown.length).toBeGreaterThan(1);

  live.slice.review(ANNA);

  expect(live.slice.filters.value).toEqual({ ...before, review: ANNA });
  expect(live.slice.search.value).toBe("e");
  expect(new Set(iids(live.slice.shownRows.value))).toEqual(new Set(shown));
  expect(live.slice.reviewSort.value?.kind).toBe("sorted");

  live.slice.review({ kind: "me" });
  expect(live.slice.filters.value).toEqual({ ...before, review: { kind: "me" } });

  live.slice.clearAll();
  expect(live.slice.filters.value).toEqual(NO_FILTERS);
  expect(live.slice.reviewSort.value).toBeNull();
});

async function viewRead(live: Rig): Promise<readonly MergeRequestIid[]> {
  live.mode.value = "lazy";
  await loaded(live);
  live.slice.openPersonView();
  await nextTick();
  const asked = ROWS.filter((row) => row.openDiscussions > 0).map((row) => row.iid);
  expect(live.discussionCalls.map((call) => call.iids)).toEqual([asked]);
  answerFirstCall(live, () => ({ kind: "open", discussions: [lastBy(ANNA_PERSON)] }));
  await settled();
  expect(live.slice.personView.value?.loading).toBeNull();
  return asked;
}

const ANNA_PERSON: Person = { username: "anna", name: "Anna Berg", picture: null };

test("closing_the_page_leaves_the_view", async () => {
  const live = rig();
  const [first] = await viewRead(live);
  const { id } = lastBy(ANNA_PERSON);
  live.slice.expandEntry(first ?? iid(0), id);
  expect(live.slice.expanded.value.size).toBe(1);

  live.slice.close();
  expect(live.screen.value).toEqual({ kind: "files" });
  expect(live.slice.personView.value).toBeNull();
  expect(live.slice.expanded.value.size).toBe(0);
  live.slice.show();
  expect(live.slice.personView.value).toBeNull();
});

test("a_list_refresh_keeps_the_view_open_and_loads_again", async () => {
  const live = rig();
  const asked = await viewRead(live);

  const reloading = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS });
  loadAt(live, 1).end(LOADED);
  await reloading;
  await nextTick();
  expect(live.slice.personView.value?.loading).toEqual({ answered: 0, asked: asked.length });
  expect(live.discussionCalls.map((call) => call.iids)).toEqual([asked, asked]);
});

test("leaving_the_view_under_lazy_sends_no_ask_it_queued_and_closing_without_it_keeps_the_lists", async () => {
  const live = rig();
  live.mode.value = "lazy";
  await loaded(live);
  live.slice.askDiscussions(iid(639));
  live.slice.askDiscussions(iid(638));
  live.slice.close();
  expect(live.slice.discussions.value.get(iid(638))).toEqual({ kind: "loading" });

  live.slice.show();
  live.slice.openPersonView();
  await nextTick();
  live.slice.expandEntry(iid(640), lastBy(ANNA_PERSON).id);
  live.slice.leavePersonView();
  expect(live.slice.expanded.value.size).toBe(0);
  live.slice.expandEntry(iid(640), lastBy(ANNA_PERSON).id);
  expect(live.slice.expanded.value.size).toBe(0);
  expect(live.slice.discussions.value.get(iid(638))).toBeUndefined();
  expect([...live.slice.discussions.value.keys()]).toEqual([639]);
  answerFirstCall(live, () => ({ kind: "open", discussions: [] }));
  await settled();
  expect(live.discussionCalls).toHaveLength(1);
});

test("a_row_without_an_author_counts_in_the_view", async () => {
  const live = rig();
  live.mode.value = "lazy";
  await loaded(
    live,
    ROWS.map((row) => ({ ...row, author: null })),
  );
  live.slice.openPersonView();
  await nextTick();
  answerFirstCall(live, () => ({ kind: "open", discussions: [lastBy(ANNA_PERSON)] }));
  await settled();
  const asked = ROWS.filter((row) => row.openDiscussions > 0).length;
  expect(live.slice.personView.value?.counts).toEqual({
    viewersTurn: 0,
    viewerWrote: 0,
    total: asked,
  });
});

function activityRead(call: ActivityCall | undefined): void {
  if (call === undefined) {
    throw new Error("no activity call");
  }
  call.answer({
    ok: true,
    value: call.iids.map((asked) => ({ iid: asked, answer: { kind: "read", entries: [] } })),
  });
}

test("clear_filters_keeps_the_activity", async () => {
  const storage = memoryStorage();
  const live = rig({}, storage);
  await live.slice.findProject();
  await loaded(live);
  live.slice.click("label", { kind: "label", title: "frontend" }, false);
  const filtered = iids(live.slice.shownRows.value);
  live.slice.pickActivityPerson({ kind: "person", username: "anna", name: "Anna Berg" });
  await settled();
  activityRead(live.activityCalls[0]);
  await settled();
  const stored = storage.items.get("yamt.mergeRequests.activity");

  live.slice.clearAll();
  await settled();

  expect(live.slice.activity.value?.person).toEqual({
    kind: "person",
    username: "anna",
    name: "Anna Berg",
  });
  expect(storage.items.get("yamt.mergeRequests.activity")).toBe(stored);
  expect(live.activityCalls[0]?.iids).toEqual(filtered);
  const unread = iids(live.slice.shownRows.value).filter((each) => !filtered.includes(each));
  expect(live.activityCalls[1]?.iids).toEqual(unread.slice(0, 10));
});

test("a_list_refresh_reads_the_activity_of_the_shown_rows_again", async () => {
  const live = rig();
  await live.slice.findProject();
  await loaded(live, ROWS.slice(0, 3));
  live.slice.pickActivityPerson({ kind: "me", username: "sam" });
  await settled();
  activityRead(live.activityCalls[0]);
  await settled();
  expect(live.slice.activityEntries.value.size).toBe(3);

  const refreshing = live.slice.refresh();
  await settled();
  loadAt(live, 1).send({ me: "sam", rows: ROWS.slice(0, 3) });
  loadAt(live, 1).end(LOADED);
  await refreshing;
  await settled();

  expect(live.slice.activityEntries.value.size).toBe(0);
  expect(live.activityCalls.map((call) => [call.username, call.iids])).toEqual([
    ["sam", iids(ROWS.slice(0, 3))],
    ["sam", iids(ROWS.slice(0, 3))],
  ]);
});
