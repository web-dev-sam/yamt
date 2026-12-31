import type * as Generated from "./bindings";
import { isMergeRequestIid, type MergeRequestIid, type WebPage } from "./domain";
import { toTime, toWebPage } from "./mergeRequestDomain";
import { branded } from "./validate";

type Paged<A> = A extends { readonly page: Generated.WebPage | null }
  ? Readonly<Omit<A, "page">> & { readonly page: WebPage | null }
  : Readonly<A>;

/** The generated `Activity`, each comment's and resolve's page a `WebPage`. */
export type ActivityWhat = Paged<Generated.Activity>;
export type ActivityEntry = {
  /** Milliseconds since 1970, from GitLab's ISO 8601 time. */
  readonly at: number;
  readonly what: ActivityWhat;
};
export type ActivityAnswer =
  | { readonly kind: "read"; readonly entries: readonly ActivityEntry[] }
  | Readonly<Exclude<Generated.ActivityAnswer, { kind: "read" }>>;
export type RowActivity = { readonly iid: MergeRequestIid; readonly answer: ActivityAnswer };

function toWhat(raw: Generated.Activity, field: string): ActivityWhat {
  if (raw.kind !== "comment" && raw.kind !== "resolved") {
    return raw;
  }
  return { ...raw, page: raw.page === null ? null : toWebPage(raw.page, `${field}.page`) };
}

function toEntry(raw: Generated.ActivityEntry, field: string): ActivityEntry {
  return { at: toTime(raw.at, `${field}.at`), what: toWhat(raw.what, `${field}.what`) };
}

function toAnswer(raw: Generated.ActivityAnswer, field: string): ActivityAnswer {
  if (raw.kind !== "read") {
    return raw;
  }
  return {
    kind: "read",
    entries: raw.entries.map((entry, at) => toEntry(entry, `${field}.entries[${at}]`)),
  };
}

/** The iid branded, each entry's time in ms and each page through toWebPage; a bad field throws, naming it. */
export function toRowActivity(raw: Generated.RowActivity, index: number): RowActivity {
  const field = `rows[${index}]`;
  return {
    iid: branded(raw.iid, isMergeRequestIid, `${field}.iid`),
    answer: toAnswer(raw.answer, `${field}.answer`),
  };
}
