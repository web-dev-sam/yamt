# Slice mr-toast-timing — success toasts close after 2 s, error toasts after 5 s

Owner, 2026-12-07: "reduce success to 2s and make error stay for 5s". Amends request
`docs/slices/request-mr-list-fixes.md` part B rule 3 and plan §2 #207 (was: success 8 s, error until ×). Base: main
`34694b4f`.

## Target

**Owned:** `frontend/src/ui/mergeRequestToasts.ts`, `frontend/src/ui/mergeRequestToasts.test.ts`,
`frontend/src/ui/AGENTS.md` (its toast sentence only).

**Read-only:** everything else. Docs outside `ui/AGENTS.md` are the orchestrator's.

## Contract

- Two named constants beside each other: a success (`refused: false`) closes after 2 000 ms, a refusal (`refused:
  true`) after 5 000 ms. Every toast gets its timer now; × still closes either at once. Replace, the four-toast cap and
  timer clearing on dismiss, replace and drop stay as they are.
- One timer rule: the duration is picked from `refused` in one place, not two scheduling branches.

## Acceptance

- Tests (fake timers): a success is open at 1 999 ms and gone at 2 000 ms; a refusal open at 4 999 ms and gone at
  5 000 ms; a replaced or dismissed refusal's timer is cleared. Existing tests asserting "a refusal stays" are rewritten
  to the new rule, not kept.
- `pnpm -C frontend typecheck`, `lint`, `fmt:check`, `test` clean; `just mutants HEAD` for `mergeRequestToasts.ts`.
- WebKit fixture (`just app-session start-fixture --name tt --diff --mr list --open-mr --size 1280x800`): Resolve !624
  (refusal) → toast gone about 5 s later; Resolve !640 (success) → toast gone about 2 s later.

## Skills

`skill://vue-conventions`, `skill://ts-conventions`, `skill://verification`.
