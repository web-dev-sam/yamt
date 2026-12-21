import { COPIED } from "./serverText";

export function copyBranchTitle(branch: string): string {
  return `Copy source branch name: ${branch}`;
}

export function copiedBranchTitle(branch: string): string {
  return `${COPIED} ${branch}`;
}
