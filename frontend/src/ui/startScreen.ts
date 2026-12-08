import type { Theme } from "../ipc";
import type { MergeRequests } from "./mergeRequests";
import { report, type Problem } from "./problem";
import type { Screen } from "./screen";
import type { SettingsActions } from "./settings";

/** The screen a compare or range window opens on: `--mr` asks for its merge-request page. */
export type StartScreen = Extract<Screen["kind"], "files" | "mergeRequests">;

export type WindowStart = { readonly theme: Theme; readonly screen: StartScreen };

export function startScreenOf(open: string | null | undefined): StartScreen {
  return open === "mergeRequests" ? "mergeRequests" : "files";
}

export async function openAtStart(
  mergeRequests: MergeRequests,
  screen: StartScreen,
  report: (problem: Problem) => void,
): Promise<void> {
  await mergeRequests.findProject();
  if (screen !== "mergeRequests") {
    return;
  }
  const project = mergeRequests.project.value;
  switch (project.kind) {
    case "found":
      mergeRequests.show();
      return;
    case "none":
      report({ action: "openMergeRequests", why: project.why });
      return;
    case "looking":
      return;
  }
}

/** The compare and range windows' start-up steps beside opening their own content. */
export function windowStartSteps(
  target: Parameters<typeof report>[0],
  settings: Pick<SettingsActions, "loadSettings">,
  mergeRequests: MergeRequests,
  screen: StartScreen,
): readonly Promise<void>[] {
  return [
    settings.loadSettings(),
    openAtStart(mergeRequests, screen, (problem) => {
      report(target, problem);
    }),
  ];
}
