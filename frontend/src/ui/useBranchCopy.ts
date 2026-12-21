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

type BranchCopying = "ready" | "copied" | "failed";

interface BranchCopy {
  readonly copying: Readonly<ShallowRef<BranchCopying>>;
  readonly title: ComputedRef<string>;
  readonly copy: () => Promise<void>;
}

/** A merge request's source branch copy: its words, and the copy's outcome shown for the success toast's time. */
export function useBranchCopy(branch: MaybeRefOrGetter<string>): BranchCopy {
  const copying = shallowRef<BranchCopying>("ready");
  const shown = useTimeoutFn(
    () => {
      copying.value = "ready";
    },
    SUCCESS_SHOWN_MS,
    { immediate: false },
  );

  const title = computed(() => {
    switch (copying.value) {
      case "ready":
        return copyBranchTitle(toValue(branch));
      case "copied":
        return copiedBranchTitle(toValue(branch));
      case "failed":
        return COPY_FAILED_WORD;
      default: {
        const _exhaustive: never = copying.value;
        return _exhaustive;
      }
    }
  });

  async function copy(): Promise<void> {
    const copied = await copyOrSelect(toValue(branch), null);
    copying.value = copied ? "copied" : "failed";
    shown.start();
    if (!copied) {
      log.warn("mergeRequests.copy_branch_failed");
    }
  }

  return { copying, title, copy };
}
