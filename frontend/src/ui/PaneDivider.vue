<script setup lang="ts">
import type { Side } from "../ipc";
import ResizeDots from "./ResizeDots.vue";
import type { ColumnDragBinding } from "./useColumnDrag";

type Boundary = Side | "columns";

defineProps<{ boundary: Boundary; handle: ColumnDragBinding }>();

const LABEL: Readonly<Record<Boundary, string>> = {
  local: "Local and Result widths",
  remote: "Result and Remote widths",
  columns: "Left and Right widths",
};
</script>

<template>
  <div
    role="separator"
    aria-orientation="vertical"
    :aria-label="LABEL[boundary]"
    class="flex cursor-col-resize items-center justify-center"
    v-on="handle.listeners"
  >
    <ResizeDots :state="handle.dots.value" />
  </div>
</template>
