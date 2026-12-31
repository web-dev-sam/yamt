import type { MergeRequestIid, Person } from "../ipc";
import { displayName, ME_WORD, placeText, type ActivityRange, type Viewer } from "../mergeRequests";
import type { ActivityFailure, TimelineEntry } from "./mergeRequestActivity";
import { glabRefusalText, mergeRequestReference } from "./mergeRequestsText";
import { problemText } from "./problemText";
import { counted } from "./serverText";

export const ACTIVITY_OFF = "Show one person's activity";
export const ACTIVITY_PERSON = "Person";
export const ACTIVITY_RANGE = "Range";
export const LAST_WORD = "Last";
export const DAYS_WORD = "days";
export const OFF_WORD = "Off";

const UNITS: Readonly<Record<ActivityRange["kind"], readonly [one: string, many: string]>> = {
  weeks: ["week", "weeks"],
  months: ["month", "months"],
  days: ["day", "days"],
};
const SENTENCE_END = /[.!?]$/u;

/** The menu's words: "1 week", "3 months". */
export function rangeLabel(range: ActivityRange): string {
  const [one, many] = UNITS[range.kind];
  return counted(range.count, one, many);
}

/** "last week", "last 2 weeks", "last month", "last 24 hours", "last 10 days". */
export function rangeText(range: ActivityRange): string {
  if (range.count !== 1) {
    return `last ${rangeLabel(range)}`;
  }
  return range.kind === "days" ? "last 24 hours" : `last ${UNITS[range.kind][0]}`;
}

export function activityTitle(person: Viewer, range: ActivityRange): string {
  const whose = person.kind === "me" ? "Your activity" : `Activity of ${person.name}`;
  return `${whose}, ${rangeText(range)}`;
}

export function activityLoadingText(
  person: Viewer,
  range: ActivityRange,
  answered: number,
  asked: number,
): string {
  const read = `${answered} of ${counted(asked, "merge request", "merge requests")} read`;
  return `${activityTitle(person, range)}: ${read}`;
}

export function activityFailedText(
  person: Viewer,
  range: ActivityRange,
  row: { readonly iid: MergeRequestIid },
  why: string,
): string {
  const reason = SENTENCE_END.test(why) ? why : `${why}.`;
  return `${activityTitle(person, range)}. ${mergeRequestReference(row.iid)} was not read: ${reason} Refresh to try again.`;
}

/** Why a row's activity is missing: refused → glabRefusalText(answer); failed → problemText at step "activity". */
export function activityFailureText(failure: ActivityFailure, platform: string): string {
  return failure.kind === "refused"
    ? glabRefusalText(failure.answer)
    : problemText({ action: "mergeRequests", step: "activity", cause: failure.cause }, platform);
}

export function activityDotLabel(person: Viewer): string {
  const whose = person.kind === "me" ? "Your" : `${person.name}'s`;
  return `${whose} activity on this merge request`;
}

/** The box header's name: a person's own; for Me, the picture holder's name, else "Me". */
export function activityName(person: Viewer, picture: Person | null): string {
  if (person.kind === "person") {
    return person.name;
  }
  return picture === null ? ME_WORD : displayName(picture);
}

export function moreCommitsText(n: number): string {
  return `and ${n} more`;
}

function capitalized(text: string): string {
  return `${text.charAt(0).toUpperCase()}${text.slice(1)}`;
}

function labelsText(added: readonly string[], removed: readonly string[]): string {
  const parts = [
    ...(added.length > 0 ? [`added ${added.join(", ")}`] : []),
    ...(removed.length > 0 ? [`removed ${removed.join(", ")}`] : []),
  ];
  return `Labels: ${parts.join("; ")}`;
}

export function activityWords(what: TimelineEntry["what"]): string {
  switch (what.kind) {
    case "opened":
      return "Opened the merge request";
    case "commits":
      return `Added ${counted(what.count, "commit", "commits")}`;
    case "comment":
      return `${what.role === "started" ? "Commented" : "Replied"} on ${placeText(what.place)}`;
    case "resolved":
      return `Resolved a thread on ${placeText(what.place)}`;
    case "approved":
      return "Approved";
    case "unapproved":
      return "Revoked approval";
    case "requestedChanges":
      return "Requested changes";
    case "markedReady":
      return "Marked as ready";
    case "markedDraft":
      return "Marked as draft";
    case "editedTitle":
      return "Edited the title";
    case "editedDescription":
      return "Edited the description";
    case "reviewers":
    case "assignees":
      return capitalized(what.text);
    case "labels":
      return labelsText(what.added, what.removed);
    default: {
      const _exhaustive: never = what;
      return _exhaustive;
    }
  }
}
