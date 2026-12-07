<script setup lang="ts">
import X from "~icons/lucide/x";

import { mergeRequestReference } from "./mergeRequestsText";
import type { Toast } from "./mergeRequestToasts";
import { DISMISS_LABEL } from "./searchText";

defineProps<{ toasts: readonly Toast[] }>();
const emit = defineEmits<{ dismiss: [id: number] }>();
</script>

<template>
  <ol
    v-if="toasts.length > 0"
    class="pointer-events-none fixed right-3 bottom-3 z-30 flex w-[min(28rem,calc(100vw-1.5rem))] flex-col gap-2"
  >
    <li
      v-for="toast in toasts"
      :key="toast.id"
      :role="toast.refused ? 'alert' : 'status'"
      class="pointer-events-auto flex flex-col gap-1 rounded-md border bg-panel-inline py-2 pr-2 pl-3 text-fg shadow-lg"
      :class="toast.refused ? 'border-problem-border' : 'border-control-border'"
    >
      <div class="flex items-center gap-2">
        <span class="shrink-0 text-fg-muted">{{ mergeRequestReference(toast.iid) }}</span>
        <span class="min-w-0 flex-1 truncate font-semibold">{{ toast.title }}</span>
        <button
          type="button"
          :aria-label="DISMISS_LABEL"
          class="shrink-0 rounded p-1 hover:bg-hover"
          @click="emit('dismiss', toast.id)"
        >
          <X class="size-4" aria-hidden="true" />
        </button>
      </div>
      <p class="pr-1 break-words" :class="{ 'text-problem-error': toast.refused }">
        {{ toast.text }}
      </p>
    </li>
  </ol>
</template>
