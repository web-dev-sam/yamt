import type { StorageLike } from "@vueuse/core";
import { computed, shallowRef, type ComputedRef, type ShallowRef } from "vue";

import type {
  DiscussionDetails,
  GitLabProject,
  MergeRequestIid,
  MergeRequestRow,
  MergeRequestSource,
} from "../ipc";
import type { CalendarDay } from "../mergeRequests";
import { RECHECK_PAUSE_MS } from "./glab";
import { createRowActions, type RowActions } from "./mergeRequestActions";
import { activityOf, type Activity } from "./mergeRequestActivity";
import { createDescriptions, type Descriptions } from "./mergeRequestDescriptions";
import {
  createDiscussions,
  discussionsOf,
  type DiscussionQueue,
  type Discussions,
} from "./mergeRequestDiscussions";
import { createDueDates, type DueDates } from "./mergeRequestDueDates";
import { createJobLogs, type JobLogs } from "./mergeRequestJobLogs";
import { createLinks, linksOf, type LinkQueue, type Links } from "./mergeRequestLinks";
import {
  createPeopleChanges,
  createPeopleSearch,
  type PeopleChanges,
  type PeopleSearcher,
} from "./mergeRequestPeople";
import { createPersonView, type PersonView } from "./mergeRequestPersonView";
import { createRerequests, type Rerequests } from "./mergeRequestRerequests";
import { rowReplyText } from "./mergeRequestRowReplyText";
import { loadList, type ListLoad, type ListState } from "./mergeRequestsList";
import { pagesOf, type Opening, type Pages } from "./mergeRequestsPages";
import { createRefreshes, type Refreshes } from "./mergeRequestsRefresh";
import { searchOf, type ListSearch } from "./mergeRequestsSearch";
import { shownOf, type Shown } from "./mergeRequestsShown";
import { listFailureText } from "./mergeRequestsText";
import { createThreads, type Threads } from "./mergeRequestThread";
import { createToasts, type Toast, type Toasts } from "./mergeRequestToasts";
import { attempt, type Problem } from "./problem";
import type { Screen } from "./screen";

export type {
  NotDone,
  PeopleChangeFailure,
  PeopleSearch,
  RowPeopleAsks,
} from "./mergeRequestPeople";
export { rowPeopleAsks } from "./mergeRequestPeople";
export type { RerequestAsk } from "./mergeRequestRerequests";
export type { ListLoad } from "./mergeRequestsList";
export type { Opening } from "./mergeRequestsPages";

export type ProjectState = { readonly kind: "looking" } | GitLabProject;

export type MergeRequests = RowActions &
  Rerequests &
  JobLogs &
  Descriptions &
  Discussions &
  Threads &
  Links &
  Omit<Shown, "clearAll"> &
  ListSearch &
  Refreshes &
  PersonView &
  Activity &
  Pages &
  PeopleChanges & {
    /** The mention list's own search (request rule 6): a second instance, never the people box's. */
    readonly mentionSearch: PeopleSearcher;
    readonly project: Readonly<ShallowRef<ProjectState>>;
    readonly me: Readonly<ShallowRef<string | null>>;
    readonly rows: Readonly<ShallowRef<readonly MergeRequestRow[]>>;
    readonly listing: Readonly<ShallowRef<ListLoad>>;
    readonly listedAt: Readonly<ShallowRef<number | null>>;
    readonly failure: ComputedRef<string | null>;
    readonly toasts: Readonly<ShallowRef<readonly Toast[]>>;
    readonly dueDates: ComputedRef<ReadonlyMap<MergeRequestIid, CalendarDay>>;
    readonly openings: Readonly<ShallowRef<ReadonlyMap<MergeRequestIid, Opening>>>;
    findProject(): Promise<void>;
    show(): void;
    close(): void;
    dismissToast(id: number): void;
    setDueDate(iid: MergeRequestIid, day: CalendarDay | null): void;
  };

type Deps = {
  readonly source: MergeRequestSource;
  readonly screen: ShallowRef<Screen>;
  readonly report: (problem: Problem) => void;
  readonly storage?: StorageLike;
  readonly discussionDetails: () => DiscussionDetails;
};

type State = Deps &
  ListState & {
    readonly project: ShallowRef<ProjectState>;
    readonly repository: ComputedRef<string | null>;
    readonly openings: ShallowRef<ReadonlyMap<MergeRequestIid, Opening>>;
    readonly search: ShallowRef<string>;
    readonly pageProblem: ShallowRef<string | null>;
    readonly toasts: Toasts;
    readonly dueDates: DueDates;
    readonly rowActions: RowActions;
    readonly discussionQueue: DiscussionQueue;
    readonly linkQueue: LinkQueue;
    readonly threads: Threads;
    readonly threadsRefreshed: (iid: MergeRequestIid | null, asked?: Promise<void>) => void;
    /** The person view's and the activity's `rowsReplaced`, set once by `createMergeRequests` as it builds them. */
    viewReplaced: (() => void) | null;
  };

type RowPatch = Partial<Pick<MergeRequestRow, "assignees" | "reviewers" | "openDiscussions">>;
type Views = PersonView & Activity & { readonly rowsReplaced: () => void };

function withRow(state: State, iid: MergeRequestIid, partial: RowPatch): void {
  function changed(rows: readonly MergeRequestRow[]): readonly MergeRequestRow[] {
    return rows.map((row) => (row.iid === iid ? { ...row, ...partial } : row));
  }
  state.rows.value = changed(state.rows.value);
  if (state.running?.buffered === true) {
    state.running.buffer = changed(state.running.buffer);
  }
}

function peopleOf(state: State): Rerequests & PeopleChanges {
  return {
    ...createRerequests({
      ...state,
      replaced: (iid, reviewers) => {
        withRow(state, iid, { reviewers });
      },
    }),
    ...createPeopleChanges({
      ...state,
      replaced: (iid, people) => {
        withRow(state, iid, people);
      },
    }),
  };
}

function show(state: State): void {
  state.screen.value = { kind: "mergeRequests" };
  state.search.value = "";
  void state.rowActions.checkLocalMerge();
  const listing = state.listing.value;
  const stale = listing.kind === "done" && Date.now() - listing.at >= RECHECK_PAUSE_MS;
  if (listing.kind === "notLoaded" || stale) {
    void loadList(state);
  }
}

async function findProject(state: State): Promise<void> {
  const outcome = await attempt(() => state.source.findGitLabProject());
  if (outcome.ok) {
    state.project.value = outcome.value;
  } else {
    state.report({ action: "mergeRequests", step: "find", cause: outcome.cause });
  }
}

function discussingOf(
  deps: Deps,
  rows: () => readonly MergeRequestRow[],
  counted: (iid: MergeRequestIid, count: number) => void,
): Pick<State, "discussionQueue" | "threads" | "threadsRefreshed"> {
  const { source, discussionDetails: mode } = deps;
  const discussionQueue = createDiscussions({ source, mode, rows, counted });
  const { refreshed, ...threads } = createThreads({ source, discussions: discussionQueue });
  return { discussionQueue, threads, threadsRefreshed: refreshed };
}

function repliesOf(deps: Deps, rows: State["rows"]): Pick<State, "toasts" | "rowActions"> {
  const toasts = createToasts(() => rows.value);
  return {
    toasts,
    rowActions: createRowActions({
      ...deps,
      replied: (iid, reply) => {
        toasts.show({ iid, ...rowReplyText(reply, iid) });
      },
    }),
  };
}

function createState(deps: Deps): State {
  const project = shallowRef<ProjectState>({ kind: "looking" });
  const repository = computed(() =>
    project.value.kind === "found" ? project.value.repository : null,
  );
  const rows = shallowRef<readonly MergeRequestRow[]>([]);
  const state: State = {
    ...deps,
    project,
    repository,
    me: shallowRef<string | null>(null),
    rows,
    cut: shallowRef(false),
    search: shallowRef(""),
    listing: shallowRef<ListLoad>({ kind: "notLoaded" }),
    listedAt: shallowRef<number | null>(null),
    openings: shallowRef<ReadonlyMap<MergeRequestIid, Opening>>(new Map()),
    pageProblem: shallowRef<string | null>(null),
    ...repliesOf(deps, rows),
    dueDates: createDueDates(repository, deps.storage),
    ...discussingOf(
      deps,
      () => rows.value,
      (iid, openDiscussions) => {
        withRow(state, iid, { openDiscussions });
      },
    ),
    linkQueue: createLinks(deps),
    rowsReplaced: (replaced) => {
      state.discussionQueue.replaced(replaced);
      state.linkQueue.dropped();
      state.threadsRefreshed(null);
      state.viewReplaced?.();
    },
    viewReplaced: null,
    shown: null,
    running: null,
  };
  return state;
}

function dueDatesOf({ dueDates }: State): Pick<MergeRequests, "dueDates" | "setDueDate"> {
  return { dueDates: dueDates.dates, setDueDate: (iid, day) => dueDates.set(iid, day) };
}

function screensOf(state: State, view: PersonView): Pick<MergeRequests, "show" | "close"> {
  return {
    show: () => {
      show(state);
    },
    close: () => {
      view.leavePersonView();
      state.screen.value = { kind: "files" };
    },
  };
}

function viewsOf(state: State, shown: Omit<Shown, "clearAll">): Views {
  const person = createPersonView({ ...state, ...shown, queue: state.discussionQueue });
  const activity = activityOf(state, shown.shownRows);
  return {
    ...person,
    ...activity,
    rowsReplaced: () => {
      person.rowsReplaced();
      activity.rowsReplaced();
    },
  };
}

export function createMergeRequests(deps: Deps): MergeRequests {
  const state = createState(deps);
  const { me, rows } = state;
  const people = peopleOf(state);
  const { clearAll: clearFilters, ...shown } = shownOf(
    { ...state, openPeopleBoxes: people.openPeopleBoxes },
    state.storage,
  );
  const { rowsReplaced, ...view } = viewsOf(state, shown);
  state.viewReplaced = rowsReplaced;
  return {
    project: state.project,
    me,
    rows,
    listing: state.listing,
    listedAt: state.listedAt,
    failure: computed(() =>
      state.listing.value.kind === "done" ? listFailureText(state.listing.value.end) : null,
    ),
    ...shown,
    ...view,
    ...searchOf({ search: state.search, filters: shown.filters, clearFilters }),
    ...dueDatesOf(state),
    openings: state.openings,
    findProject: () => findProject(state),
    ...pagesOf(state),
    toasts: state.toasts.toasts,
    dismissToast: state.toasts.dismiss,
    ...screensOf(state, view),
    ...createRefreshes(state),
    ...state.rowActions,
    ...people,
    mentionSearch: createPeopleSearch(deps.source),
    ...createJobLogs(deps),
    ...createDescriptions(deps),
    ...discussionsOf(state.discussionQueue),
    ...state.threads,
    ...linksOf(state.linkQueue),
  };
}
