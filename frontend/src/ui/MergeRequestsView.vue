<script setup lang="ts">
import { useEventListener, useIntervalFn, useNow } from "@vueuse/core";
import { computed, onMounted, onUnmounted, useTemplateRef, watch } from "vue";
import ArrowLeft from "~icons/lucide/arrow-left";
import MessagesSquare from "~icons/lucide/messages-square";
import RefreshCw from "~icons/lucide/refresh-cw";
import X from "~icons/lucide/x";

import { filterLabel, type ListFilter, type ReviewFor } from "../mergeRequests";
import { RETRY } from "./aiText";
import ChoiceButtons from "./ChoiceButtons.vue";
import { returnFocus } from "./focusReturn";
import MergeRequestActivityMenu from "./MergeRequestActivityMenu.vue";
import MergeRequestDescription from "./MergeRequestDescription.vue";
import MergeRequestFilter from "./MergeRequestFilter.vue";
import MergeRequestPersonView from "./MergeRequestPersonView.vue";
import MergeRequestReviewMode from "./MergeRequestReviewMode.vue";
import MergeRequestRow from "./MergeRequestRow.vue";
import type { RerequestAsk } from "./mergeRequests";
import MergeRequestSearch from "./MergeRequestSearch.vue";
import { useMergeRequests } from "./mergeRequestsStore";
import {
  CLEAR_FILTERS,
  DRAFT_LABEL,
  DRAFT_OPTIONS,
  FILTERS_LABEL,
  LIST_LABEL,
  LOADING_TEXT,
  NONE_TEXT,
  PAGE_TITLE,
  PERSON_VIEW,
  PERSON_VIEW_TIP,
  REFRESH,
} from "./mergeRequestsText";
import MergeRequestToasts from "./MergeRequestToasts.vue";
import { DISMISS_LABEL } from "./searchText";
import { BACK } from "./serverText";
import { vTooltip } from "./tooltip";
import { useHoverMenu } from "./useHoverMenu";
import { useListAge } from "./useListAge";

type FilterBar = InstanceType<typeof MergeRequestFilter>;
type Picker = InstanceType<typeof MergeRequestReviewMode>;
type ActivityPicker = InstanceType<typeof MergeRequestActivityMenu>;
type MenuFor = ListFilter | "review" | "activity";

const props = defineProps<{ asking: boolean }>();

const MINUTE_MS = 60_000;
const LIST_FILTERS: readonly ListFilter[] = ["assignee", "reviewer", "label"];
const NO_ASKS: ReadonlyMap<string, RerequestAsk> = new Map();

const requests = useMergeRequests();
const {
  rows,
  search,
  listing,
  listedAt,
  failure,
  filters,
  shownRows,
  choices,
  summary,
  openings,
  pageProblem,
  actions,
  localMerge,
  dueDates,
  rerequests,
  discussionDetails,
  viewer,
  reviewSort,
  description,
  personView,
  clearable,
  toasts,
  project,
  activity,
  activityPeople,
} = requests;
const back = useTemplateRef<HTMLButtonElement>("back");
const list = useTemplateRef<HTMLUListElement>("list");
const discussionsButton = useTemplateRef<HTMLButtonElement>("discussionsButton");
const bars = useTemplateRef<FilterBar[]>("bars");
const picker = useTemplateRef<Picker>("picker");
const activityPicker = useTemplateRef<ActivityPicker>("activityPicker");
let listScrollTop = 0;
const { openFor, above, pointerEntered, pointerLeft, openerClicked, menuKey, dismiss, close } =
  useHoverMenu<MenuFor>({
    menu: () =>
      bars.value?.find((bar) => bar.menu !== null)?.menu ??
      picker.value?.menu ??
      activityPicker.value?.menu ??
      null,
    opener: (which) => partOf(which)?.opener ?? null,
  });
const focusedBefore = document.activeElement;
const now = useNow({ scheduler: (tick) => useIntervalFn(tick, MINUTE_MS) });
const age = useListAge(listedAt);
useEventListener(window, "keydown", escapePressed);
useEventListener(window, "focus", windowFocused);

const loading = computed(() => listing.value.kind === "loading");
const waiting = computed(() => loading.value && rows.value.length === 0);
const empty = computed(
  () => listing.value.kind === "done" && failure.value === null && rows.value.length === 0,
);
const nowMs = computed(() => now.value.getTime());
const viewShown = computed(() => personView.value !== null);

watch(viewShown, listShownAgain, { flush: "post" });

onMounted(() => {
  back.value?.focus();
});
onUnmounted(requests.closeDescription);

async function goBack(): Promise<void> {
  requests.close();
  await returnFocus(focusedBefore);
}

function escapePressed(event: KeyboardEvent): void {
  if (event.key !== "Escape" || event.defaultPrevented || props.asking || openFor.value === null) {
    return;
  }
  event.preventDefault();
  void dismiss();
}

function windowFocused(): void {
  void requests.checkLocalMerge();
}

function barOf(filter: ListFilter): FilterBar | undefined {
  return bars.value?.find((bar) => bar.$props.filter === filter);
}

function partOf(which: MenuFor): FilterBar | Picker | ActivityPicker | null | undefined {
  switch (which) {
    case "review":
      return picker.value;
    case "activity":
      return activityPicker.value;
    default:
      return barOf(which);
  }
}

async function openerClick(which: MenuFor): Promise<void> {
  await openerClicked(which);
  partOf(which)?.narrowBox?.focus();
}

async function pick(value: ReviewFor): Promise<void> {
  requests.review(value);
  await close();
}

function discussionsPressed(): void {
  if (viewShown.value) {
    requests.leavePersonView();
    return;
  }
  listScrollTop = list.value?.scrollTop ?? 0;
  requests.openPersonView();
}

function listShownAgain(shown: boolean): void {
  if (shown) {
    return;
  }
  if (list.value !== null) {
    list.value.scrollTop = listScrollTop;
  }
  discussionsButton.value?.focus();
}
</script>

<template>
  <section
    :aria-label="PAGE_TITLE"
    class="col-start-1 row-start-1 flex min-h-0 min-w-0 flex-col island bg-panel"
  >
    <header class="flex shrink-0 items-center gap-3 border-b border-separator px-3 py-2">
      <button
        ref="back"
        type="button"
        class="flex items-center gap-1.5 rounded border border-control-border px-3.5 py-1 hover:bg-hover"
        @click="goBack"
      >
        <ArrowLeft class="size-4" aria-hidden="true" />
        {{ BACK }}
      </button>
      <h2 class="font-semibold">{{ PAGE_TITLE }}</h2>
      <span v-tooltip="PERSON_VIEW_TIP" class="flex">
        <button
          ref="discussionsButton"
          type="button"
          :aria-pressed="viewShown"
          :disabled="shownRows.length === 0 && !viewShown"
          class="flex items-center gap-1.5 rounded border border-control-border py-1 pr-2.5 pl-2 hover:bg-hover disabled:pointer-events-none disabled:text-fg-muted aria-pressed:border-primary"
          @click="discussionsPressed"
        >
          <MessagesSquare class="size-4" aria-hidden="true" />
          {{ PERSON_VIEW }}
        </button>
      </span>
      <div class="ml-auto flex items-center gap-3">
        <span v-if="age !== null" v-tooltip="age.title" class="text-fg-muted">{{ age.text }}</span>
        <button
          type="button"
          data-refreshes-list
          :disabled="loading"
          class="flex items-center gap-1.5 rounded border border-control-border px-3.5 py-1 hover:bg-hover disabled:text-fg-muted disabled:hover:bg-transparent"
          @click="requests.refresh"
        >
          <RefreshCw class="size-4" :class="{ 'animate-spin': loading }" aria-hidden="true" />
          {{ REFRESH }}
        </button>
      </div>
    </header>
    <div
      role="group"
      :aria-label="FILTERS_LABEL"
      class="flex shrink-0 flex-wrap items-center gap-2 border-b border-separator px-3 py-2"
    >
      <MergeRequestSearch :text="search" @change="requests.setSearch" />
      <MergeRequestFilter
        v-for="filter in LIST_FILTERS"
        ref="bars"
        :key="filter"
        :filter="filter"
        :label="filterLabel(filter, filters)"
        :set="filters[filter].length > 0"
        :choices="choices[filter]"
        :open="openFor === filter"
        :above="above"
        @click="(value, shift) => requests.click(filter, value, shift)"
        @clear="requests.clear(filter)"
        @opener-click="openerClick(filter)"
        @pointer-enter="pointerEntered(filter)"
        @pointer-leave="pointerLeft"
        @menu-key="menuKey"
      />
      <MergeRequestReviewMode
        v-if="discussionDetails === 'full'"
        ref="picker"
        :choices="choices.review"
        :sort="reviewSort"
        :viewer="viewer"
        :open="openFor === 'review'"
        :above="above"
        @pick="pick"
        @opener-click="openerClick('review')"
        @pointer-enter="pointerEntered('review')"
        @pointer-leave="pointerLeft"
        @menu-key="menuKey"
      />
      <MergeRequestActivityMenu
        v-if="project.kind === 'found'"
        ref="activityPicker"
        :lines="activityPeople"
        :shown="activity"
        :open="openFor === 'activity'"
        :above="above"
        @pick-person="requests.pickActivityPerson"
        @pick-range="requests.pickActivityRange"
        @off="requests.turnActivityOff"
        @opener-click="openerClick('activity')"
        @pointer-enter="pointerEntered('activity')"
        @pointer-leave="pointerLeft"
        @menu-key="menuKey"
      />
      <button
        v-if="clearable"
        type="button"
        class="rounded px-2 py-1 text-primary hover:bg-hover"
        @click="requests.clearAll"
      >
        {{ CLEAR_FILTERS }}
      </button>
      <ChoiceButtons
        role="group"
        :aria-label="DRAFT_LABEL"
        :options="DRAFT_OPTIONS"
        :pressed="filters.draft"
        class="ml-auto"
        @pick="requests.setDraft"
      />
    </div>
    <p
      v-if="pageProblem !== null"
      role="alert"
      class="flex shrink-0 items-center gap-2 border-b border-separator px-3 py-1.5 text-problem-error"
    >
      {{ pageProblem }}
      <button
        type="button"
        :aria-label="DISMISS_LABEL"
        class="ml-auto rounded p-1 text-fg hover:bg-hover"
        @click="requests.dismissPageProblem"
      >
        <X class="size-4" aria-hidden="true" />
      </button>
    </p>
    <p
      v-if="failure !== null"
      role="alert"
      class="flex shrink-0 items-center gap-3 border-b border-separator px-3 py-2"
    >
      {{ failure }}
      <button
        type="button"
        data-refreshes-list
        :disabled="loading"
        class="shrink-0 rounded border border-control-border px-3.5 py-1 hover:bg-hover disabled:text-fg-muted"
        @click="requests.refresh"
      >
        {{ RETRY }}
      </button>
    </p>
    <p v-if="waiting" class="px-3 py-2 text-fg-muted">{{ LOADING_TEXT }}</p>
    <p v-else-if="empty" class="px-3 py-2 text-fg-muted">{{ NONE_TEXT }}</p>
    <MergeRequestPersonView v-else-if="viewShown" :now="nowMs" :asking="asking" />
    <template v-else-if="rows.length > 0">
      <p class="shrink-0 px-3 pt-2 pb-1 text-fg-muted" aria-live="polite">{{ summary }}</p>
      <ul
        ref="list"
        :aria-label="LIST_LABEL"
        :aria-busy="loading"
        class="min-h-0 flex-1 overflow-y-auto rounded-b-island opaque-scroller"
      >
        <MergeRequestRow
          v-for="row in shownRows"
          :key="row.iid"
          :row="row"
          :now="nowMs"
          :opening="openings.get(row.iid) ?? null"
          :local-merge="localMerge"
          :acting="actions.get(row.iid) ?? null"
          :due="dueDates.get(row.iid) ?? null"
          :asks="rerequests.get(row.iid) ?? NO_ASKS"
          :asking="asking"
          @open="requests.openChanges"
          @open-page="requests.openPage"
          @resolve="requests.resolve"
          @continue-merge="requests.continueMerge"
          @set-due="requests.setDueDate"
          @rerequest-review="requests.rerequestReview"
          @people-box-closed="requests.dismissRerequestRefusals"
        />
      </ul>
    </template>
    <MergeRequestDescription
      v-if="description !== null"
      :key="description.row.iid"
      :shown="description"
      :asking="asking"
    />
    <MergeRequestToasts :toasts="toasts" @dismiss="requests.dismissToast" />
  </section>
</template>
