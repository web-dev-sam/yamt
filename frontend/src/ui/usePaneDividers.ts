import type { ShallowRef } from "vue";

import type { Side } from "../ipc";
import {
  dragged,
  draggedDiff,
  type DiffSplitState,
  type DiffWidths,
  type PaneSplitState,
  type PaneWidths,
} from "./paneSplit";
import { useColumnDrag, type ColumnDrag, type ColumnDragBinding } from "./useColumnDrag";

type SplitWriter = Pick<PaneSplitState, "setPaneSplit" | "resetPaneSplit">;
type DiffSplitWriter = Pick<DiffSplitState, "setDiffSplit" | "resetDiffSplit">;
type Measured = { getBoundingClientRect(): { readonly width: number } };
type ColumnHosts = Readonly<Record<keyof DiffWidths, Readonly<ShallowRef<Measured | null>>>>;

type DividerHandle = {
  accepts(event: Pick<Event, "target" | "currentTarget">): boolean;
  press(): ColumnDrag | null;
  reset(): void;
};

function handle<W>(
  measure: () => W | null,
  moveBy: (widths: W, dx: number) => void,
  reset: () => void,
): DividerHandle {
  return {
    accepts: ({ target, currentTarget }) =>
      currentTarget !== null &&
      (target === currentTarget ||
        (target instanceof SVGSVGElement && target.parentNode === currentTarget)),
    press: () => {
      const widths = measure();
      if (widths === null) {
        return null;
      }
      return {
        moveBy: (dx) => {
          moveBy(widths, dx);
        },
      };
    },
    reset,
  };
}

export function dividerHandle(
  boundary: Side,
  measure: () => PaneWidths | null,
  split: SplitWriter,
): DividerHandle {
  return handle(
    measure,
    (widths, dx) => {
      split.setPaneSplit(dragged(widths, boundary, dx));
    },
    () => {
      split.resetPaneSplit();
    },
  );
}

export function diffDividerHandle(
  measure: () => DiffWidths | null,
  split: DiffSplitWriter,
): DividerHandle {
  return handle(
    measure,
    (widths, dx) => {
      split.setDiffSplit(draggedDiff(widths, dx));
    },
    () => {
      split.resetDiffSplit();
    },
  );
}

function columnWidths(hosts: ColumnHosts): DiffWidths | null {
  const left = hosts.left.value;
  const right = hosts.right.value;
  if (left === null || right === null) {
    return null;
  }
  return { left: left.getBoundingClientRect().width, right: right.getBoundingClientRect().width };
}

export function usePaneDividers(
  measure: () => PaneWidths | null,
  split: SplitWriter,
): Readonly<Record<Side, ColumnDragBinding>> {
  return {
    local: useColumnDrag(dividerHandle("local", measure, split)),
    remote: useColumnDrag(dividerHandle("remote", measure, split)),
  };
}

export function useDiffDivider(hosts: ColumnHosts, split: DiffSplitWriter): ColumnDragBinding {
  return useColumnDrag(diffDividerHandle(() => columnWidths(hosts), split));
}
