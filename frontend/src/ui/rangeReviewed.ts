import { computed, shallowRef, type ComputedRef, type ShallowRef } from "vue";

import type {
  RangeEntry,
  RangeFileId,
  RangeStart,
  ReviewedSource,
  ReviewMarks,
  SinceReview,
  SourceResult,
} from "../ipc";
import type { FileListView } from "./fileListMode";
import { sidebarOrder } from "./fileTree";
import { nextOpen } from "./nextFile";
import { attempt, type Problem, type ProblemCause, type ReviewedStep } from "./problem";

export type RangeReviewed = {
  readonly marks: Readonly<ShallowRef<ReviewMarks>>;
  /** Rule 3's "N of M reviewed": `reviewed` counts only "reviewed" marks; `of` is the list's length. */
  readonly counted: ComputedRef<{ readonly reviewed: number; readonly of: number }>;
  /** True until the first list answers ok, and while a mark/unmark runs (one write at a time). */
  readonly busy: Readonly<ShallowRef<boolean>>;
  load(): Promise<void>;
  /** Rule 2: "reviewed" → unmark, stay; otherwise → mark, then show the next file in the sidebar's order
   *  (`sidebarOrder` in the window's list mode) whose mark is not "reviewed" (wrapping, never itself; none → stay).
   *  Ignored while busy. */
  toggle(entry: RangeEntry): Promise<void>;
  /** Rule 6: forgets a mark; the file shows its whole change (the view derives it from `marks`). Ignored while busy. */
  reviewFromStart(entry: RangeEntry): Promise<void>;
  /** The since view's reply, loaded under the window's `loadView` rule (as `loadFile`); a failure answers null. */
  loadSince(entry: RangeEntry): Promise<SinceReview | null>;
};

type ReviewedWindow = {
  readonly start: Readonly<ShallowRef<RangeStart | null>>;
  readonly listMode: Pick<FileListView, "mode">;
  show(path: string): void;
  problems(problem: Problem): void;
  loadView<T>(
    entry: RangeEntry,
    call: () => Promise<SourceResult<T>>,
    problem: (cause: ProblemCause) => Problem,
  ): Promise<T | null>;
};

type State = {
  readonly source: ReviewedSource;
  readonly window: ReviewedWindow;
  readonly marks: ShallowRef<ReviewMarks>;
  readonly busy: ShallowRef<boolean>;
};

export function isReviewed(marks: ReviewMarks, file: RangeFileId): boolean {
  const mark = marks.get(file);
  switch (mark) {
    case "reviewed":
      return true;
    case "changedSinceReview":
    case undefined:
      return false;
    default: {
      const _exhaustive: never = mark;
      return _exhaustive;
    }
  }
}

async function load(state: State): Promise<void> {
  const outcome = await attempt(() => state.source.listReviewed());
  if (!outcome.ok) {
    state.window.problems({ action: "reviewed", step: "list", path: null, cause: outcome.cause });
    return;
  }
  state.marks.value = outcome.value;
  state.busy.value = false;
}

async function written(
  state: State,
  step: Extract<ReviewedStep, "mark" | "unmark">,
  entry: RangeEntry,
  call: () => Promise<SourceResult<null>>,
): Promise<boolean> {
  if (state.busy.value) {
    return false;
  }
  state.busy.value = true;
  const outcome = await attempt(call);
  state.busy.value = false;
  if (!outcome.ok) {
    state.window.problems({ action: "reviewed", step, path: entry.path, cause: outcome.cause });
  }
  return outcome.ok;
}

async function unmark(state: State, entry: RangeEntry): Promise<void> {
  if (await written(state, "unmark", entry, () => state.source.unmarkReviewed(entry.id))) {
    const marks = new Map(state.marks.value);
    marks.delete(entry.id);
    state.marks.value = marks;
  }
}

async function mark(state: State, entry: RangeEntry): Promise<void> {
  if (!(await written(state, "mark", entry, () => state.source.markReviewed(entry.id)))) {
    return;
  }
  state.marks.value = new Map(state.marks.value).set(entry.id, "reviewed");
  const files = sidebarOrder(
    state.window.start.value?.files ?? [],
    state.window.listMode.mode.value,
  );
  const next = nextOpen(files, entry.path, (file) => isReviewed(state.marks.value, file.id));
  if (next !== null) {
    state.window.show(next);
  }
}

function loadSince(state: State, entry: RangeEntry): Promise<SinceReview | null> {
  return state.window.loadView(
    entry,
    () => state.source.loadSinceReview(entry.id),
    (cause) => ({ action: "reviewed", step: "since", path: entry.path, cause }),
  );
}

export function createRangeReviewed(source: ReviewedSource, window: ReviewedWindow): RangeReviewed {
  const state: State = {
    source,
    window,
    marks: shallowRef<ReviewMarks>(new Map()),
    busy: shallowRef(true),
  };
  const counted = computed(() => {
    const files = window.start.value?.files ?? [];
    const reviewed = files.filter(({ id }) => isReviewed(state.marks.value, id)).length;
    return { reviewed, of: files.length };
  });
  return {
    marks: state.marks,
    counted,
    busy: state.busy,
    load: () => load(state),
    toggle: (entry) =>
      isReviewed(state.marks.value, entry.id) ? unmark(state, entry) : mark(state, entry),
    reviewFromStart: (entry) => unmark(state, entry),
    loadSince: (entry) => loadSince(state, entry),
  };
}
