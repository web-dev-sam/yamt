<script setup lang="ts">
import { computed, shallowRef, useTemplateRef, watch } from "vue";
import EllipsisVertical from "~icons/lucide/ellipsis-vertical";

import { log } from "../ipc";
import { copyOrSelect } from "./copyOrSelect";
import {
  ALL_REVIEWED_TITLE,
  COPY_FAILED_WORD,
  COPY_UNREVIEWED_LABEL,
  FILES_MENU_LABEL,
} from "./rangeText";
import { useDropdownMenu } from "./useDropdownMenu";

const props = defineProps<{ paths: readonly string[] }>();

const opener = useTemplateRef<HTMLButtonElement>("opener");
const menu = useTemplateRef<HTMLUListElement>("menu");
const { openFor, above, toggle, close, menuKey } = useDropdownMenu<"files">({
  menu: () => menu.value,
  opener: () => opener.value,
});
const failed = shallowRef(false);

const nothingLeft = computed(() => props.paths.length === 0);

watch(openFor, (now) => {
  if (now === null) {
    failed.value = false;
  }
});

async function copyUnreviewed(): Promise<void> {
  if (nothingLeft.value) {
    return;
  }
  if (await copyOrSelect(props.paths.join("\n"), null)) {
    await close();
    return;
  }
  failed.value = true;
  log.warn("range.copy_unreviewed_failed", { paths: props.paths.length });
}
</script>

<template>
  <div class="relative flex">
    <button
      ref="opener"
      type="button"
      :title="FILES_MENU_LABEL"
      :aria-label="FILES_MENU_LABEL"
      aria-haspopup="menu"
      :aria-expanded="openFor !== null"
      class="rounded p-1.5 hover:bg-hover aria-expanded:bg-row-selected"
      @mousedown.prevent
      @click="toggle('files')"
    >
      <EllipsisVertical class="size-4" aria-hidden="true" />
    </button>
    <ul
      v-if="openFor !== null"
      ref="menu"
      role="menu"
      :aria-label="FILES_MENU_LABEL"
      class="absolute right-0 z-10 w-max rounded border border-control-border bg-panel py-1"
      :class="above ? 'bottom-full' : 'top-full'"
      @keydown="menuKey"
    >
      <li role="none">
        <button
          type="button"
          role="menuitem"
          :aria-disabled="nothingLeft"
          :title="nothingLeft ? ALL_REVIEWED_TITLE : undefined"
          class="flex w-full px-3 py-1 text-left whitespace-nowrap outline-none hover:bg-hover focus:bg-row-selected aria-disabled:text-fg-muted aria-disabled:hover:bg-transparent"
          @click="copyUnreviewed"
        >
          {{ failed ? COPY_FAILED_WORD : COPY_UNREVIEWED_LABEL }}
        </button>
      </li>
    </ul>
  </div>
</template>
