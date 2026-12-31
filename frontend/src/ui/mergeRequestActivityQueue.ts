import { shallowRef, watch, type Ref, type ShallowRef } from "vue";

import {
  log,
  type ActivityAnswer,
  type ActivityEntry,
  type MergeRequestIid,
  type MergeRequestRow,
  type MergeRequestSource,
  type RowActivity,
} from "../ipc";
import { attempt, type Outcome, type ProblemCause } from "./problem";

export type ActivityFailure =
  | {
      readonly kind: "refused";
      readonly answer: Exclude<ActivityAnswer, { readonly kind: "read" }>;
    }
  | { readonly kind: "failed"; readonly cause: ProblemCause };
/** An answered row; a row asked but not answered yet has none. */
export type ActivityLoad =
  | { readonly kind: "read"; readonly entries: readonly ActivityEntry[] }
  | ActivityFailure;
export type ActivityQueue = {
  readonly source: Pick<MergeRequestSource, "readActivity">;
  readonly shownRows: Readonly<Ref<readonly MergeRequestRow[]>>;
  /** The chosen person's username; null while Off or while Me is not known. */
  readonly username: Readonly<Ref<string | null>>;
  readonly cache: ShallowRef<Cache>;
  running: boolean;
};

/** Replaced whole; `generation` grows on every emptying, so an answer from before it is dropped. A person change
 *  empties it at the next ask, Off and a list refresh at once. */
type Cache = {
  readonly generation: number;
  /** The person the loads are for. */
  readonly username: string | null;
  readonly loads: ReadonlyMap<MergeRequestIid, ActivityLoad>;
};

const ASKED_PER_CALL = 10;
const NO_LOADS: ReadonlyMap<MergeRequestIid, ActivityLoad> = new Map();

export function emptied(queue: ActivityQueue, username: string | null): void {
  queue.cache.value = { generation: queue.cache.value.generation + 1, username, loads: NO_LOADS };
}

/** A list refresh: the cache's person's loads are asked again. */
export function refreshed(queue: ActivityQueue): void {
  emptied(queue, queue.cache.value.username);
}

/** The loads for the chosen person; none while the cache holds another's. */
export function loadsOf(queue: ActivityQueue): ReadonlyMap<MergeRequestIid, ActivityLoad> {
  const cache = queue.cache.value;
  return cache.username === queue.username.value ? cache.loads : NO_LOADS;
}

function settled(
  loads: ReadonlyMap<MergeRequestIid, ActivityLoad>,
  sent: readonly MergeRequestIid[],
  outcome: Outcome<readonly RowActivity[]>,
): ReadonlyMap<MergeRequestIid, ActivityLoad> {
  const next = new Map(loads);
  if (!outcome.ok) {
    for (const iid of sent) {
      next.set(iid, { kind: "failed", cause: outcome.cause });
    }
    return next;
  }
  const answers = new Map(outcome.value.map((row) => [row.iid, row.answer]));
  for (const iid of sent) {
    const answer = answers.get(iid);
    if (answer !== undefined) {
      next.set(iid, answer.kind === "read" ? answer : { kind: "refused", answer });
    }
  }
  return next;
}

function loggedFields(
  sent: readonly MergeRequestIid[],
  outcome: Outcome<readonly RowActivity[]>,
  ms: number,
): Record<string, number> {
  if (!outcome.ok) {
    return { asked: sent.length, answered: 0, failed: sent.length, ms };
  }
  const rows = outcome.value.filter((row) => sent.includes(row.iid));
  const failed = rows.filter((row) => row.answer.kind !== "read").length;
  return { asked: sent.length, answered: rows.length, failed, ms };
}

/** One call at a time: up to ASKED_PER_CALL shown rows without a load, in shown order, until none is left. */
async function send(queue: ActivityQueue): Promise<void> {
  const username = queue.username.value;
  if (queue.running || username === null) {
    return;
  }
  if (queue.cache.value.username !== username) {
    emptied(queue, username);
  }
  const cache = queue.cache.value;
  const sent = queue.shownRows.value
    .filter((row) => !cache.loads.has(row.iid))
    .slice(0, ASKED_PER_CALL)
    .map((row) => row.iid);
  if (sent.length === 0) {
    return;
  }
  queue.running = true;
  const started = performance.now();
  const outcome = await attempt(() => queue.source.readActivity(username, sent));
  queue.running = false;
  const ms = Math.round(performance.now() - started);
  log.info("mergeRequests.activity_read", loggedFields(sent, outcome, ms));
  const current = queue.cache.value;
  if (current.generation === cache.generation) {
    queue.cache.value = { ...current, loads: settled(current.loads, sent, outcome) };
  }
  await send(queue);
}

export function createActivityQueue(
  deps: Pick<ActivityQueue, "source" | "shownRows" | "username">,
): ActivityQueue {
  const queue: ActivityQueue = {
    ...deps,
    cache: shallowRef<Cache>({ generation: 0, username: null, loads: NO_LOADS }),
    running: false,
  };
  watch(
    [queue.username, queue.shownRows, queue.cache],
    () => {
      void send(queue);
    },
    { immediate: true },
  );
  return queue;
}
