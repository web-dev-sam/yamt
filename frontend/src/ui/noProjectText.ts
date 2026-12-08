import type { NoProject } from "../ipc";

export function noProjectText(why: NoProject): string {
  switch (why.kind) {
    case "notRemembered":
      return "yamt has not opened a project yet. Start yamt once in a repository (yamt --mr there opens its merge requests); later starts from the Dock or the app menu open that project's merge requests.";
    case "folderGone":
      return `${why.folder}, the project yamt opened last, is gone.`;
    case "notOnGitLab":
      return `${why.folder} is not in a git repository with a remote on a GitLab server.`;
  }
}
