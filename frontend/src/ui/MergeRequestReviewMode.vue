<script setup lang="ts">
import { computed, useTemplateRef } from "vue";
import Check from "~icons/lucide/check";
import LoaderCircle from "~icons/lucide/loader-circle";
import UserRoundSearch from "~icons/lucide/user-round-search";

import {
  filterName,
  reviewFailedText,
  reviewSortedText,
  viewerKey,
  type Choice,
  type ReviewFor,
  type Viewer,
} from "../mergeRequests";
import MergeRequestMenu from "./MergeRequestMenu.vue";
import type { ReviewSort } from "./mergeRequestsShown";
import { discussionsFailedText, REVIEW_MODE } from "./mergeRequestsText";
import { vTooltip } from "./tooltip";

const props = defineProps<{
  choices: readonly Choice<ReviewFor>[];
  sort: ReviewSort | null;
  viewer: Viewer;
  open: boolean;
  above: boolean;
}>();
const emit = defineEmits<{
  pick: [value: ReviewFor];
  openerClick: [];
  pointerEnter: [];
  pointerLeave: [];
  menuKey: [event: KeyboardEvent];
}>();

const REVIEWER = filterName("reviewer");

const opener = useTemplateRef<HTMLButtonElement>("opener");
const box = useTemplateRef("box");

const menu = computed(() => box.value?.menu ?? null);
const narrowBox = computed(() => box.value?.narrowBox ?? null);
const text = computed(() => {
  const { sort, viewer } = props;
  if (sort === null) {
    return REVIEW_MODE;
  }
  switch (sort.kind) {
    case "sorted":
      return reviewSortedText(viewer, sort.loading);
    case "failed":
      return reviewFailedText(
        viewer,
        sort.iid,
        discussionsFailedText(sort.failure, navigator.platform),
      );
    default: {
      const _exhaustive: never = sort;
      return _exhaustive;
    }
  }
});
const failed = computed(() => props.sort?.kind === "failed");
const waiting = computed(() => props.sort?.kind === "sorted" && props.sort.loading > 0);
defineExpose({ opener, menu, narrowBox });
</script>

<template>
  <div
    class="relative flex items-center"
    @pointerenter="emit('pointerEnter')"
    @pointerleave="emit('pointerLeave')"
  >
    <button
      ref="opener"
      v-tooltip="text"
      type="button"
      aria-haspopup="menu"
      :aria-expanded="open"
      :aria-busy="waiting"
      :aria-label="text"
      class="flex items-center gap-1.5 rounded border border-control-border py-1 pr-2 pl-2.5 hover:bg-hover aria-expanded:bg-row-selected"
      :class="{ 'border-primary': sort !== null }"
      @click="emit('openerClick')"
    >
      <LoaderCircle v-if="waiting" class="size-4 animate-spin" aria-hidden="true" />
      <UserRoundSearch
        v-else
        class="size-4"
        :class="{ 'text-problem-error': failed }"
        aria-hidden="true"
      />
    </button>
    <MergeRequestMenu
      ref="box"
      :choices="choices"
      :name="REVIEWER"
      :open="open"
      :above="above"
      @menu-key="emit('menuKey', $event)"
    >
      <template #default="{ shown }">
        <ul role="menu" :aria-label="REVIEW_MODE" class="min-h-0 overflow-y-auto">
          <li v-for="choice in shown" :key="viewerKey(choice.value)" role="none">
            <button
              type="button"
              role="menuitemradio"
              :aria-checked="choice.state === 'included'"
              class="flex w-full items-center gap-2 rounded py-1 pr-2 pl-1.5 text-left whitespace-nowrap outline-none hover:bg-hover focus:bg-row-selected"
              @click="emit('pick', choice.value)"
            >
              <Check
                v-if="choice.state === 'included'"
                class="size-4 shrink-0"
                aria-hidden="true"
              />
              <span v-else class="size-4 shrink-0" aria-hidden="true" />
              <span class="truncate">{{ choice.label }}</span>
              <span class="ml-auto pl-3 text-fg-muted">{{ choice.count }}</span>
            </button>
          </li>
        </ul>
      </template>
    </MergeRequestMenu>
  </div>
</template>
