<script setup lang="ts">
import { computed, shallowRef, useTemplateRef, watch } from "vue";
import Activity from "~icons/lucide/activity";
import Check from "~icons/lucide/check";
import LoaderCircle from "~icons/lucide/loader-circle";

import type { Person } from "../ipc";
import {
  ACTIVITY_RANGES,
  daysRange,
  MAX_DAYS,
  sameRange,
  viewerKey,
  type ActivityRange,
  type PersonLine,
  type Viewer,
} from "../mergeRequests";
import type { ActivityShown } from "./mergeRequestActivity";
import {
  ACTIVITY_OFF,
  ACTIVITY_PERSON,
  ACTIVITY_RANGE,
  activityFailedText,
  activityFailureText,
  activityLoadingText,
  activityTitle,
  DAYS_WORD,
  LAST_WORD,
  OFF_WORD,
  rangeLabel,
} from "./mergeRequestActivityText";
import MergeRequestMenu from "./MergeRequestMenu.vue";
import MergeRequestPicture from "./MergeRequestPicture.vue";
import { PEOPLE } from "./mergeRequestsText";
import { vTooltip } from "./tooltip";

const props = defineProps<{
  lines: readonly PersonLine<Person>[];
  shown: ActivityShown | null;
  open: boolean;
  above: boolean;
}>();
const emit = defineEmits<{
  pickPerson: [person: Viewer];
  pickRange: [range: ActivityRange];
  off: [];
  openerClick: [];
  pointerEnter: [];
  pointerLeave: [];
  menuKey: [event: KeyboardEvent];
}>();

const FIRST_DAYS = 10;
const FIELD_KEYS: Readonly<Record<string, true>> = {
  ArrowUp: true,
  ArrowDown: true,
  Home: true,
  End: true,
};
const DIGIT = /^\d$/u;

const opener = useTemplateRef<HTMLButtonElement>("opener");
const box = useTemplateRef("box");
const field = useTemplateRef<HTMLInputElement>("field");
const typed = shallowRef<number>(FIRST_DAYS);

const menu = computed(() => box.value?.menu ?? null);
const narrowBox = computed(() => box.value?.narrowBox ?? null);
const text = computed(() => {
  const { shown } = props;
  if (shown === null) {
    return ACTIVITY_OFF;
  }
  const { person, range, status } = shown;
  switch (status.kind) {
    case "done":
      return activityTitle(person, range);
    case "loading":
      return activityLoadingText(person, range, status.answered, status.asked);
    case "failed":
      return activityFailedText(
        person,
        range,
        status.row,
        activityFailureText(status.failure, navigator.platform),
      );
    default: {
      const _exhaustive: never = status;
      return _exhaustive;
    }
  }
});
const waiting = computed(() => props.shown?.status.kind === "loading");
const failed = computed(() => props.shown?.status.kind === "failed");
const off = computed(() => props.shown === null);
const typedRange = computed(() => daysRange(typed.value));
const daysChosen = computed(() => props.shown?.range.kind === "days");

watch(
  () => props.open,
  (open) => {
    if (open) {
      const range = props.shown?.range;
      typed.value = range?.kind === "days" ? range.count : FIRST_DAYS;
    }
  },
);
defineExpose({ opener, menu, narrowBox });

function chosen(range: ActivityRange): boolean {
  return props.shown !== null && sameRange(props.shown.range, range);
}

function pickDays(): void {
  if (typedRange.value !== null) {
    emit("pickRange", typedRange.value);
  }
}

function fieldTyped(): void {
  if (field.value !== null) {
    typed.value = field.value.valueAsNumber;
  }
}

function selectField(): void {
  field.value?.focus();
  field.value?.select();
}

function daysItemKey(event: KeyboardEvent): void {
  if (event.target !== event.currentTarget) {
    return;
  }
  if (event.key === "Enter") {
    pickDays();
  } else if (event.key === "ArrowRight") {
    event.preventDefault();
    selectField();
  } else if (DIGIT.test(event.key)) {
    selectField();
  }
}

function fieldKey(event: KeyboardEvent): void {
  if (FIELD_KEYS[event.key] === true) {
    event.stopPropagation();
  } else if (event.key === "Enter") {
    event.preventDefault();
    pickDays();
  }
}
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
      class="flex items-center rounded border border-control-border px-2 py-1 hover:bg-hover aria-expanded:bg-row-selected"
      :class="{ 'border-primary': shown !== null }"
      @click="emit('openerClick')"
    >
      <LoaderCircle v-if="waiting" class="size-4 animate-spin" aria-hidden="true" />
      <Activity
        v-else
        class="size-4"
        :class="{ 'text-problem-error': failed }"
        aria-hidden="true"
      />
    </button>
    <MergeRequestMenu
      ref="box"
      :choices="lines"
      :name="PEOPLE"
      :open="open"
      :above="above"
      @menu-key="emit('menuKey', $event)"
    >
      <template #default="{ shown: people }">
        <div role="menu" :aria-label="ACTIVITY_OFF" class="min-h-0 overflow-y-auto">
          <p class="px-2 pt-1 pb-0.5 text-fg-muted" aria-hidden="true">{{ ACTIVITY_PERSON }}</p>
          <ul role="group" :aria-label="ACTIVITY_PERSON">
            <li v-for="line in people" :key="viewerKey(line.value)" role="none">
              <button
                type="button"
                role="menuitemradio"
                :aria-checked="shown !== null && line.chosen"
                class="flex w-full items-center gap-2 rounded py-1 pr-2 pl-1.5 text-left whitespace-nowrap outline-none hover:bg-hover focus:bg-row-selected"
                @click="emit('pickPerson', line.value)"
              >
                <Check
                  v-if="shown !== null && line.chosen"
                  class="size-4 shrink-0"
                  aria-hidden="true"
                />
                <span v-else class="size-4 shrink-0" aria-hidden="true" />
                <MergeRequestPicture :person="line.person" size="box" aria-hidden="true" />
                <span class="truncate">{{ line.label }}</span>
              </button>
            </li>
          </ul>
          <p class="mt-1 px-2 pt-1 pb-0.5 text-fg-muted" aria-hidden="true">{{ ACTIVITY_RANGE }}</p>
          <ul role="group" :aria-label="ACTIVITY_RANGE">
            <li v-for="range in ACTIVITY_RANGES" :key="rangeLabel(range)" role="none">
              <button
                type="button"
                role="menuitemradio"
                :aria-checked="chosen(range)"
                :aria-disabled="off"
                class="flex w-full items-center gap-2 rounded py-1 pr-2 pl-1.5 text-left whitespace-nowrap outline-none hover:bg-hover focus:bg-row-selected aria-disabled:text-fg-muted aria-disabled:hover:bg-transparent"
                @click="emit('pickRange', range)"
              >
                <Check v-if="chosen(range)" class="size-4 shrink-0" aria-hidden="true" />
                <span v-else class="size-4 shrink-0" aria-hidden="true" />
                {{ rangeLabel(range) }}
              </button>
            </li>
            <li role="none">
              <div
                role="menuitemradio"
                tabindex="-1"
                :aria-checked="daysChosen"
                :aria-disabled="off"
                class="flex w-full cursor-default items-center gap-2 rounded py-1 pr-2 pl-1.5 whitespace-nowrap outline-none hover:bg-hover focus:bg-row-selected aria-disabled:text-fg-muted aria-disabled:hover:bg-transparent"
                @click="pickDays"
                @keydown="daysItemKey"
              >
                <Check v-if="daysChosen" class="size-4 shrink-0" aria-hidden="true" />
                <span v-else class="size-4 shrink-0" aria-hidden="true" />
                {{ LAST_WORD }}
                <input
                  ref="field"
                  :value="typed"
                  type="number"
                  min="1"
                  :max="MAX_DAYS"
                  :disabled="off"
                  :aria-label="DAYS_WORD"
                  :aria-invalid="typedRange === null"
                  class="w-16 rounded border border-control-border bg-panel px-1.5 py-0.5 outline-none focus:border-primary disabled:text-fg-muted aria-invalid:border-problem-error"
                  @click.stop
                  @input="fieldTyped"
                  @keydown="fieldKey"
                />
                {{ DAYS_WORD }}
              </div>
            </li>
          </ul>
          <template v-if="shown !== null">
            <div class="my-1 border-t border-separator" role="separator" />
            <button
              type="button"
              role="menuitem"
              class="flex w-full items-center gap-2 rounded py-1 pr-2 pl-1.5 text-left whitespace-nowrap outline-none hover:bg-hover focus:bg-row-selected"
              @click="emit('off')"
            >
              <span class="size-4 shrink-0" aria-hidden="true" />
              {{ OFF_WORD }}
            </button>
          </template>
        </div>
      </template>
    </MergeRequestMenu>
  </div>
</template>
