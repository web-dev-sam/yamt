<script setup lang="ts">
import { computed, useTemplateRef } from "vue";

import type { ActivityShown, TimelineEntry } from "./mergeRequestActivity";
import MergeRequestActivityEntry from "./MergeRequestActivityEntry.vue";
import { activityDotLabel, activityName, rangeText } from "./mergeRequestActivityText";
import MergeRequestPicture from "./MergeRequestPicture.vue";
import { useHoverBox } from "./useHoverBox";

const props = defineProps<{
  entries: readonly TimelineEntry[];
  shown: ActivityShown;
  now: number;
}>();

const area = useTemplateRef<HTMLSpanElement>("area");
const opener = useTemplateRef<HTMLButtonElement>("opener");
const box = useTemplateRef<HTMLDivElement>("box");
const { open, placement, on } = useHoverBox({
  area: () => area.value,
  opener: () => opener.value,
  box,
});

const label = computed(() => activityDotLabel(props.shown.person));
const picture = computed(() => props.shown.line?.person ?? null);
const name = computed(() => activityName(props.shown.person, picture.value));
const range = computed(() => rangeText(props.shown.range));
</script>

<template>
  <span
    ref="area"
    data-row-control
    class="flex cursor-default"
    @click.stop
    @pointerenter="on.pointerenter"
    @pointerleave="on.pointerleave"
    @focusin="on.focusin"
    @focusout="on.focusout"
    @keydown="on.keydown"
  >
    <button
      ref="opener"
      type="button"
      data-row-control
      aria-haspopup="dialog"
      :aria-expanded="open"
      :aria-label="label"
      class="flex cursor-pointer rounded"
      @click.stop
    >
      <span class="relative flex size-4 items-center justify-center">
        <span class="absolute inset-0 rounded-full bg-activity/30" />
        <span class="size-2 rounded-full bg-activity" />
      </span>
    </button>
    <div
      v-if="open"
      ref="box"
      role="dialog"
      :aria-label="label"
      tabindex="-1"
      class="fixed z-10 flex max-h-[60vh] w-max max-w-[30rem] min-w-72 flex-col rounded-md border border-control-border bg-panel-inline p-1 text-fg shadow-lg outline-none"
      :style="placement"
    >
      <header class="flex shrink-0 items-center gap-2 border-b border-separator px-2 pt-1 pb-1.5">
        <MergeRequestPicture :person="picture" size="box" aria-hidden="true" />
        <span class="truncate font-semibold">{{ name }}</span>
        <span class="ml-auto shrink-0 pl-3 text-fg-muted">{{ range }}</span>
      </header>
      <ul class="min-h-0 overflow-y-auto py-1">
        <MergeRequestActivityEntry
          v-for="(entry, index) in entries"
          :key="index"
          :entry="entry"
          :now="now"
        />
      </ul>
    </div>
  </span>
</template>
