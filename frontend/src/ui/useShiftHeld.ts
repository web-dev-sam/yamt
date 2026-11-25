import { createSharedComposable, useActiveElement } from "@vueuse/core";
import { computed, type Ref } from "vue";

import { useKeyHold, type KeyHold } from "./keyHold";
import { isTypingTarget } from "./typingTarget";

export type ShiftEvent =
  | { readonly kind: "keydown"; readonly key: string }
  | { readonly kind: "keyup"; readonly key: string }
  | { readonly kind: "pointer"; readonly shiftKey: boolean; readonly pressed: boolean }
  | { readonly kind: "left" };

export type ShiftState =
  | { readonly kind: "up"; readonly taps: number }
  | { readonly kind: "held"; readonly alone: boolean; readonly taps: number };

const SHIFT = "Shift";
const POINTER_EVENTS = ["pointerdown", "pointermove", "pointerup"];

function released(state: ShiftState, tapped: boolean): ShiftState {
  return { kind: "up", taps: tapped ? state.taps + 1 : state.taps };
}

function whileHeld(state: Extract<ShiftState, { kind: "held" }>, event: ShiftEvent): ShiftState {
  switch (event.kind) {
    case "keydown":
      return event.key === SHIFT ? state : { ...state, alone: false };
    // X11 sends a key event's modifiers as they were just before it (Xlib XKeyEvent `state`), so WebKitGTK reports
    // Shift as still set on Shift's own release: only the key name tells.
    case "keyup":
      return event.key === SHIFT ? released(state, state.alone) : state;
    case "pointer":
      if (!event.shiftKey) {
        return released(state, false);
      }
      return event.pressed ? { ...state, alone: false } : state;
    case "left":
      return released(state, false);
  }
}

export function shiftAfter(state: ShiftState, event: ShiftEvent): ShiftState {
  if (state.kind === "held") {
    return whileHeld(state, event);
  }
  return event.kind === "keydown" && event.key === SHIFT
    ? { kind: "held", alone: true, taps: state.taps }
    : state;
}

const SHIFT_HOLD: KeyHold<ShiftState> = {
  start: { kind: "up", taps: 0 },
  after: shiftAfter,
  holding: (state) => state.kind === "held",
};

const useShiftState = createSharedComposable(() => useKeyHold(SHIFT_HOLD, POINTER_EVENTS));
const useFocused = createSharedComposable(() => useActiveElement());

/** Rule 1 of `docs/slices/request-shift-in-text-field.md`: a field the user can type into, a text area or a text-like
 *  input that is not `readOnly`, or an editable element not marked `aria-readonly` (CodeMirror's read-only content). */
export function isTextField(element: Element | null): boolean {
  if (element === null) {
    return false;
  }
  if (isTypingTarget(element)) {
    return !("readOnly" in element && element.readOnly === true);
  }
  return (
    "isContentEditable" in element &&
    element.isContentEditable === true &&
    element.getAttribute("aria-readonly") !== "true"
  );
}

function shownWith(focused: Element | null, within: HTMLElement | null): boolean {
  if (focused === null || !focused.isConnected || !isTextField(focused)) {
    return true;
  }
  return within !== null && within.contains(focused);
}

/** Shift held, shown only where it belongs: true while Shift is held and either no text field has focus, or the
 *  focused text field is inside `within`. No `within`: false whenever a text field has focus. */
export function useShiftHeld(within?: Readonly<Ref<HTMLElement | null>>): Readonly<Ref<boolean>> {
  const state = useShiftState();
  const focused = useFocused();
  return computed(
    () => state.value.kind === "held" && shownWith(focused.value ?? null, within?.value ?? null),
  );
}

/** Counts Shift taps: Shift down then up with no other key and no pointer press between. */
export const useShiftTaps = createSharedComposable((): Readonly<Ref<number>> => {
  const state = useShiftState();
  return computed(() => state.value.taps);
});
