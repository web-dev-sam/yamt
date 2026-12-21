import { shallowRef, type ShallowRef } from "vue";

import type { MergeRequestIid, MergeRequestRow } from "../ipc";

export const SUCCESS_SHOWN_MS = 2_000;
const REFUSAL_SHOWN_MS = 5_000;
const MOST_TOASTS = 4;

export type Toast = {
  readonly id: number;
  readonly iid: MergeRequestIid;
  readonly title: string;
  readonly text: string;
  readonly refused: boolean;
};

type ToastMessage = Pick<Toast, "iid" | "text" | "refused">;

export type Toasts = {
  readonly toasts: Readonly<ShallowRef<readonly Toast[]>>;
  readonly show: (message: ToastMessage) => void;
  readonly dismiss: (id: number) => void;
};

/** The window's toasts, newest last; a toast's title is its row's in `rows` when shown. */
export function createToasts(
  rows: () => readonly Pick<MergeRequestRow, "iid" | "title">[],
): Toasts {
  const toasts = shallowRef<readonly Toast[]>([]);
  const timers = new Map<number, ReturnType<typeof setTimeout>>();
  let shownCount = 0;

  function forget(id: number): void {
    clearTimeout(timers.get(id));
    timers.delete(id);
  }

  function dismiss(id: number): void {
    forget(id);
    toasts.value = toasts.value.filter((toast) => toast.id !== id);
  }

  function show(message: ToastMessage): void {
    const id = shownCount;
    shownCount += 1;
    const title = rows().find((row) => row.iid === message.iid)?.title ?? "";
    const kept = toasts.value.filter((toast) => toast.iid !== message.iid);
    const next = [...kept, { ...message, id, title }].slice(-MOST_TOASTS);
    for (const gone of toasts.value.filter((toast) => !next.includes(toast))) {
      forget(gone.id);
    }
    toasts.value = next;
    timers.set(
      id,
      setTimeout(
        () => {
          dismiss(id);
        },
        message.refused ? REFUSAL_SHOWN_MS : SUCCESS_SHOWN_MS,
      ),
    );
  }

  return { toasts, show, dismiss };
}
