import { expect, test } from "vitest";

import { copiedBranchTitle, copyBranchTitle } from "./mergeRequestBranchText";

test("the branch copy's words name the branch it copies, and what it copied (request rules 3, 4)", () => {
  expect(copyBranchTitle("639-show-overdue-cards-in-red")).toBe(
    "Copy source branch name: 639-show-overdue-cards-in-red",
  );
  expect(copiedBranchTitle("feature/week-view")).toBe("Copied feature/week-view");
});
