import { viewerNamed, type Viewer } from "./discussions";
import type { ReviewFor } from "./filters";
import { reviewFrom, storedPerson } from "./stored";

const TWO = 2;
const THREE = 3;
const FOUR = 4;
type UpToThree = 1 | typeof TWO | typeof THREE;

export type ActivityRange =
  | { readonly kind: "weeks"; readonly count: UpToThree | typeof FOUR }
  | { readonly kind: "months"; readonly count: UpToThree }
  /** 1–MAX_DAYS whole days: built only by daysRange. */
  | { readonly kind: "days"; readonly count: number };
export type ActivityChoice = {
  readonly person: ReviewFor;
  /** The person's display name, kept so the choice can be named before any row is listed. */
  readonly name: string | null;
  readonly range: ActivityRange;
};
export type StoredActivity = {
  readonly person: string;
  readonly name?: string;
  readonly range: string;
};

const DAY_MS = 86_400_000;
const WEEK_DAYS = 7;
const MONTH_DAYS = 30;
export const MAX_DAYS = 365;

export const ACTIVITY_RANGES: readonly ActivityRange[] = [
  { kind: "weeks", count: 1 },
  { kind: "weeks", count: TWO },
  { kind: "weeks", count: THREE },
  { kind: "weeks", count: FOUR },
  { kind: "months", count: 1 },
  { kind: "months", count: TWO },
  { kind: "months", count: THREE },
];
export const FIRST_RANGE: ActivityRange = { kind: "weeks", count: 1 };

const UNIT_WORDS: Readonly<Record<ActivityRange["kind"], string>> = {
  weeks: "w",
  months: "m",
  days: "d",
};
const DAYS_WORD = /^(?<count>[1-9]\d*)d$/u;

export function daysRange(typed: number): ActivityRange | null {
  return Number.isInteger(typed) && typed >= 1 && typed <= MAX_DAYS
    ? { kind: "days", count: typed }
    : null;
}

function rangeDays(range: ActivityRange): number {
  switch (range.kind) {
    case "weeks":
      return range.count * WEEK_DAYS;
    case "months":
      return range.count * MONTH_DAYS;
    case "days":
      return range.count;
  }
}

export function rangeMs(range: ActivityRange): number {
  return rangeDays(range) * DAY_MS;
}

export function sameRange(a: ActivityRange, b: ActivityRange): boolean {
  return a.kind === b.kind && a.count === b.count;
}

/** The entries at or after `now − rangeMs(range)`, newest first; equal times keep their order. */
export function timeline<E extends { readonly at: number }>(
  entries: readonly E[],
  now: number,
  range: ActivityRange,
): readonly E[] {
  const from = now - rangeMs(range);
  return entries.filter((entry) => entry.at >= from).toSorted((a, b) => b.at - a.at);
}

function rangeWord(range: ActivityRange): string {
  return `${range.count}${UNIT_WORDS[range.kind]}`;
}

function rangeFrom(word: unknown): ActivityRange | null {
  if (typeof word !== "string") {
    return null;
  }
  const listed = ACTIVITY_RANGES.find((range) => rangeWord(range) === word);
  if (listed !== undefined) {
    return listed;
  }
  const count = DAYS_WORD.exec(word)?.groups?.["count"];
  return count === undefined ? null : daysRange(Number(count));
}

export function activityFrom(stored: unknown): ActivityChoice | null {
  if (typeof stored !== "object" || stored === null) {
    return null;
  }
  const person = reviewFrom(Reflect.get(stored, "person"));
  const range = rangeFrom(Reflect.get(stored, "range"));
  if (person === null || range === null) {
    return null;
  }
  const name: unknown = Reflect.get(stored, "name");
  return { person, name: typeof name === "string" ? name : null, range };
}

/** viewerNamed for the chosen person, Off reading as Me; a person is named by the kept name, else the username. */
export function activityViewer(choice: ActivityChoice | null, me: string | null): Viewer {
  return viewerNamed(choice?.person ?? null, me, (username) => choice?.name ?? username);
}

export function storedActivity(choice: ActivityChoice): StoredActivity {
  const stored = { person: storedPerson(choice.person), range: rangeWord(choice.range) };
  return choice.name === null ? stored : { ...stored, name: choice.name };
}
