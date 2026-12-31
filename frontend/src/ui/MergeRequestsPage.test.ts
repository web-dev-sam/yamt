import type { StorageLike } from "@vueuse/core";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { createSSRApp, h, shallowRef, type ShallowRef } from "vue";
import { renderToString } from "vue/server-renderer";

import {
  createFixtureCompareSource,
  isDiscussionId,
  isMergeRequestIid,
  log,
  type DiscussionDetails,
  type DiscussionId,
  type MergeRequestIid,
} from "../ipc";
import {
  agoText,
  dateTimeText,
  daysRange,
  reviewFailedText,
  reviewSortedText,
  timeline,
  type Viewer,
} from "../mergeRequests";
import type { TimelineEntry } from "./mergeRequestActivity";
import MergeRequestActivityDot from "./MergeRequestActivityDot.vue";
import MergeRequestActivityEntry from "./MergeRequestActivityEntry.vue";
import {
  ACTIVITY_OFF,
  activityDotLabel,
  activityFailedText,
  activityFailureText,
  activityLoadingText,
  activityTitle,
  activityWords,
} from "./mergeRequestActivityText";
import { copyBranchTitle } from "./mergeRequestBranchText";
import { createMergeRequests, type MergeRequests } from "./mergeRequests";
import { registerMergeRequests } from "./mergeRequestsStore";
import {
  discussionsFailedText,
  PAGE_TITLE,
  PERSON_VIEW,
  PERSON_VIEW_TIP,
  REVIEW_MODE,
} from "./mergeRequestsText";
import MergeRequestsView from "./MergeRequestsView.vue";
import type { Screen } from "./screen";

vi.mock("./tooltip", () => ({
  vTooltip: {
    getSSRProps: ({ value }: { value: string | null }) => ({ "data-tooltip": value }),
  },
}));
/** The page's filter menu, held by the test: SSR renders no opener to point at. */
const menu = vi.hoisted(() => {
  const openFor: { value: string | null } = { value: null };
  return { openFor, dismissed: 0 };
});
vi.mock("./useHoverMenu", () => ({
  useHoverMenu: () => ({
    openFor: menu.openFor,
    above: false,
    pointerEntered: () => undefined,
    pointerLeft: () => undefined,
    openerClicked: async () => undefined,
    menuKey: () => undefined,
    dismiss: async () => {
      menu.dismissed += 1;
      menu.openFor.value = null;
    },
    close: async () => {
      menu.openFor.value = null;
    },
  }),
}));

/** Whether every hover box renders open: SSR has no pointer to hover with. */
const boxes = vi.hoisted(() => ({ open: false }));
// vi.mock is hoisted above the file's imports (vitest "vi.mock"), so its factory imports vue itself.
vi.mock("./useHoverBox", async (actual: () => Promise<object>) => {
  const { computed, shallowRef: open } = await import("vue");
  return {
    ...(await actual()),
    useHoverBox: () => ({
      open: open(boxes.open),
      placement: computed(() => ({ left: "0px", top: "0px" })),
      on: {
        pointerenter: () => undefined,
        pointerleave: () => undefined,
        focusin: () => undefined,
        focusout: () => undefined,
        keydown: () => undefined,
      },
      close: () => undefined,
      keepFocus: () => undefined,
    }),
  };
});

const PAUSE_MS = 400;
const THREADS = 637;

class FakeKeyboardEvent extends Event {
  readonly key: string;

  constructor(key: string) {
    super("keydown", { cancelable: true });
    this.key = key;
  }
}

let screen: ShallowRef<Screen>;
let slice: MergeRequests;

beforeEach(() => {
  const document = new EventTarget();
  vi.stubGlobal("document", document);
  vi.stubGlobal("window", Object.assign(new EventTarget(), { document }));
  vi.useFakeTimers();
  vi.spyOn(log, "info").mockImplementation(() => undefined);
  menu.openFor.value = null;
  menu.dismissed = 0;
  boxes.open = false;
  screen = shallowRef<Screen>({ kind: "files" });
  slice = createMergeRequests({
    source: createFixtureCompareSource(log, "?mr=list", {}),
    screen,
    report: () => undefined,
    discussionDetails: () => "lazy",
  });
  registerMergeRequests(slice);
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

function iid(value: number): MergeRequestIid {
  if (!isMergeRequestIid(value)) {
    throw new Error(`${value} is not an iid`);
  }
  return value;
}

function d(serial: number): DiscussionId {
  const id = String(serial).padStart(40, "0");
  if (!isDiscussionId(id)) {
    throw new Error(`${id} is not a discussion id`);
  }
  return id;
}

/** The page's window `keydown` listener, taken from its registration: Vue's SSR runs `useEventListener`'s
 *  immediate watch once and stops it before the render ends (runtime-core `doWatch`, `isInSSRComponentSetup`),
 *  so a dispatch on the window would reach nothing. The page registers before any child. */
async function pageKeys(asking: boolean): Promise<(event: Event) => void> {
  const added = vi.spyOn(window, "addEventListener");
  slice.show();
  await vi.advanceTimersByTimeAsync(0);
  await renderToString(createSSRApp({ render: () => h(MergeRequestsView, { asking }) }));
  const listener = added.mock.calls.find(([type]) => type === "keydown")?.[1];
  if (typeof listener !== "function") {
    throw new Error("the page listens to no keydown");
  }
  return listener;
}

/** An Escape reaching the page's listener; `taken`: a box or a field took it first. */
function escape(keys: (event: Event) => void, taken = false): FakeKeyboardEvent {
  const event = new FakeKeyboardEvent("Escape");
  if (taken) {
    event.preventDefault();
  }
  keys(event);
  return event;
}

test("escape_never_leaves_the_page", async () => {
  const keys = await pageKeys(false);
  const onBack = escape(keys);
  const onBody = escape(keys);
  const closingBox = escape(keys, true);
  const afterBox = escape(keys);
  await slice.refresh();
  slice.showThread(iid(THREADS), d(1));
  await vi.advanceTimersByTimeAsync(PAUSE_MS);
  slice.closeThread();
  const afterThread = escape(keys);

  expect(
    [onBack, onBody, closingBox, afterBox, afterThread].map((event) => event.defaultPrevented),
  ).toEqual([false, false, true, false, false]);
  expect([screen.value.kind, menu.dismissed]).toEqual(["mergeRequests", 0]);
});

test("escape_still_closes_an_open_filter_menu", async () => {
  const keys = await pageKeys(false);
  menu.openFor.value = "assignee";
  const closing = escape(keys);
  expect([closing.defaultPrevented, menu.dismissed, menu.openFor.value]).toEqual([true, 1, null]);
  const after = escape(keys);
  expect([after.defaultPrevented, menu.dismissed]).toEqual([false, 1]);

  menu.openFor.value = "review";
  const taken = escape(keys, true);
  expect([taken.defaultPrevented, menu.dismissed, menu.openFor.value]).toEqual([true, 1, "review"]);
  const other = new FakeKeyboardEvent("Enter");
  keys(other);
  expect([other.defaultPrevented, menu.dismissed, screen.value.kind]).toEqual([
    false,
    1,
    "mergeRequests",
  ]);
});

test("escape_with_a_question_open_is_the_questions", async () => {
  const keys = await pageKeys(true);
  menu.openFor.value = "label";
  const pressed = escape(keys);
  expect([pressed.defaultPrevented, menu.dismissed, menu.openFor.value]).toEqual([
    false,
    0,
    "label",
  ]);
});

test("a refused Resolve is a toast naming its merge request, not a line under the row", async () => {
  const refusing = iid(624);
  slice.show();
  await vi.advanceTimersByTimeAsync(0);
  const resolving = slice.resolve(refusing);
  await vi.advanceTimersByTimeAsync(4_000);
  await resolving;
  const [toast] = slice.toasts.value;
  if (toast === undefined) {
    throw new Error("the fixture refuses Resolve on !624");
  }
  expect(toast.refused).toBe(true);

  const html = await renderToString(
    createSSRApp({ render: () => h(MergeRequestsView, { asking: false }) }),
  );
  const text = toast.text.replaceAll("'", "&#39;");
  const toasts = html.slice(html.lastIndexOf("<ol"));
  expect(html.split(text)).toHaveLength(2);
  expect(toasts).toContain('role="alert"');
  expect(toasts).toContain("!624");
  expect(toasts).toContain(toast.title);
  expect(toasts).toContain(text);
  expect(toasts).toContain("text-problem-error");
});

const PLATFORM = "Linux x86_64";
const ANNA = { kind: "person", username: "anna" } as const;
const CHIARA = { kind: "person", username: "chiara" } as const;

async function fullSlice(): Promise<void> {
  vi.stubGlobal("navigator", { platform: PLATFORM });
  slice = createMergeRequests({
    source: createFixtureCompareSource(log, "?mr=list", {}),
    screen,
    report: () => undefined,
    discussionDetails: () => "full",
  });
  registerMergeRequests(slice);
  const finding = slice.findProject();
  slice.show();
  await vi.advanceTimersByTimeAsync(0);
  await finding;
}

async function page(): Promise<string> {
  const html = await renderToString(
    createSSRApp({ render: () => h(MergeRequestsView, { asking: false }) }),
  );
  return html.replaceAll(/<!--[[\]]?-->/gu, "");
}

function attribute(text: string): string {
  return text
    .replaceAll("&", "&amp;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}

/** A filter-row opener's markup, found by the one `aria-label` the page gives it. */
function labelledButton(html: string, text: string): string {
  const label = `aria-label="${attribute(text)}"`;
  expect(html.split(label)).toHaveLength(2);
  const start = html.lastIndexOf("<button", html.indexOf(label));
  return html.slice(start, html.indexOf("</button>", start));
}

test("the_review_mode_button_reads_review_mode_while_off", async () => {
  await fullSlice();
  const button = labelledButton(await page(), REVIEW_MODE);

  expect(button).toContain('aria-haspopup="menu"');
  expect(button).toContain(`data-tooltip="${REVIEW_MODE}"`);
  expect(button).not.toContain("border-primary");
  expect(button).not.toContain("text-problem-error");
});

test("the_review_mode_button_takes_the_order_words_with_and_without_loading_rows", async () => {
  await fullSlice();
  slice.click("reviewer", ANNA, false);
  slice.setDraft("ready");
  slice.review(ANNA);
  const loading = slice.reviewSort.value;
  if (loading?.kind !== "sorted" || loading.loading === 0) {
    throw new Error("the fixture answers the discussions at once");
  }
  const whileLoading = reviewSortedText(slice.viewer.value, loading.loading);
  const early = labelledButton(await page(), whileLoading);
  expect(early).toContain(`data-tooltip="${attribute(whileLoading)}"`);
  expect(early).toContain("border-primary");
  expect(early).not.toContain("text-problem-error");

  await vi.advanceTimersByTimeAsync(PAUSE_MS * 10);
  expect(slice.reviewSort.value).toEqual({ kind: "sorted", loading: 0 });
  const sorted = reviewSortedText(slice.viewer.value, 0);
  const html = await page();
  const late = labelledButton(html, sorted);
  expect(late).toContain(`data-tooltip="${attribute(sorted)}"`);
  expect(late).not.toContain("text-problem-error");
  expect(html.split(attribute(sorted))).toHaveLength(3);
});

test("the_review_mode_button_spins_until_every_shown_rows_discussions_are_in", async () => {
  await fullSlice();
  slice.click("reviewer", ANNA, false);
  slice.setDraft("ready");
  const off = labelledButton(await page(), REVIEW_MODE);
  slice.review(ANNA);
  const loading = slice.reviewSort.value;
  if (loading?.kind !== "sorted" || loading.loading === 0) {
    throw new Error("the fixture answers the discussions at once");
  }
  const early = labelledButton(await page(), reviewSortedText(slice.viewer.value, loading.loading));
  await vi.advanceTimersByTimeAsync(PAUSE_MS * 10);
  const late = labelledButton(await page(), reviewSortedText(slice.viewer.value, 0));

  expect(off).toContain('aria-busy="false"');
  expect(off).not.toContain("animate-spin");
  expect(early).toContain('aria-busy="true"');
  expect(early).toContain("animate-spin");
  expect(late).toContain('aria-busy="false"');
  expect(late).not.toContain("animate-spin");
});

test("the_review_mode_button_names_a_failed_row_in_the_error_colour", async () => {
  await fullSlice();
  slice.review(CHIARA);
  await vi.advanceTimersByTimeAsync(PAUSE_MS * 10);
  const sort = slice.reviewSort.value;
  if (sort?.kind !== "failed") {
    throw new Error("the fixture fails one row's discussions");
  }
  const text = reviewFailedText(
    slice.viewer.value,
    sort.iid,
    discussionsFailedText(sort.failure, PLATFORM),
  );
  const button = labelledButton(await page(), text);

  expect(button).toContain(`data-tooltip="${attribute(text)}"`);
  expect(button).toContain("text-problem-error");
});

test("the_discussions_button_sits_in_the_header_right_of_the_title_and_opens_the_view", async () => {
  slice.show();
  await vi.advanceTimersByTimeAsync(0);
  await slice.refresh();
  const html = await page();
  const header = html.slice(html.indexOf("<header"), html.indexOf("</header>"));
  const filters = html.slice(html.indexOf('aria-label="Filters"'));
  const title = header.indexOf(`${PAGE_TITLE}</h2>`);
  const discussions = header.indexOf(`data-tooltip="${PERSON_VIEW_TIP}"`);

  expect(title).toBeGreaterThan(0);
  expect(discussions).toBeGreaterThan(title);
  expect(header.indexOf("ml-auto")).toBeGreaterThan(discussions);
  expect(header).toContain('aria-pressed="false"');
  expect(header).toContain(PERSON_VIEW);
  expect(filters).not.toContain(PERSON_VIEW_TIP);

  slice.openPersonView();
  const open = await page();
  const openHeader = open.slice(open.indexOf("<header"), open.indexOf("</header>"));
  expect(openHeader).toContain('aria-pressed="true"');
  expect(open).toContain("Back to list");

  slice.leavePersonView();
  const left = await page();
  expect(left.slice(left.indexOf("<header"), left.indexOf("</header>"))).toContain(
    'aria-pressed="false"',
  );
});

test("each_row_has_a_branch_copy_row_control_after_its_meta_line_and_before_its_labels", async () => {
  slice.show();
  await vi.advanceTimersByTimeAsync(0);
  await slice.refresh();
  const html = await page();
  const fork = slice.rows.value.find((row) => row.fromFork && row.labels.length > 0);
  if (fork === undefined) {
    throw new Error("the fixture lists a labelled fork row");
  }
  const start = html.lastIndexOf("<li", html.indexOf(`>!${fork.iid}<`));
  const row = html.slice(start, html.indexOf("</li>", start));
  const words = copyBranchTitle(fork.sourceBranch);
  const label = row.indexOf(`aria-label="${attribute(words)}"`);
  const button = row.slice(row.lastIndexOf("<button", label), row.indexOf("</button>", label));

  expect(fork.sourceBranch).toBe(`${fork.iid}-show-overdue-cards-in-red`);
  expect(button).toContain("data-row-control");
  expect(button).toContain(`data-tooltip="${attribute(words)}"`);
  expect(button).toContain("shrink-0");
  expect(button).not.toContain("text-problem-error");
  expect(row.indexOf("</p>")).toBeLessThan(label);
  expect(label).toBeLessThan(row.indexOf(attribute(fork.labels[0]?.title ?? "")));
  expect(html.split("Copy source branch name: ")).toHaveLength(slice.rows.value.length * 2 + 1);
});

/** 2026-12-31T12:00Z: the rows' own "opened" times, 2026-10-30 and older, fall outside 1 to 4 weeks. */
const ACTIVITY_NOW = Date.parse("2026-12-31T12:00:00Z");
const ACTIVITY_READ_MS = 10_000;
const ANNA_BERG: Viewer = { kind: "person", username: "anna", name: "Anna Berg" };
const CHIARA_ROSSI: Viewer = { kind: "person", username: "chiara", name: "Chiara Rossi" };
const DMITRI_VOLKOV: Viewer = { kind: "person", username: "dmitri", name: "Dmitri Volkov" };
const ME: Viewer = { kind: "me", username: "sam" };
const ONE_WEEK = { kind: "weeks", count: 1 } as const;

function memoryStorage(): StorageLike {
  const items = new Map<string, string>();
  return {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => {
      items.set(key, value);
    },
    removeItem: (key) => {
      items.delete(key);
    },
  };
}

/** A window over `storage` at ACTIVITY_NOW: project found, list read. */
async function activityPage(
  storage: StorageLike,
  details: DiscussionDetails = "lazy",
): Promise<void> {
  vi.stubGlobal("navigator", { platform: PLATFORM });
  vi.setSystemTime(ACTIVITY_NOW);
  slice = createMergeRequests({
    source: createFixtureCompareSource(log, "?mr=list", {}),
    screen,
    report: () => undefined,
    storage,
    discussionDetails: () => details,
  });
  registerMergeRequests(slice);
  const finding = slice.findProject();
  slice.show();
  await vi.advanceTimersByTimeAsync(0);
  await finding;
  await vi.advanceTimersByTimeAsync(ACTIVITY_READ_MS);
}

function rowHtml(html: string, value: number): string {
  const start = html.lastIndexOf("<li", html.indexOf(`>!${value}<`));
  return html.slice(start, html.indexOf("</li>", start));
}

/** The shown rows carrying the person's dot, in list order. */
async function dotted(person: Viewer): Promise<number[]> {
  const html = await page();
  const label = `aria-label="${attribute(activityDotLabel(person))}"`;
  return slice.shownRows.value
    .map((row) => row.iid)
    .filter((value) => rowHtml(html, value).includes(label));
}

async function picked(person: Viewer): Promise<void> {
  slice.pickActivityPerson(person);
  await vi.advanceTimersByTimeAsync(ACTIVITY_READ_MS);
}

function entriesOf(value: number): readonly TimelineEntry[] {
  const shown = slice.activity.value;
  if (shown === null) {
    throw new Error("activity is off");
  }
  return timeline(slice.activityEntries.value.get(iid(value)) ?? [], ACTIVITY_NOW, shown.range);
}

function loadingWords(): string {
  const shown = slice.activity.value;
  if (shown?.status.kind !== "loading") {
    throw new Error("the fixture answers after a pause");
  }
  const { answered, asked } = shown.status;
  return activityLoadingText(shown.person, shown.range, answered, asked);
}

test("picking_anna_shows_her_week_on_640_and_636_only", async () => {
  await activityPage(memoryStorage());
  const off = labelledButton(await page(), ACTIVITY_OFF);
  expect(off).toContain('aria-haspopup="menu"');
  expect(off).not.toContain("border-primary");
  expect(await dotted(ANNA_BERG)).toEqual([]);

  await picked(ANNA_BERG);
  const title = activityTitle(ANNA_BERG, ONE_WEEK);
  const on = labelledButton(await page(), title);

  expect(title).toBe("Activity of Anna Berg, last week");
  expect(on).toContain(`data-tooltip="${attribute(title)}"`);
  expect(on).toContain("border-primary");
  expect(on).toContain('aria-busy="false"');
  expect(await dotted(ANNA_BERG)).toEqual([640, 636]);
});

test("the_activity_button_sits_after_review_mode_and_before_clear_filters", async () => {
  await activityPage(memoryStorage(), "full");
  slice.setDraft("ready");
  const html = await page();
  const filters = html.slice(html.indexOf('aria-label="Filters"'));
  const activity = filters.indexOf(`aria-label="${attribute(ACTIVITY_OFF)}"`);
  const review = filters.indexOf(`aria-label="${REVIEW_MODE}"`);

  expect(review).toBeGreaterThan(0);
  expect(activity).toBeGreaterThan(review);
  expect(activity).toBeLessThan(filters.indexOf(">Clear filters<"));
});

test("the_activity_button_spins_while_rows_are_read", async () => {
  await activityPage(memoryStorage());
  slice.pickActivityPerson(ANNA_BERG);
  await vi.advanceTimersByTimeAsync(0);
  const button = labelledButton(await page(), loadingWords());

  expect(button).toContain('aria-busy="true"');
  expect(button).toContain("animate-spin");
});

test("switching_to_two_weeks_adds_633", async () => {
  await activityPage(memoryStorage());
  await picked(ANNA_BERG);
  slice.pickActivityRange({ kind: "weeks", count: 2 });

  expect(await dotted(ANNA_BERG)).toEqual([640, 636, 633]);
});

test("each_person_and_range_shows_the_rows_inside_it", async () => {
  await activityPage(memoryStorage());
  await picked(ME);
  const week = await dotted(ME);
  expect(week).toContain(639);
  expect(week).toContain(640);
  expect(week).not.toContain(638);

  const threeDays = daysRange(3);
  if (threeDays === null) {
    throw new Error("3 days is a range");
  }
  slice.pickActivityRange(threeDays);
  const days = await dotted(ME);
  expect(days).toContain(637);
  expect(days).not.toContain(635);

  slice.pickActivityRange({ kind: "months", count: 3 });
  const months = await dotted(ME);
  expect(months).toContain(630);
  expect(months).not.toContain(629);

  await picked(CHIARA_ROSSI);
  slice.pickActivityRange(ONE_WEEK);
  expect(await dotted(CHIARA_ROSSI)).toEqual([]);
});

test("rows_without_a_dot_keep_an_empty_slot_while_on_and_none_while_off", async () => {
  await activityPage(memoryStorage());
  const slot = '<span class="flex w-4 shrink-0 justify-center">';
  expect(await page()).not.toContain(slot);

  await picked(ANNA_BERG);
  const on = await page();
  const row = rowHtml(on, 640);
  expect(on.split(slot)).toHaveLength(slice.shownRows.value.length + 1);
  expect(row.indexOf(slot)).toBeLessThan(row.indexOf("<img"));

  slice.turnActivityOff();
  const off = await page();
  expect(off).not.toContain(slot);
  expect(await dotted(ANNA_BERG)).toEqual([]);
  labelledButton(off, ACTIVITY_OFF);
});

test("a_failed_row_turns_the_activity_button_to_the_error_colour_naming_it", async () => {
  await activityPage(memoryStorage());
  await picked(DMITRI_VOLKOV);
  const status = slice.activity.value?.status;
  if (status?.kind !== "failed") {
    throw new Error("the fixture fails dmitri's !640");
  }
  const words = activityFailedText(
    DMITRI_VOLKOV,
    ONE_WEEK,
    status.row,
    activityFailureText(status.failure, PLATFORM),
  );
  const button = labelledButton(await page(), words);

  expect(words).toContain("!640 was not read");
  expect(button).toContain(`data-tooltip="${attribute(words)}"`);
  expect(button).toContain("text-problem-error");
  expect(button).not.toContain("animate-spin");
});

test("clear_filters_keeps_the_dots_and_a_reload_restores_the_choice", async () => {
  const storage = memoryStorage();
  await activityPage(storage);
  await picked(ANNA_BERG);
  slice.setSearch("zzz-no-such-title");
  slice.clearAll();
  expect(await dotted(ANNA_BERG)).toEqual([640, 636]);

  await activityPage(storage);
  expect(slice.activity.value?.person).toEqual(ANNA_BERG);
  expect(await dotted(ANNA_BERG)).toEqual([640, 636]);
});

test("the_activity_box_shows_the_header_and_the_timeline_newest_first", async () => {
  await activityPage(memoryStorage());
  await picked(ME);
  const shown = slice.activity.value;
  if (shown === null) {
    throw new Error("activity is on");
  }
  const entries = entriesOf(640);
  boxes.open = true;
  const html = await renderToString(
    createSSRApp({
      render: () => h(MergeRequestActivityDot, { entries, shown, now: ACTIVITY_NOW }),
    }),
  );
  const header = html.slice(html.indexOf("<header"), html.indexOf("</header>"));
  const places = entries.map((entry) => html.indexOf(attribute(activityWords(entry.what))));
  const first = entries[0];
  if (first === undefined) {
    throw new Error("sam has entries on !640");
  }

  expect(header).toContain("Sam Weller");
  expect(header).toContain("last week");
  expect(html).toContain('role="dialog"');
  expect(entries.length).toBeGreaterThan(10);
  expect(entries.map((entry) => entry.at)).toEqual(
    entries.map((entry) => entry.at).toSorted((a, b) => b - a),
  );
  expect(places.every((place, index) => place > (places[index - 1] ?? 0))).toBe(true);
  expect(html).toContain("Added 12 commits");
  expect(html).toContain("and 2 more");
  expect(html).toContain("Could the snooze keep its time?\nIt resets on reload.");
  expect(html).toContain(`data-tooltip="${dateTimeText(first.at)}"`);
  expect(html).toContain(`>${agoText(first.at, ACTIVITY_NOW)}<`);
});

async function entryHtml(entry: TimelineEntry): Promise<string> {
  return renderToString(
    createSSRApp({ render: () => h(MergeRequestActivityEntry, { entry, now: ACTIVITY_NOW }) }),
  );
}

test("an_activity_comment_or_resolve_with_a_page_is_a_button_and_other_entries_are_text", async () => {
  await activityPage(memoryStorage());
  await picked(ME);
  const entries = entriesOf(640);
  const pageless = entries.find((entry) => entry.what.kind === "approved");
  const paged = entries.filter(
    (entry) =>
      (entry.what.kind === "comment" || entry.what.kind === "resolved") && entry.what.page !== null,
  );
  if (pageless === undefined || paged.length !== 3) {
    throw new Error("sam commented twice, resolved and approved on !640");
  }
  const shown = await Promise.all(
    paged.map(async (entry) => {
      const html = await entryHtml(entry);
      const words = html.indexOf(attribute(activityWords(entry.what)));
      return html.lastIndexOf("<button", words) > html.lastIndexOf("</button>", words);
    }),
  );

  expect(shown).toEqual([true, true, true]);
  expect(await entryHtml(pageless)).not.toContain("<button");
});
