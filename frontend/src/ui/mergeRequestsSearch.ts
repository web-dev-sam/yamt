import { computed, type ComputedRef, type Ref, type ShallowRef } from "vue";

import { isFiltered, type Filters } from "../mergeRequests";

export type ListSearch = {
  readonly search: Readonly<ShallowRef<string>>;
  /** "Clear filters" shows: a filter is set or the search has text. */
  readonly clearable: ComputedRef<boolean>;
  setSearch(text: string): void;
  /** "Clear filters": the filters and the search text. */
  clearAll(): void;
};

type Parts = {
  readonly search: ShallowRef<string>;
  readonly filters: Readonly<Ref<Filters>>;
  readonly clearFilters: () => void;
};

export function searchOf({ search, filters, clearFilters }: Parts): ListSearch {
  return {
    search,
    setSearch: (text) => {
      search.value = text;
    },
    clearAll: () => {
      clearFilters();
      search.value = "";
    },
    clearable: computed(() => isFiltered(filters.value) || search.value !== ""),
  };
}
