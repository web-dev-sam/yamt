<script setup lang="ts">
import Check from "~icons/lucide/check";
import Copy from "~icons/lucide/copy";

import { vTooltip } from "./tooltip";
import { useBranchCopy } from "./useBranchCopy";

const props = defineProps<{ branch: string }>();

const { copying, title, copy } = useBranchCopy(() => props.branch);
</script>

<template>
  <button
    v-tooltip="title"
    type="button"
    data-row-control
    :aria-label="title"
    class="shrink-0 cursor-pointer rounded p-1 hover:bg-hover"
    :class="{ 'text-problem-error': copying === 'failed' }"
    @click.stop="copy"
  >
    <Check v-if="copying === 'copied'" class="size-4" aria-hidden="true" />
    <Copy v-else class="size-4" aria-hidden="true" />
  </button>
</template>
