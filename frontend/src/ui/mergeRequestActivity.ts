import type { StorageLike } from "@vueuse/core";
import { computed, type ComputedRef, type Ref } from "vue";

import type {
  ActivityEntry,
  MergeRequestIid,
  MergeRequestRow,
  MergeRequestSource,
  Person,
} from "../ipc";
import {
  activityFrom,
  FIRST_RANGE,
  personLines,
  storedActivity,
  type ActivityChoice,
  type ActivityRange,
  type PersonLine,
  type Viewer,
} from "../mergeRequests";
import {
  createActivityQueue,
  emptied,
  loadsOf,
  type ActivityFailure,
  type ActivityQueue,
} from "./mergeRequestActivityQueue";
import { discussionWriters, type Discussions } from "./mergeRequestDiscussionRows";
import { storedRecord, type StoredRecord } from "./windowStorage";

export type { ActivityFailure } from "./mergeRequestActivityQueue";
export type TimelineEntry =
  | ActivityEntry
  | { readonly at: number; readonly what: { readonly kind: "opened" } };
export type ActivityStatus =
  /** Over the shown rows. */
  | { readonly kind: "loading"; readonly answered: number; readonly asked: number }
  /** The first failed row in shown order. */
  | { readonly kind: "failed"; readonly row: MergeRequestRow; readonly failure: ActivityFailure }
  | { readonly kind: "done" };
export type ActivityShown = {
  /** "me" carries the list's `me`. */
  readonly person: Viewer;
  readonly range: ActivityRange;
  /** The chosen person's menu line (its picture); null when the person is not among them. */
  readonly line: PersonLine<Person> | null;
  readonly status: ActivityStatus;
};
export type Activity = {
  /** null while Off. */
  readonly activity: ComputedRef<ActivityShown | null>;
  /** personLines(shownRows, writers of the read discussions, me, chosen or Me): the Discussions view's people. */
  readonly activityPeople: ComputedRef<readonly PersonLine<Person>[]>;
  /** Each read shown row's entries for the person, "opened" included when the row's author is the person; rows not
   *  read (loading, failed, not asked) have no key. The window filters with `timeline(entries, now, range)`. */
  readonly activityEntries: ComputedRef<ReadonlyMap<MergeRequestIid, readonly TimelineEntry[]>>;
  /** Off → on with FIRST_RANGE; on → the person changes, the range stays. */
  pickActivityPerson(person: Viewer): void;
  /** Nothing while Off. */
  pickActivityRange(range: ActivityRange): void;
  turnActivityOff(): void;
};

type Deps = {
  readonly source: Pick<MergeRequestSource, "readActivity">;
  readonly repository: Readonly<Ref<string | null>>;
  readonly me: Readonly<Ref<string | null>>;
  readonly shownRows: Readonly<Ref<readonly MergeRequestRow[]>>;
  readonly writers: () => readonly (Person | null)[];
  readonly storage?: StorageLike;
};
type State = Deps & {
  readonly record: StoredRecord;
  readonly choice: ComputedRef<ActivityChoice | null>;
  readonly asks: ActivityQueue;
};

const STORAGE_KEY = "yamt.mergeRequests.activity";
const DONE: ActivityStatus = { kind: "done" };
const OPENED: { readonly kind: "opened" } = { kind: "opened" };

function chosenUsername(choice: ActivityChoice | null, me: string | null): string | null {
  if (choice === null) {
    return null;
  }
  return choice.person.kind === "me" ? me : choice.person.username;
}

/** Off reads as Me; a person whose username is `me` is Me. */
function viewerOfChoice(choice: ActivityChoice | null, me: string | null): Viewer {
  const person = choice?.person ?? { kind: "me" };
  if (person.kind === "me" || person.username === me) {
    return { kind: "me", username: me };
  }
  return { kind: "person", username: person.username, name: choice?.name ?? person.username };
}

function statusOf(state: State): ActivityStatus {
  const loads = loadsOf(state.asks);
  const rows = state.shownRows.value;
  for (const row of rows) {
    const load = loads.get(row.iid);
    if (load?.kind === "refused" || load?.kind === "failed") {
      return { kind: "failed", row, failure: load };
    }
  }
  const answered = rows.filter((row) => loads.has(row.iid)).length;
  return answered === rows.length ? DONE : { kind: "loading", answered, asked: rows.length };
}

function entriesOf(state: State): ReadonlyMap<MergeRequestIid, readonly TimelineEntry[]> {
  const loads = loadsOf(state.asks);
  const username = state.asks.username.value;
  const entries = new Map<MergeRequestIid, readonly TimelineEntry[]>();
  for (const row of state.shownRows.value) {
    const load = loads.get(row.iid);
    if (load?.kind !== "read") {
      continue;
    }
    const opened = row.author?.username === username;
    entries.set(
      row.iid,
      opened ? [{ at: row.createdAt, what: OPENED }, ...load.entries] : load.entries,
    );
  }
  return entries;
}

function shownOf(state: State): Pick<Activity, "activity" | "activityPeople" | "activityEntries"> {
  const activityPeople = computed(() =>
    personLines(
      state.shownRows.value,
      state.writers(),
      state.me.value,
      viewerOfChoice(state.choice.value, state.me.value),
    ),
  );
  return {
    activity: computed(() => {
      const choice = state.choice.value;
      return choice === null
        ? null
        : {
            person: viewerOfChoice(choice, state.me.value),
            range: choice.range,
            line: activityPeople.value.find((line) => line.chosen) ?? null,
            status: statusOf(state),
          };
    }),
    activityPeople,
    activityEntries: computed(() => entriesOf(state)),
  };
}

function chosen(state: State, next: ActivityChoice): void {
  const at = state.repository.value;
  if (at !== null) {
    state.record.set(at, storedActivity(next));
  }
}

function actionsOf(
  state: State,
): Pick<Activity, "pickActivityPerson" | "pickActivityRange" | "turnActivityOff"> {
  return {
    pickActivityPerson: (person) => {
      const before = state.choice.value;
      const next: ActivityChoice = {
        person:
          person.kind === "me" ? { kind: "me" } : { kind: "person", username: person.username },
        name: person.kind === "person" ? person.name : null,
        range: before?.range ?? FIRST_RANGE,
      };
      chosen(state, next);
    },
    pickActivityRange: (range) => {
      const before = state.choice.value;
      if (before !== null) {
        chosen(state, { ...before, range });
      }
    },
    turnActivityOff: () => {
      const at = state.repository.value;
      if (at !== null) {
        state.record.remove(at);
      }
      emptied(state.asks, null);
    },
  };
}

export function createActivity(deps: Deps): Activity & { readonly rowsReplaced: () => void } {
  const record = storedRecord(STORAGE_KEY, "mergeRequests.activity_storage_failed", deps.storage);
  const choice = computed(() => {
    const at = deps.repository.value;
    return at === null ? null : activityFrom(record.entryAt(at));
  });
  const asks = createActivityQueue({
    source: deps.source,
    shownRows: deps.shownRows,
    username: computed(() => chosenUsername(choice.value, deps.me.value)),
  });
  const state: State = { ...deps, record, choice, asks };
  return {
    ...shownOf(state),
    ...actionsOf(state),
    rowsReplaced: () => {
      emptied(asks, asks.cache.value.username);
    },
  };
}

/** The store's activity over its shown rows; a list refresh reaches it through `viewReplaced`, after the hook it
 *  held. */
export function activityOf(
  state: Omit<Deps, "shownRows" | "writers"> & {
    readonly discussionQueue: Pick<Discussions, "discussions">;
    viewReplaced: (() => void) | null;
  },
  shownRows: Deps["shownRows"],
): Activity {
  const { rowsReplaced, ...activity } = createActivity({
    ...state,
    shownRows,
    writers: () => discussionWriters(shownRows.value, state.discussionQueue.discussions.value),
  });
  const before = state.viewReplaced;
  state.viewReplaced = () => {
    before?.();
    rowsReplaced();
  };
  return activity;
}
