import { useTimeoutFn } from "@vueuse/core";
import {
  computed,
  shallowRef,
  toValue,
  type ComputedRef,
  type MaybeRefOrGetter,
  type ShallowRef,
} from "vue";

import { log } from "../ipc";
import { copyOrSelect } from "./copyOrSelect";
import { copiedBranchTitle, copyBranchTitle } from "./mergeRequestBranchText";
import { SUCCESS_SHOWN_MS } from "./mergeRequestToasts";
import { COPY_FAILED_WORD } from "./rangeText";

type CopyOutcome = "ready" | "copied" | "failed";

interface BranchCopy {
  readonly outcome: Readonly<ShallowRef<CopyOutcome>>;
  readonly title: ComputedRef<string>;
  readonly copy: () => Promise<void>;
}

export function useBranchCopy(branch: MaybeRefOrGetter<string>): BranchCopy {
  const outcome = shallowRef<CopyOutcome>("ready");
  const shown = useTimeoutFn(
    () => {
      outcome.value = "ready";
    },
    SUCCESS_SHOWN_MS,
    { immediate: false },
  );

  const title = computed(() => {
    switch (outcome.value) {
      case "ready":
        return copyBranchTitle(toValue(branch));
      case "copied":
        return copiedBranchTitle(toValue(branch));
      case "failed":
        return COPY_FAILED_WORD;
      default: {
        const _exhaustive: never = outcome.value;
        return _exhaustive;
      }
    }
  });

  async function copy(): Promise<void> {
    const copied = await copyOrSelect(toValue(branch), null);
    outcome.value = copied ? "copied" : "failed";
    shown.start();
    if (!copied) {
      log.warn("mergeRequests.copy_branch_failed");
    }
  }

  return { outcome, title, copy };
}
