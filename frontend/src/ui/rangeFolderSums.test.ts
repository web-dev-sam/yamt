import { expect, test } from "vitest";

import {
  createFixtureRangeSource,
  log,
  type RangeFileId,
  type RangeLineCounts,
  type ReviewMark,
} from "../ipc";
import { folderSums, leftToReview, reviewedFolders, unreviewedPaths } from "./rangeFolderSums";

function counted(path: string, added: number, removed: number) {
  return { path, lines: { kind: "counted", added, removed } satisfies RangeLineCounts };
}

function notCounted(path: string) {
  return { path, lines: { kind: "notCounted" } satisfies RangeLineCounts };
}

function sums(files: Parameters<typeof folderSums>[0]): Record<string, [number, number]> {
  return Object.fromEntries(
    [...folderSums(files)].map(([path, { added, removed }]) => [path, [added, removed]]),
  );
}

test("folderSums: a file three folders deep counts in all three, beside the files at each level", () => {
  expect(
    sums([
      counted("src/board/parts/card.ts", 5, 2),
      counted("src/board/view.ts", 3, 1),
      counted("src/main.ts", 10, 20),
      counted("docs/README.md", 4, 1),
    ]),
  ).toEqual({
    src: [18, 23],
    "src/board": [8, 3],
    "src/board/parts": [5, 2],
    docs: [4, 1],
  });
});

test("folderSums: a joined chain has the chain's sum at its deepest folder, the key its row carries", () => {
  expect(sums([counted("a/b/c/x.ts", 7, 3), counted("a/b/c/y.ts", 1, 1)])).toEqual({
    a: [8, 4],
    "a/b": [8, 4],
    "a/b/c": [8, 4],
  });
});

test("folderSums: a notCounted file beside counted ones adds nothing", () => {
  expect(sums([notCounted("public/logo.png"), counted("public/index.html", 2, 1)])).toEqual({
    public: [2, 1],
  });
});

test("folderSums: a folder holding only notCounted files has no entry", () => {
  const files = [notCounted("public/logo.png"), notCounted("public/icons/a.png")];
  expect(folderSums(files).size).toBe(0);
});

test("folderSums: a counted +0 −0 file alone in a folder gives zeros", () => {
  expect(folderSums([counted("tools/build.sh", 0, 0)]).get("tools")).toEqual({
    kind: "counted",
    added: 0,
    removed: 0,
  });
});

test("folderSums: a root-level file adds to no key", () => {
  expect(sums([counted("config", 3, 3), counted("data/x.json", 1, 0)])).toEqual({
    data: [1, 0],
  });
});

test("reviewedFolders: only folders whose every file at any depth is reviewed; changedSinceReview and unmarked keep them out", async () => {
  const start = await createFixtureRangeSource(log, "?range=review").openRange();
  if (!start.ok) {
    throw new Error("the fixture did not open");
  }
  const marked: readonly [string, ReviewMark | null][] = [
    ["src/board/parts/card.ts", "reviewed"],
    ["src/board/view.ts", "reviewed"],
    ["src/main.ts", null],
    ["docs/keys.md", "changedSinceReview"],
    ["docs/README.md", "reviewed"],
    ["README.md", "reviewed"],
  ];
  const ids = start.value.files.map(({ id }) => id);
  const files = marked.map(([path], index) => {
    const id = ids[index];
    if (id === undefined) {
      throw new Error(`the fixture has no file ${index}`);
    }
    return { id, path };
  });
  const marks = new Map<RangeFileId, ReviewMark>(
    files.flatMap(({ id }, index): [RangeFileId, ReviewMark][] => {
      const mark = marked[index]?.[1] ?? null;
      return mark === null ? [] : [[id, mark]];
    }),
  );
  expect([...reviewedFolders(files, marks)].toSorted()).toEqual(["src/board", "src/board/parts"]);
});

async function fixtureIds(count: number): Promise<readonly RangeFileId[]> {
  const start = await createFixtureRangeSource(log, "?range=review").openRange();
  if (!start.ok || start.value.files.length < count) {
    throw new Error("the fixture did not open");
  }
  return start.value.files.slice(0, count).map(({ id }) => id);
}

async function left(
  listed: readonly [RangeLineCounts, ReviewMark | null][],
): Promise<RangeLineCounts> {
  const ids = await fixtureIds(listed.length);
  const files = ids.map((id, index): { id: RangeFileId; lines: RangeLineCounts } => ({
    id,
    lines: listed[index]?.[0] ?? { kind: "notCounted" },
  }));
  const marks = new Map<RangeFileId, ReviewMark>(
    ids.flatMap((id, index): [RangeFileId, ReviewMark][] => {
      const mark = listed[index]?.[1] ?? null;
      return mark === null ? [] : [[id, mark]];
    }),
  );
  return leftToReview(files, marks);
}

test("leftToReview: skips reviewed files, counts changedSinceReview and unmarked ones whole, ignores notCounted", async () => {
  expect(
    await left([
      [{ kind: "counted", added: 5, removed: 2 }, "reviewed"],
      [{ kind: "counted", added: 3, removed: 1 }, "changedSinceReview"],
      [{ kind: "counted", added: 10, removed: 20 }, null],
      [{ kind: "notCounted" }, null],
    ]),
  ).toEqual({ kind: "counted", added: 13, removed: 21 });
});

test("leftToReview: one unreviewed counted file is its own counts, zeros included", async () => {
  expect(await left([[{ kind: "counted", added: 0, removed: 4 }, null]])).toEqual({
    kind: "counted",
    added: 0,
    removed: 4,
  });
});

test("leftToReview: every file reviewed is notCounted", async () => {
  expect(
    await left([
      [{ kind: "counted", added: 5, removed: 2 }, "reviewed"],
      [{ kind: "counted", added: 1, removed: 1 }, "reviewed"],
    ]),
  ).toEqual({ kind: "notCounted" });
});

test("leftToReview: only notCounted files left unreviewed is notCounted", async () => {
  expect(
    await left([
      [{ kind: "counted", added: 5, removed: 2 }, "reviewed"],
      [{ kind: "notCounted" }, "changedSinceReview"],
    ]),
  ).toEqual({ kind: "notCounted" });
});

async function marked(listed: readonly [string, ReviewMark | null][]): Promise<{
  files: readonly { id: RangeFileId; path: string }[];
  marks: ReadonlyMap<RangeFileId, ReviewMark>;
}> {
  const ids = await fixtureIds(listed.length);
  const files = ids.map((id, index) => ({ id, path: listed[index]?.[0] ?? "" }));
  const marks = new Map<RangeFileId, ReviewMark>(
    ids.flatMap((id, index): [RangeFileId, ReviewMark][] => {
      const mark = listed[index]?.[1] ?? null;
      return mark === null ? [] : [[id, mark]];
    }),
  );
  return { files, marks };
}

const MIXED: readonly [string, ReviewMark | null][] = [
  ["b.ts", null],
  ["a/y.ts", "reviewed"],
  ["a/x.ts", "changedSinceReview"],
  ["c.ts", "reviewed"],
];

test("unreviewedPaths: unmarked and changedSinceReview files in list order, reviewed ones left out", async () => {
  const { files, marks } = await marked(MIXED);
  expect(unreviewedPaths(files, marks, "list")).toEqual(["b.ts", "a/x.ts"]);
});

test("unreviewedPaths: in tree mode the tree's file order, folders first", async () => {
  const { files, marks } = await marked(MIXED);
  expect(unreviewedPaths(files, marks, "tree")).toEqual(["a/x.ts", "b.ts"]);
});

test("unreviewedPaths: every file reviewed, or no files, is empty", async () => {
  const { files, marks } = await marked([
    ["a/x.ts", "reviewed"],
    ["b.ts", "reviewed"],
  ]);
  expect(unreviewedPaths(files, marks, "list")).toEqual([]);
  expect(unreviewedPaths([], marks, "tree")).toEqual([]);
});
