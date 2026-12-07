import { shallowRef, type ShallowRef } from "vue";

import type { MergeRequestIid, MergeRequestRow, MergeRequestSource, WebPage } from "../ipc";
import { claimRow, createRowActions, setRow, type RowActions } from "./mergeRequestActions";
import { rowReplyText } from "./mergeRequestRowReplyText";
import { openReplyText, pageProblemText, type PageKind } from "./mergeRequestsText";
import { createToasts, type Toasts } from "./mergeRequestToasts";
import { attempt, type Problem } from "./problem";

export type Opening = { readonly kind: "fetching" };

export type Pages = {
  readonly pageProblem: Readonly<ShallowRef<string | null>>;
  openChanges(iid: MergeRequestIid): Promise<void>;
  openPage(clicked: PageKind, page: WebPage): Promise<void>;
  dismissPageProblem(): void;
};

/** What a row's buttons run, and the window's toasts their replies become. */
export type PageState = {
  readonly openings: ShallowRef<ReadonlyMap<MergeRequestIid, Opening>>;
  readonly pageProblem: ShallowRef<string | null>;
  readonly toasts: Toasts;
  readonly rowActions: RowActions;
};

type Deps = {
  readonly source: MergeRequestSource;
  readonly report: (problem: Problem) => void;
};

type State = PageState & Deps;

export function pageState(
  deps: Deps,
  rows: () => readonly Pick<MergeRequestRow, "iid" | "title">[],
): PageState {
  const toasts = createToasts(rows);
  return {
    openings: shallowRef<ReadonlyMap<MergeRequestIid, Opening>>(new Map()),
    pageProblem: shallowRef<string | null>(null),
    toasts,
    rowActions: createRowActions({
      ...deps,
      replied: (iid, reply) => {
        toasts.show({ iid, ...rowReplyText(reply, iid) });
      },
    }),
  };
}

async function openChanges(state: State, iid: MergeRequestIid): Promise<void> {
  if (!claimRow(state.openings, iid, { kind: "fetching" })) {
    return;
  }
  const outcome = await attempt(() => state.source.openMergeRequest(iid));
  setRow(state.openings, iid, null);
  if (!outcome.ok) {
    state.report({ action: "mergeRequests", step: "open", cause: outcome.cause });
    return;
  }
  const reply = outcome.value;
  if (reply.kind !== "opened") {
    state.toasts.show({ iid, text: openReplyText(reply, iid), refused: true });
  }
}

async function openPage(state: State, clicked: PageKind, page: WebPage): Promise<void> {
  const outcome = await attempt(() => state.source.openPage(page));
  if (!outcome.ok) {
    state.report({ action: "mergeRequests", step: clicked, cause: outcome.cause });
    return;
  }
  state.pageProblem.value = pageProblemText(outcome.value, clicked);
}

export function pagesOf(state: State): Pages {
  return {
    pageProblem: state.pageProblem,
    openChanges: (iid) => openChanges(state, iid),
    openPage: (clicked, page) => openPage(state, clicked, page),
    dismissPageProblem: () => {
      state.pageProblem.value = null;
    },
  };
}
