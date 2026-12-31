<script setup lang="ts">
import { computed, type Component } from "vue";
import BadgeCheck from "~icons/lucide/badge-check";
import CircleCheck from "~icons/lucide/circle-check";
import CircleX from "~icons/lucide/circle-x";
import FilePenLine from "~icons/lucide/file-pen-line";
import FileText from "~icons/lucide/file-text";
import GitCommitHorizontal from "~icons/lucide/git-commit-horizontal";
import GitPullRequest from "~icons/lucide/git-pull-request";
import MessageSquare from "~icons/lucide/message-square";
import MessageSquareReply from "~icons/lucide/message-square-reply";
import Pencil from "~icons/lucide/pencil";
import Tag from "~icons/lucide/tag";
import ThumbsDown from "~icons/lucide/thumbs-down";
import ThumbsUp from "~icons/lucide/thumbs-up";
import UserRoundPlus from "~icons/lucide/user-round-plus";
import UsersRound from "~icons/lucide/users-round";

import { agoText, dateTimeText, noteExcerpt } from "../mergeRequests";
import type { TimelineEntry } from "./mergeRequestActivity";
import { activityWords, moreCommitsText } from "./mergeRequestActivityText";
import { useMergeRequests } from "./mergeRequestsStore";
import { vTooltip } from "./tooltip";

const props = defineProps<{ entry: TimelineEntry; now: number }>();

const ICONS: Readonly<Record<TimelineEntry["what"]["kind"], Component>> = {
  opened: GitPullRequest,
  commits: GitCommitHorizontal,
  comment: MessageSquare,
  resolved: CircleCheck,
  approved: ThumbsUp,
  unapproved: ThumbsDown,
  requestedChanges: CircleX,
  markedReady: BadgeCheck,
  markedDraft: FilePenLine,
  editedTitle: Pencil,
  editedDescription: FileText,
  reviewers: UsersRound,
  assignees: UserRoundPlus,
  labels: Tag,
};

const { openPage } = useMergeRequests();

const what = computed(() => props.entry.what);
const icon = computed(() =>
  what.value.kind === "comment" && what.value.role === "replied"
    ? MessageSquareReply
    : ICONS[what.value.kind],
);
const words = computed(() => activityWords(what.value));
const age = computed(() => agoText(props.entry.at, props.now));
const exact = computed(() => dateTimeText(props.entry.at));
const page = computed(() =>
  what.value.kind === "comment" || what.value.kind === "resolved" ? what.value.page : null,
);
const excerpt = computed(() =>
  what.value.kind === "comment" ? noteExcerpt(what.value.text) : null,
);
const commits = computed(() => {
  const shown = what.value;
  if (shown.kind !== "commits") {
    return null;
  }
  const more = shown.count - shown.titles.length;
  return { titles: shown.titles, more: more > 0 ? moreCommitsText(more) : null };
});

async function open(): Promise<void> {
  if (page.value !== null) {
    await openPage("discussion", page.value);
  }
}
</script>

<template>
  <li class="flex items-start gap-2 px-2 py-1">
    <component :is="icon" class="mt-0.5 size-4 shrink-0" aria-hidden="true" />
    <div class="flex min-w-0 flex-1 flex-col gap-0.5">
      <div class="flex items-baseline gap-4">
        <button
          v-if="page !== null"
          type="button"
          class="min-w-0 cursor-pointer rounded text-left text-primary hover:underline"
          @click="open"
        >
          {{ words }}
        </button>
        <span v-else class="min-w-0">{{ words }}</span>
        <span v-tooltip="exact" class="ml-auto shrink-0 text-fg-muted">{{ age }}</span>
      </div>
      <p v-if="excerpt !== null" class="wrap-break-word whitespace-pre-line text-fg-muted">
        {{ excerpt }}
      </p>
      <ul v-if="commits !== null" class="flex flex-col text-fg-muted">
        <li v-for="(title, index) in commits.titles" :key="index" class="truncate">
          {{ title }}
        </li>
        <li v-if="commits.more !== null">{{ commits.more }}</li>
      </ul>
    </div>
  </li>
</template>
