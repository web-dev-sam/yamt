import type { SettingsSource } from "./ChunkSource";
import type {
  AddedServer,
  AgentSettings,
  KeysChange,
  RepositoryAnswer,
  SettingsRead,
  SourceResult,
  StoredSettings,
} from "./domain";

type Files = { readonly stored: Map<string, StoredSettings>; inUse: string };

const DEFAULT_PATH = "/fixture/settings.json";
const HOME = "/fixture/home/";
const HOME_PREFIX = "~/";
export const REPOSITORY = "/fixture/repository";

function copiedServers(added: readonly AddedServer[]): AddedServer[] {
  return added.map(({ command, fileTypes }) => ({
    command: [...command],
    fileTypes: [...fileTypes],
  }));
}

function copiedAgent({ command, firstMessage }: AgentSettings): AgentSettings {
  return { command: command === null ? null : [...command], firstMessage };
}

function copied({
  theme,
  antialiasing,
  keys,
  languageServers,
  agent,
  discussionDetails,
  ai,
}: StoredSettings): StoredSettings {
  return {
    theme,
    antialiasing,
    keys: Object.fromEntries(Object.entries(keys).map(([action, texts]) => [action, [...texts]])),
    languageServers: {
      repositories: { ...languageServers.repositories },
      off: Object.fromEntries(
        Object.entries(languageServers.off).map(([root, servers]) => [root, [...servers]]),
      ),
      added: copiedServers(languageServers.added),
    },
    agent: copiedAgent(agent),
    discussionDetails,
    ai,
  };
}

function replied(path: string, stored: StoredSettings): SourceResult<SettingsRead> {
  return { ok: true, value: { path, defaultPath: DEFAULT_PATH, stored: copied(stored) } };
}

function readOrCreate(files: Files, path: string, current: StoredSettings): StoredSettings {
  const stored = files.stored.get(path) ?? copied(current);
  files.stored.set(path, stored);
  return stored;
}

function withKeys(
  keys: StoredSettings["keys"],
  changes: readonly KeysChange[],
): StoredSettings["keys"] {
  const changed = { ...keys };
  for (const { action, keys: texts } of changes) {
    if (texts === null) {
      delete changed[action];
    } else {
      changed[action] = [...texts];
    }
  }
  return changed;
}

function withAnswer(stored: StoredSettings, answer: RepositoryAnswer | null): StoredSettings {
  const repositories = { ...stored.languageServers.repositories };
  if (answer === null) {
    delete repositories[REPOSITORY];
  } else {
    repositories[REPOSITORY] = answer;
  }
  return { ...stored, languageServers: { ...stored.languageServers, repositories } };
}

function withSwitch(stored: StoredSettings, server: string, on: boolean): StoredSettings {
  const off = { ...stored.languageServers.off };
  const others = (off[REPOSITORY] ?? []).filter((key) => key !== server);
  const keys = on ? others : [...others, server].toSorted();
  if (keys.length === 0) {
    delete off[REPOSITORY];
  } else {
    off[REPOSITORY] = keys;
  }
  return { ...stored, languageServers: { ...stored.languageServers, off } };
}

function change(
  files: Files,
  current: StoredSettings,
  edit: (stored: StoredSettings) => StoredSettings,
): SourceResult<SettingsRead> {
  const stored = edit(files.stored.get(files.inUse) ?? copied(current));
  files.stored.set(files.inUse, stored);
  return replied(files.inUse, stored);
}

function expanded(path: string): string | null {
  if (path.startsWith(HOME_PREFIX)) {
    return `${HOME}${path.slice(HOME_PREFIX.length)}`;
  }
  return path.startsWith("/") ? path : null;
}

function serverSettings(
  files: Files,
): Pick<SettingsSource, "setServerAnswer" | "setServerSwitch" | "setAddedServers"> {
  return {
    async setServerAnswer(current, answer) {
      return change(files, current, (stored) => withAnswer(stored, answer));
    },
    async setServerSwitch(current, server, on) {
      return change(files, current, (stored) => withSwitch(stored, server, on));
    },
    async setAddedServers(current, added) {
      return change(files, current, (stored) => ({
        ...stored,
        languageServers: { ...stored.languageServers, added: copiedServers(added) },
      }));
    },
  };
}

export function createFixtureSettings(): SettingsSource {
  const files: Files = { stored: new Map(), inUse: DEFAULT_PATH };
  return {
    ...serverSettings(files),
    async loadSettings(current) {
      return replied(files.inUse, readOrCreate(files, files.inUse, current));
    },
    async setTheme(current, theme) {
      return change(files, current, (stored) => ({ ...stored, theme }));
    },
    async setAntialiasing(current, antialiasing) {
      return change(files, current, (stored) => ({ ...stored, antialiasing }));
    },
    async setDiscussionDetails(current, discussionDetails) {
      return change(files, current, (stored) => ({ ...stored, discussionDetails }));
    },
    async setAi(current, ai) {
      return change(files, current, (stored) => ({ ...stored, ai }));
    },
    async setKeys(current, changes) {
      return change(files, current, (stored) => ({
        ...stored,
        keys: withKeys(stored.keys, changes),
      }));
    },
    async setAgent(current, agent) {
      return change(files, current, (stored) => ({ ...stored, agent: copiedAgent(agent) }));
    },
    async moveSettings(current, path) {
      const target = expanded(path);
      if (target === null) {
        return { ok: false, failure: { kind: "NotAbsolute", path } };
      }
      const stored = readOrCreate(files, target, current);
      files.inUse = target;
      return replied(target, stored);
    },
  };
}
