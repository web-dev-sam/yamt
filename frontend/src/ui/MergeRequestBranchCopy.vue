<script setup lang="ts">
import Check from "~icons/lucide/check";
import Copy from "~icons/lucide/copy";

import { useBranchCopy } from "./mergeRequestBranchCopy";
import { vTooltip } from "./tooltip";

const props = defineProps<{ branch: string }>();

const { outcome, title, copy } = useBranchCopy(() => props.branch);
</script>

<template>
  <button
    v-tooltip="title"
    type="button"
    data-row-control
    :aria-label="title"
    class="shrink-0 cursor-pointer rounded p-1 hover:bg-hover"
    :class="{ 'text-problem-error': outcome === 'failed' }"
    @click.stop="copy"
  >
    <Check v-if="outcome === 'copied'" class="size-4" aria-hidden="true" />
    <Copy v-else class="size-4" aria-hidden="true" />
  </button>
</template>
