import type { StorageLike } from "@vueuse/core";
import type { Ref } from "vue";

import type { Side } from "../ipc";
import { parseStored, storedValue } from "./windowStorage";

export type PaneSplit = { readonly local: number; readonly remote: number };
export type PaneWidths = {
  readonly local: number;
  readonly center: number;
  readonly remote: number;
};
export type Gutter = "strip" | "gap";
export type DiffSplit = { readonly left: number };
export type DiffWidths = { readonly left: number; readonly right: number };

export type PaneSplitState = {
  readonly paneSplit: Readonly<Ref<PaneSplit>>;
  setPaneSplit(split: PaneSplit): void;
  resetPaneSplit(): void;
};

export type DiffSplitState = {
  readonly diffSplit: Readonly<Ref<DiffSplit>>;
  setDiffSplit(split: DiffSplit): void;
  resetDiffSplit(): void;
};

const STORAGE_KEY = "yamt.panes.split";
const DIFF_STORAGE_KEY = "yamt.panes.diff";
const WARN_EVENT = "panes.storage_failed";
const PANES = 3;
const COLUMNS = 2;
const HALF = 0.5;
const MIN_PANE_PX = 220;
const MIN_SHARE = 0.01;
const FR_PER_SHARE = 100;
const GUTTER_WIDTH: Readonly<Record<Gutter, string>> = { strip: "2.5rem", gap: "1px" };

export const EQUAL_SPLIT: PaneSplit = { local: 1 / PANES, remote: 1 / PANES };
export const EQUAL_DIFF_SPLIT: DiffSplit = { left: HALF };

function track(least: string, share: number): string {
  return `minmax(${least}, ${share * FR_PER_SHARE}fr)`;
}

export function paneColumns(split: PaneSplit, gutter: Gutter): string {
  const width = GUTTER_WIDTH[gutter];
  const least = `min(${MIN_PANE_PX}px, calc((100% - 2 * ${width}) / ${PANES}))`;
  const center = 1 - split.local - split.remote;
  return [
    track(least, split.local),
    width,
    track(least, center),
    width,
    track(least, split.remote),
  ].join(" ");
}

export function diffColumns(split: DiffSplit): string {
  const width = GUTTER_WIDTH.strip;
  const least = `min(${MIN_PANE_PX}px, calc((100% - ${width}) / ${COLUMNS}))`;
  return [track(least, split.left), width, track(least, 1 - split.left)].join(" ");
}

export function dragged(widths: PaneWidths, boundary: Side, dx: number): PaneSplit {
  const total = widths.local + widths.center + widths.remote;
  const least = Math.min(MIN_PANE_PX, total / PANES);
  const moved = boundary === "local" ? widths.local : widths.remote;
  const kept = boundary === "local" ? widths.remote : widths.local;
  const pair = moved + widths.center;
  const floor = Math.min(least, pair * HALF);
  const toward = boundary === "local" ? dx : -dx;
  const width = Math.min(Math.max(moved + toward, floor), pair - floor);
  return boundary === "local"
    ? { local: width / total, remote: kept / total }
    : { local: kept / total, remote: width / total };
}

export function draggedDiff(widths: DiffWidths, dx: number): DiffSplit {
  const total = widths.left + widths.right;
  const floor = Math.min(MIN_PANE_PX, total * HALF);
  const left = Math.min(Math.max(widths.left + dx, floor), total - floor);
  return { left: left / total };
}

function readSplit(raw: string): PaneSplit {
  const value = parseStored(raw);
  if (typeof value !== "object" || value === null || !("local" in value) || !("remote" in value)) {
    return EQUAL_SPLIT;
  }
  const { local, remote } = value;
  const valid =
    typeof local === "number" &&
    typeof remote === "number" &&
    local >= MIN_SHARE &&
    remote >= MIN_SHARE &&
    local + remote <= 1 - MIN_SHARE;
  return valid ? { local, remote } : EQUAL_SPLIT;
}

function readDiffSplit(raw: string): DiffSplit {
  const value = parseStored(raw);
  if (typeof value !== "object" || value === null || !("left" in value)) {
    return EQUAL_DIFF_SPLIT;
  }
  const { left } = value;
  const valid = typeof left === "number" && left >= MIN_SHARE && left <= 1 - MIN_SHARE;
  return valid ? { left } : EQUAL_DIFF_SPLIT;
}

export function createPaneSplit(storage?: StorageLike): PaneSplitState {
  const paneSplit = storedValue<PaneSplit>(
    STORAGE_KEY,
    EQUAL_SPLIT,
    { read: readSplit, write: ({ local, remote }) => JSON.stringify({ local, remote }) },
    WARN_EVENT,
    storage,
  );
  return {
    paneSplit,
    setPaneSplit: (split) => {
      paneSplit.value = split;
    },
    resetPaneSplit: () => {
      paneSplit.value = EQUAL_SPLIT;
    },
  };
}

export function createDiffSplit(storage?: StorageLike): DiffSplitState {
  const diffSplit = storedValue<DiffSplit>(
    DIFF_STORAGE_KEY,
    EQUAL_DIFF_SPLIT,
    { read: readDiffSplit, write: ({ left }) => JSON.stringify({ left }) },
    WARN_EVENT,
    storage,
  );
  return {
    diffSplit,
    setDiffSplit: (split) => {
      diffSplit.value = split;
    },
    resetDiffSplit: () => {
      diffSplit.value = EQUAL_DIFF_SPLIT;
    },
  };
}
