# Slice shift-in-text-field-web — Shift in a focused text field changes only its own box

Request `docs/slices/request-shift-in-text-field.md` (rules 1–5, non-goals, acceptance; read it whole); plan §2
**#202** (amends #200, #198 rule 3). Base: main (HEAD at spawn). Web only.

## Facts (given)

- `ui/useShiftHeld.ts`: `useShiftHeld()` (shared composable, `Readonly<Ref<boolean>>`, held state from `useKeyHold`
  and `shiftAfter`, real key release handled, #2146) and `useShiftTaps()`. Visual consumers of `useShiftHeld`:
  `RangeApp.vue:66` (folder slot's `RangeCounts` `invisible` while not held), `RangeThreadBox.vue:38` (Queue/Send via
  `gitlab.queueButton(text, shift)`; textarea `ref="field"`), `RangeMessage.vue:32` (the AI answer's Post box button,
  its textarea in the child `RangeMessageEditor.vue`), `MergeRequestFilter.vue:56` (the minus hint's tone). Grep
  again at spawn; every consumer is in scope.
- What a press does reads the click's own `event.shiftKey` (`RangeThreadBox.vue:138`, `RangeMessageEditor.vue:62`):
  unchanged (rule 5).

## Target

**Owned:** `frontend/src/ui/{useShiftHeld,useShiftHeld.test}.ts`, `frontend/src/ui/{RangeApp,RangeThreadBox,
RangeMessage,RangeMessageEditor,MergeRequestFilter}.vue`, `frontend/src/ui/AGENTS.md`; a new `ui/*.ts` + test only if
the focus rule does not fit `useShiftHeld.ts` (say why).

**Read-only:** everything else (`keyHold.ts`, `rangeGitLab.ts`). Doc lines outside `ui/AGENTS.md` go in
`deviations_from_brief`.

**Non-goals:** the request's non-goals; `useShiftTaps`.

## Contract (fixed; you may add, never change)

```ts
// ui/useShiftHeld.ts
/** Shift held, shown only where it belongs: true while Shift is held and either no text field has focus, or the
 *  focused text field is inside `within` (rules 1–4). No `within`: false whenever a text field has focus. */
export function useShiftHeld(within?: Readonly<Ref<HTMLElement | null>>): Readonly<Ref<boolean>>;
/** Rule 1 as a pure function, unit-tested. */
export function isTextField(element: Element | null): boolean;
```

- One key listener and one focus source for the window (shared; no listener per component). Focus read reactively
  (focusin/focusout or vueuse `useActiveElement`), so focusing or leaving a field while Shift is held updates at once.
- Consumers: `RangeApp.vue` no `within`; each thread box and each `RangeMessage` passes its own root element;
  `MergeRequestFilter.vue` its root.

## Change

1. Focus rule and scoped `useShiftHeld` as above; `isTextField` + the show rule tested (focus none / in scope / out of
   scope / non-text focus such as a button or checkbox).
2. Wire every consumer.
3. `ui/AGENTS.md`: the Shift paragraph(s) say Shift in a focused text field only reaches its own box.

## Acceptance

- `pnpm -C frontend typecheck`, `lint`, `fmt:check`, `test` clean; `just web-unused`, `just sfc-order`, `just
  arch-check` clean. `just mutants HEAD`: survivors on new lines killed or reasoned.
- WebKit fixture `just app-session start-fixture --name sf --range-case review --threads seeded --gitlab linedUp`,
  tree view, real WebDriver key actions (`keyDown`/`keyUp` `\uE008`): open a new comment box and a reply box; focus
  the new box's textarea, type, hold Shift → that box reads Send, the reply box reads Queue, every folder row's
  `RangeCounts` stays `visibility: hidden`; click the diff text (no field focused), hold Shift → sums visible, both
  boxes Send. Shots dark + light.

## Skills

`skill://vue-conventions`, `skill://ts-conventions`, `skill://verification`.
