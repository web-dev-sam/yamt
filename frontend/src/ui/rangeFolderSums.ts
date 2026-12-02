import type { RangeEntry, RangeFileId, RangeLineCounts, ReviewMarks } from "../ipc";
import type { FileListMode } from "./fileListMode";
import { folderPaths, sidebarOrder } from "./fileTree";

type Counted = Extract<RangeLineCounts, { kind: "counted" }>;

function isLeftToReview(marks: ReviewMarks, id: RangeFileId): boolean {
  return marks.get(id) !== "reviewed";
}

/** Git's counts summed per folder over every counted file below it, at any depth, keyed by the folder's full path as
 *  `folderPaths` names it — the path a tree folder row carries, a joined chain's deepest folder included. A
 *  `notCounted` file adds nothing; a folder with no counted file below it has no entry. */
export function folderSums(
  files: readonly Pick<RangeEntry, "path" | "lines">[],
): ReadonlyMap<string, Counted> {
  const sums = new Map<string, Counted>();
  for (const { path, lines } of files) {
    if (lines.kind === "notCounted") {
      continue;
    }
    for (const folder of folderPaths(path)) {
      const sum = sums.get(folder);
      sums.set(folder, {
        kind: "counted",
        added: (sum?.added ?? 0) + lines.added,
        removed: (sum?.removed ?? 0) + lines.removed,
      });
    }
  }
  return sums;
}

/** The folders, keyed like `folderSums`, whose every file below them at any depth is marked "reviewed"; a
 *  "changedSinceReview" or unmarked file keeps each of its folders out. */
export function reviewedFolders(
  files: readonly Pick<RangeEntry, "id" | "path">[],
  marks: ReviewMarks,
): ReadonlySet<string> {
  const reviewed = new Set<string>();
  const open = new Set<string>();
  for (const { id, path } of files) {
    const done = !isLeftToReview(marks, id);
    for (const folder of folderPaths(path)) {
      if (!done) {
        open.add(folder);
        reviewed.delete(folder);
      } else if (!open.has(folder)) {
        reviewed.add(folder);
      }
    }
  }
  return reviewed;
}

export function leftToReview(
  files: readonly Pick<RangeEntry, "id" | "lines">[],
  marks: ReviewMarks,
): RangeLineCounts {
  const left = files.flatMap(({ id, lines }) =>
    lines.kind === "counted" && isLeftToReview(marks, id) ? [lines] : [],
  );
  if (left.length === 0) {
    return { kind: "notCounted" };
  }
  return {
    kind: "counted",
    added: left.reduce((sum, { added }) => sum + added, 0),
    removed: left.reduce((sum, { removed }) => sum + removed, 0),
  };
}

/** The path of every file not marked "reviewed", in the sidebar's order for `mode` (`sidebarOrder`). */
export function unreviewedPaths(
  files: readonly Pick<RangeEntry, "id" | "path">[],
  marks: ReviewMarks,
  mode: FileListMode,
): readonly string[] {
  return sidebarOrder(files, mode).flatMap(({ id, path }) =>
    isLeftToReview(marks, id) ? [path] : [],
  );
}
