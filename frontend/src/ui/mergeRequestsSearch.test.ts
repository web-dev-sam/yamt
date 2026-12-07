import { expect, test } from "vitest";
import { shallowRef } from "vue";

import { NO_FILTERS, type Filters } from "../mergeRequests";
import { searchOf } from "./mergeRequestsSearch";

function parts(set: Filters = NO_FILTERS) {
  const search = shallowRef("");
  const filters = shallowRef(set);
  const part = searchOf({
    search,
    filters,
    clearFilters: () => {
      filters.value = NO_FILTERS;
    },
  });
  return { search, filters, part };
}

test("setSearch writes the slice's search text", () => {
  const { search, part } = parts();
  part.setSearch("!640");
  expect([search.value, part.search.value]).toEqual(["!640", "!640"]);
});

test("Clear filters is offered for a set filter or a search text, and empties both", () => {
  const { filters, part } = parts({ ...NO_FILTERS, draft: "ready" });
  expect(part.clearable.value).toBe(true);
  part.setSearch("640");
  part.clearAll();
  expect([filters.value, part.search.value, part.clearable.value]).toEqual([NO_FILTERS, "", false]);
});

test("a search text alone offers Clear filters; no filter and no text does not", () => {
  const { part } = parts();
  expect(part.clearable.value).toBe(false);
  part.setSearch(" ");
  expect(part.clearable.value).toBe(true);
});
