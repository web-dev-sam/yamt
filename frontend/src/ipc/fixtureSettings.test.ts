import { expect, test } from "vitest";

import type { StoredSettings } from "./domain";
import { createFixtureSettings } from "./fixtureSettings";

const DEFAULT_PATH = "/fixture/settings.json";
const NO_SERVERS = { repositories: {}, off: {}, added: [] };
const NO_AGENT = { command: null, firstMessage: null };
const IN_USE: StoredSettings = {
  theme: "dark",
  antialiasing: "subpixel",
  keys: { apply: ["a"] },
  languageServers: NO_SERVERS,
  agent: NO_AGENT,
  discussionDetails: "full",
  ai: "off",
};
const LIGHT: StoredSettings = {
  theme: "light",
  antialiasing: "subpixel",
  keys: {},
  languageServers: NO_SERVERS,
  agent: NO_AGENT,
  discussionDetails: "full",
  ai: "off",
};
const REPOSITORY = "/fixture/repository";
const OXLINT = { command: ["oxlint", "--lsp"], fileTypes: ["ts", "vue"] };
const TAPLO = { command: ["taplo", "lsp", "stdio"], fileTypes: ["toml"] };

test("the first load creates the file from the settings in use; later loads read the file", async () => {
  const settings = createFixtureSettings();

  expect(await settings.loadSettings(IN_USE)).toEqual({
    ok: true,
    value: { path: DEFAULT_PATH, defaultPath: DEFAULT_PATH, stored: IN_USE },
  });
  expect(await settings.loadSettings(LIGHT)).toEqual({
    ok: true,
    value: { path: DEFAULT_PATH, defaultPath: DEFAULT_PATH, stored: IN_USE },
  });
});

test("setTheme replaces the theme and keeps the keys and unknown actions", async () => {
  const settings = createFixtureSettings();
  await settings.loadSettings({
    theme: "dark",
    antialiasing: "greyscale",
    keys: { "later-action": ["Mod-q"] },
    languageServers: NO_SERVERS,
    agent: NO_AGENT,
    discussionDetails: "full",
    ai: "off",
  });

  const read = await settings.setTheme(
    {
      theme: "dark",
      antialiasing: "greyscale",
      keys: {},
      languageServers: NO_SERVERS,
      agent: NO_AGENT,
      discussionDetails: "full",
      ai: "off",
    },
    "light",
  );

  expect(read).toEqual({
    ok: true,
    value: {
      path: DEFAULT_PATH,
      defaultPath: DEFAULT_PATH,
      stored: {
        theme: "light",
        antialiasing: "greyscale",
        keys: { "later-action": ["Mod-q"] },
        languageServers: NO_SERVERS,
        agent: NO_AGENT,
        discussionDetails: "full",
        ai: "off",
      },
    },
  });
});

test("setAntialiasing replaces the antialiasing, keeps the rest, and the next load reads it", async () => {
  const settings = createFixtureSettings();
  await settings.loadSettings({ ...LIGHT, keys: { "later-action": ["Mod-q"] } });

  const read = await settings.setAntialiasing(LIGHT, "greyscale");
  const load = await settings.loadSettings(IN_USE);

  const stored = {
    theme: "light",
    antialiasing: "greyscale",
    keys: { "later-action": ["Mod-q"] },
    languageServers: NO_SERVERS,
    agent: NO_AGENT,
    discussionDetails: "full",
    ai: "off",
  };
  expect(read).toEqual({
    ok: true,
    value: { path: DEFAULT_PATH, defaultPath: DEFAULT_PATH, stored },
  });
  expect(load).toEqual(read);
});

test("setDiscussionDetails_replaces_the_value_keeps_the_rest_and_the_next_load_reads_it", async () => {
  const settings = createFixtureSettings();
  await settings.loadSettings({ ...LIGHT, keys: { "later-action": ["Mod-q"] } });

  const read = await settings.setDiscussionDetails(LIGHT, "lazy");
  const load = await settings.loadSettings(IN_USE);

  const stored = {
    ...LIGHT,
    keys: { "later-action": ["Mod-q"] },
    discussionDetails: "lazy",
  };
  expect(read).toEqual({
    ok: true,
    value: { path: DEFAULT_PATH, defaultPath: DEFAULT_PATH, stored },
  });
  expect(load).toEqual(read);
});

test("setAi_replaces_the_value_keeps_the_rest_and_the_next_load_reads_it", async () => {
  const settings = createFixtureSettings();
  await settings.loadSettings({ ...LIGHT, keys: { "later-action": ["Mod-q"] } });

  const read = await settings.setAi(LIGHT, "on");
  const load = await settings.loadSettings(IN_USE);

  const stored = { ...LIGHT, keys: { "later-action": ["Mod-q"] }, ai: "on" };
  expect(read).toEqual({
    ok: true,
    value: { path: DEFAULT_PATH, defaultPath: DEFAULT_PATH, stored },
  });
  expect(load).toEqual(read);
});

test("setKeys sets an entry with a list, removes it with null, and leaves the others", async () => {
  const settings = createFixtureSettings();
  await settings.loadSettings({
    theme: "dark",
    antialiasing: "subpixel",
    keys: { apply: ["a"], undo: ["Alt-Backspace"] },
    languageServers: NO_SERVERS,
    agent: NO_AGENT,
    discussionDetails: "full",
    ai: "off",
  });

  const read = await settings.setKeys(IN_USE, [
    { action: "apply", keys: null },
    { action: "find", keys: [] },
    { action: "redo", keys: ["Mod-y"] },
  ]);

  expect(read.ok && read.value.stored.keys).toEqual({
    undo: ["Alt-Backspace"],
    find: [],
    redo: ["Mod-y"],
  });
});

test("a change before any load creates the file from the settings in use", async () => {
  const settings = createFixtureSettings();

  const read = await settings.setTheme(IN_USE, "light");

  expect(read.ok && read.value.stored).toEqual({
    theme: "light",
    antialiasing: "subpixel",
    keys: { apply: ["a"] },
    languageServers: NO_SERVERS,
    agent: NO_AGENT,
    discussionDetails: "full",
    ai: "off",
  });
});

test("a reply is a copy: changing it changes nothing stored", async () => {
  const settings = createFixtureSettings();
  const first = await settings.loadSettings(IN_USE);
  if (first.ok) {
    first.value.stored.keys["apply"]?.push("b");
  }

  const again = await settings.loadSettings(IN_USE);

  expect(again.ok && again.value.stored.keys).toEqual({ apply: ["a"] });
});

test("setAgent replaces the agent entry, keeps the rest, and the next load reads it", async () => {
  const settings = createFixtureSettings();
  await settings.loadSettings(IN_USE);
  const agent = { command: ["omp", "acp", "--trace"], firstMessage: null };

  const read = await settings.setAgent(LIGHT, agent);
  const load = await settings.loadSettings(LIGHT);
  const back = await settings.setAgent(IN_USE, NO_AGENT);

  expect(read).toEqual({
    ok: true,
    value: { path: DEFAULT_PATH, defaultPath: DEFAULT_PATH, stored: { ...IN_USE, agent } },
  });
  expect(load).toEqual(read);
  expect(back.ok && back.value.stored).toEqual(IN_USE);
});

test("an agent command in a reply and the sent one are copies: changing them changes nothing stored", async () => {
  const settings = createFixtureSettings();
  const sent = { command: ["omp", "acp"], firstMessage: "Hi {{ MESSAGE }}" };
  const first = await settings.setAgent(IN_USE, sent);
  sent.command.push("--sent");
  if (first.ok) {
    first.value.stored.agent.command?.push("--reply");
  }

  const again = await settings.loadSettings(IN_USE);

  expect(again.ok && again.value.stored.agent).toEqual({
    command: ["omp", "acp"],
    firstMessage: "Hi {{ MESSAGE }}",
  });
});

test("moving to an unknown path creates it from the settings in use, a known one is used", async () => {
  const settings = createFixtureSettings();
  await settings.loadSettings(IN_USE);

  const created = await settings.moveSettings(LIGHT, "/elsewhere.json");
  await settings.setTheme(LIGHT, "dark");
  const back = await settings.moveSettings(LIGHT, DEFAULT_PATH);
  const again = await settings.moveSettings(LIGHT, "/elsewhere.json");

  expect(created).toEqual({
    ok: true,
    value: { path: "/elsewhere.json", defaultPath: DEFAULT_PATH, stored: LIGHT },
  });
  expect(back.ok && back.value.stored).toEqual(IN_USE);
  expect(again.ok && again.value.stored).toEqual({ ...LIGHT, theme: "dark" });
});

test("a move to ~/ goes below the fixture home; a relative path is refused and nothing moves", async () => {
  const settings = createFixtureSettings();

  const home = await settings.moveSettings(IN_USE, "~/yamt.json");
  const refused = await settings.moveSettings(IN_USE, "yamt.json");
  const load = await settings.loadSettings(IN_USE);

  expect(home.ok && home.value.path).toBe("/fixture/home/yamt.json");
  expect(refused).toEqual({ ok: false, failure: { kind: "NotAbsolute", path: "yamt.json" } });
  expect(load.ok && load.value.path).toBe("/fixture/home/yamt.json");
});

test("an answer is stored under the repository, replaced by the next, forgotten with null", async () => {
  const settings = createFixtureSettings();
  await settings.loadSettings(IN_USE);

  const started = await settings.setServerAnswer(IN_USE, "start");
  const replaced = await settings.setServerAnswer(IN_USE, "dontStart");
  const load = await settings.loadSettings(LIGHT);
  const forgotten = await settings.setServerAnswer(IN_USE, null);

  expect(started).toEqual({
    ok: true,
    value: {
      path: DEFAULT_PATH,
      defaultPath: DEFAULT_PATH,
      stored: {
        ...IN_USE,
        languageServers: { repositories: { [REPOSITORY]: "start" }, off: {}, added: [] },
      },
    },
  });
  expect(replaced.ok && replaced.value.stored.languageServers.repositories).toEqual({
    [REPOSITORY]: "dontStart",
  });
  expect(load).toEqual(replaced);
  expect(forgotten.ok && forgotten.value.stored).toEqual(IN_USE);
});

test("an answer keeps the other repositories' answers and the added servers", async () => {
  const settings = createFixtureSettings();
  await settings.loadSettings({
    ...IN_USE,
    languageServers: { repositories: { "/elsewhere": "dontStart" }, off: {}, added: [OXLINT] },
  });

  const read = await settings.setServerAnswer(IN_USE, "start");

  expect(read.ok && read.value.stored.languageServers).toEqual({
    repositories: { "/elsewhere": "dontStart", [REPOSITORY]: "start" },
    off: {},
    added: [OXLINT],
  });
});

test("added servers replace the list and keep the answers", async () => {
  const settings = createFixtureSettings();
  await settings.loadSettings({
    ...IN_USE,
    languageServers: { repositories: { [REPOSITORY]: "start" }, off: {}, added: [OXLINT] },
  });

  const read = await settings.setAddedServers(IN_USE, [TAPLO]);
  const load = await settings.loadSettings(LIGHT);

  expect(read.ok && read.value.stored).toEqual({
    ...IN_USE,
    languageServers: { repositories: { [REPOSITORY]: "start" }, off: {}, added: [TAPLO] },
  });
  expect(load).toEqual(read);
});

test("a reply and the sent list are copies: changing them changes no stored server", async () => {
  const settings = createFixtureSettings();
  const sent = [{ command: ["oxlint", "--lsp"], fileTypes: ["ts"] }];
  const first = await settings.setAddedServers(IN_USE, sent);
  sent[0]?.command.push("--sent");
  sent[0]?.fileTypes.push("sent");
  if (first.ok) {
    first.value.stored.languageServers.added[0]?.command.push("--reply");
    first.value.stored.languageServers.added[0]?.fileTypes.push("reply");
    first.value.stored.languageServers.repositories[REPOSITORY] = "start";
  }

  const again = await settings.loadSettings(IN_USE);

  expect(again.ok && again.value.stored.languageServers).toEqual({
    repositories: {},
    off: {},
    added: [{ command: ["oxlint", "--lsp"], fileTypes: ["ts"] }],
  });
});

test("a switch is stored under the repository; on removes it and an emptied repository goes", async () => {
  const settings = createFixtureSettings();
  await settings.loadSettings({
    ...IN_USE,
    languageServers: {
      repositories: { [REPOSITORY]: "start" },
      off: { "/elsewhere": ["oxlint (web)"] },
      added: [OXLINT],
    },
  });

  await settings.setServerSwitch(IN_USE, "oxlint (repository root)", false);
  await settings.setServerSwitch(IN_USE, "oxfmt (repository root)", false);
  const twice = await settings.setServerSwitch(IN_USE, "oxfmt (repository root)", false);
  const onAgain = await settings.setServerSwitch(IN_USE, "oxlint (repository root)", true);
  const emptied = await settings.setServerSwitch(IN_USE, "oxfmt (repository root)", true);
  const load = await settings.loadSettings(LIGHT);

  expect(twice.ok && twice.value.stored.languageServers).toEqual({
    repositories: { [REPOSITORY]: "start" },
    off: {
      "/elsewhere": ["oxlint (web)"],
      [REPOSITORY]: ["oxfmt (repository root)", "oxlint (repository root)"],
    },
    added: [OXLINT],
  });
  expect(onAgain.ok && onAgain.value.stored.languageServers.off).toEqual({
    "/elsewhere": ["oxlint (web)"],
    [REPOSITORY]: ["oxfmt (repository root)"],
  });
  expect(emptied.ok && emptied.value.stored).toEqual({
    ...IN_USE,
    languageServers: {
      repositories: { [REPOSITORY]: "start" },
      off: { "/elsewhere": ["oxlint (web)"] },
      added: [OXLINT],
    },
  });
  expect(load).toEqual(emptied);
});

test("an off list in a reply is a copy: changing it changes nothing stored", async () => {
  const settings = createFixtureSettings();
  const first = await settings.setServerSwitch(IN_USE, "oxlint (repository root)", false);
  if (first.ok) {
    first.value.stored.languageServers.off[REPOSITORY]?.push("--reply");
  }

  const again = await settings.loadSettings(IN_USE);

  expect(again.ok && again.value.stored.languageServers.off).toEqual({
    [REPOSITORY]: ["oxlint (repository root)"],
  });
});
