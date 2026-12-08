import { expect, test } from "vitest";

import { parseCommand, type Command } from "./args";
import { parseChord } from "./keys";
import { appArgs } from "./startArgs";

test("start-app takes the brief's defaults: debug binary, 1600x1000, no recording, no settings", () => {
  expect(parseCommand(["start-app", "--name", "smoke", "--fresh-repo"])).toEqual({
    kind: "start-app",
    name: "smoke",
    binary: "target/debug/yamt",
    opens: { kind: "fresh" },
    settings: null,
    size: { width: 1600, height: 1000 },
    record: null,
    home: null,
    glab: null,
    mr: false,
  });
});

test("start-app reads every option of the acceptance run", () => {
  const argv = [
    "start-app",
    "--name",
    "smoke",
    "--repo",
    "/tmp/r",
    "--settings",
    '{"theme":"light"}',
    "--size",
    "800x600",
    "--record",
    "/tmp/s.mkv",
    "--record-seconds",
    "5",
    "--binary",
    "target/release/yamt",
    "--home",
    "/tmp/h-home",
  ];
  expect(parseCommand(argv)).toEqual({
    kind: "start-app",
    name: "smoke",
    binary: "target/release/yamt",
    opens: { kind: "dir", dir: "/tmp/r" },
    settings: '{"theme":"light"}',
    size: { width: 800, height: 600 },
    record: { file: "/tmp/s.mkv", seconds: 5 },
    home: "/tmp/h-home",
    glab: null,
    mr: false,
  });
});

test("start-app needs exactly one of --repo, --fresh-repo and --diff", () => {
  const needsOne = /needs one of --repo <dir>, --fresh-repo and --diff/;
  expect(() => parseCommand(["start-app", "--name", "a"])).toThrow(needsOne);
  expect(() => parseCommand(["start-app", "--name", "a", "--repo", "/r", "--fresh-repo"])).toThrow(
    needsOne,
  );
  expect(() => parseCommand(["start-app", "--name", "a", "--repo", "/r", "--diff"])).toThrow(
    needsOne,
  );
  expect(() => parseCommand(["start-app", "--name", "a", "--fresh-repo", "--diff"])).toThrow(
    needsOne,
  );
});

test("start-app --diff opens the compare window and no repository", () => {
  expect(
    parseCommand(["start-app", "--name", "c", "--diff", "--home", "/tmp/c-home"]),
  ).toMatchObject({ kind: "start-app", opens: { kind: "diff" }, home: "/tmp/c-home" });
});

test("start-app --range opens the range window on the --repo folder", () => {
  expect(
    parseCommand(["start-app", "--name", "r", "--range", "main...feature", "--repo", "/tmp/rr"]),
  ).toMatchObject({
    kind: "start-app",
    opens: { kind: "range", range: "main...feature", dir: "/tmp/rr", review: null },
  });
});

test("start-app --range needs --repo and takes neither --fresh-repo nor --diff", () => {
  const needsRepo = /--range needs --repo <dir>, and neither --fresh-repo nor --diff/;
  const range = ["start-app", "--name", "r", "--range", "a..b"];
  expect(() => parseCommand(range)).toThrow(needsRepo);
  expect(() => parseCommand([...range, "--fresh-repo"])).toThrow(needsRepo);
  expect(() => parseCommand([...range, "--repo", "/r", "--diff"])).toThrow(needsRepo);
  expect(() => parseCommand([...range, "--repo", "/r", "--fresh-repo"])).toThrow(needsRepo);
});

test("the app opens the range window with --diff=<range> and --repo, the compare window with --diff alone, a folder with --repo", () => {
  const off = { mr: false };
  const range = {
    kind: "range",
    range: "main...feature",
    dir: "rr",
    review: null,
  } as const;
  expect(appArgs(range, "/tmp/rr", off)).toEqual(["--diff=main...feature", "--repo", "/tmp/rr"]);
  expect(appArgs({ kind: "diff", startDir: "rr" }, null, off)).toEqual(["--diff"]);
  expect(appArgs({ kind: "dir", dir: "r" }, "/tmp/r", off)).toEqual(["--repo", "/tmp/r"]);
  expect(appArgs({ kind: "fresh" }, "/tmp/s/repo", off)).toEqual(["--repo", "/tmp/s/repo"]);
});

test("start-app --ai is refused, naming the setting that replaced it", () => {
  const range = ["start-app", "--name", "r", "--range", "main...feature", "--repo", "/tmp/rr"];
  expect(() => parseCommand([...range, "--ai"])).toThrow(
    `start-app --ai is gone: the AI is a setting now; pass --settings '{"ai":"on"}'`,
  );
  expect(() => parseCommand(["start-app", "--name", "c", "--diff", "--ai"])).toThrow(
    "start-app --ai is gone",
  );
  expect(parseCommand([...range, "--settings", '{"ai":"on"}'])).toMatchObject({
    settings: '{"ai":"on"}',
  });
  expect(() => parseCommand([...range, "--ai-case", "crash"])).toThrow(/unknown option --ai-case/);
});

test("start-app --last-project is an opening of its own: the app gets only --last-project and no repository", () => {
  const last = ["start-app", "--name", "l", "--last-project"];
  expect(parseCommand(last)).toMatchObject({ opens: { kind: "lastProject" }, mr: false });
  expect(parseCommand([...last, "--glab", "lined-up"])).toMatchObject({
    opens: { kind: "lastProject" },
    glab: "lined-up",
  });
  expect(appArgs({ kind: "lastProject" }, null, { mr: false })).toEqual(["--last-project"]);
  expect(appArgs({ kind: "lastProject" }, "/tmp/r", { mr: true })).toEqual(["--last-project"]);
});

test.each([
  [["--repo", "/r"], "--repo"],
  [["--fresh-repo"], "--fresh-repo"],
  [["--diff"], "--diff"],
  [["--range", "a...b"], "--range"],
  [["--mr"], "--mr"],
  [["--repo", "/r", "--range", "a...b", "--mr"], "--repo, --range, --mr"],
])("start-app --last-project with %j is refused, naming %s", (others, named) => {
  expect(() => parseCommand(["start-app", "--name", "l", "--last-project", ...others])).toThrow(
    `start-app --last-project goes alone, not with ${named}: the app opens the project it remembers`,
  );
});

test("start-app --mr reaches the app as its own --mr, only for the compare and range windows", () => {
  const range = ["start-app", "--name", "r", "--range", "main...feature", "--repo", "/tmp/rr"];
  expect(parseCommand([...range, "--mr"])).toMatchObject({ mr: true });
  expect(parseCommand(["start-app", "--name", "c", "--diff", "--mr"])).toMatchObject({ mr: true });
  expect(parseCommand(range)).toMatchObject({ mr: false });
  const needsWindow = /--mr needs --range or --diff/;
  expect(() => parseCommand(["start-app", "--name", "r", "--repo", "/r", "--mr"])).toThrow(
    needsWindow,
  );
  expect(() => parseCommand(["start-app", "--name", "r", "--fresh-repo", "--mr"])).toThrow(
    needsWindow,
  );
  const both = { mr: true };
  const opens = { kind: "range", range: "a...b", dir: "rr", review: null } as const;
  expect(appArgs(opens, "/tmp/rr", both)).toEqual(["--diff=a...b", "--repo", "/tmp/rr", "--mr"]);
  expect(appArgs({ kind: "diff", startDir: null }, null, { mr: true })).toEqual(["--diff", "--mr"]);
});

test("start-app --glab names a tests/glab scenario by its form, only with --range or --diff", () => {
  const range = ["start-app", "--name", "r", "--range", "main...feature", "--repo", "/tmp/rr"];
  expect(parseCommand([...range, "--glab", "lined-up"])).toMatchObject({ glab: "lined-up" });
  expect(parseCommand(range)).toMatchObject({ glab: null });
  const needsWindow = /--glab <scenario> needs --range, --diff or --last-project/;
  expect(() =>
    parseCommand(["start-app", "--name", "r", "--repo", "/r", "--glab", "moved"]),
  ).toThrow(needsWindow);
  expect(() =>
    parseCommand(["start-app", "--name", "r", "--fresh-repo", "--glab", "moved"]),
  ).toThrow(needsWindow);
  const folderName = /--glab .*: expected a folder name under tests\/glab\//;
  expect(() => parseCommand([...range, "--glab", "../moved"])).toThrow(folderName);
  expect(() => parseCommand([...range, "--glab", "/tmp/moved"])).toThrow(folderName);
  expect(() => parseCommand([...range, "--glab", "Moved"])).toThrow(folderName);
  expect(() => parseCommand([...range, "--glab", "lined-up/../moved"])).toThrow(folderName);
  expect(parseCommand([...range, "--glab", "nosuch"])).toMatchObject({ glab: "nosuch" });
  expect(() => parseCommand([...range, "--glab"])).toThrow(/--glab needs a value/);
});

test("--record and --record-seconds come together, with whole seconds of at least 1", () => {
  const base = ["start-app", "--name", "a", "--fresh-repo"];
  expect(() => parseCommand([...base, "--record", "/tmp/s.mkv"])).toThrow(/go together/);
  expect(() => parseCommand([...base, "--record-seconds", "5"])).toThrow(/go together/);
  expect(() => parseCommand([...base, "--record", "/s.mkv", "--record-seconds", "0"])).toThrow(
    /≥ 1/,
  );
  expect(() => parseCommand([...base, "--record", "/s.mkv", "--record-seconds", "1.5"])).toThrow(
    /whole number/,
  );
});

test("--settings must be a JSON object, --size must be <width>x<height>", () => {
  const base = ["start-app", "--name", "a", "--fresh-repo"];
  expect(() => parseCommand([...base, "--settings", "{theme}"])).toThrow(/not JSON/);
  expect(() => parseCommand([...base, "--settings", "[]"])).toThrow(/JSON object/);
  expect(() => parseCommand([...base, "--settings", "null"])).toThrow(/JSON object/);
  expect(() => parseCommand([...base, "--size", "1600"])).toThrow(/<width>x<height>/);
  expect(() => parseCommand([...base, "--size", "0x10"])).toThrow(/<width>x<height>/);
});

test("--home needs a folder", () => {
  expect(() => parseCommand(["start-app", "--name", "a", "--fresh-repo", "--home"])).toThrow(
    /--home needs a value/,
  );
  expect(() => parseCommand(["start-fixture", "--name", "a", "--home", "/tmp/h"])).toThrow(
    /unknown option --home/,
  );
});

test("a session name is a plain file name, never a path", () => {
  expect(() => parseCommand(["stop", "--name", "../x"])).toThrow(/letters, digits/);
  expect(() => parseCommand(["stop", "--name", ""])).toThrow(/letters, digits/);
  expect(() => parseCommand(["stop"])).toThrow(/--name <n> is required/);
  expect(parseCommand(["stop", "--name", "fx_2-b"])).toEqual({ kind: "stop", name: "fx_2-b" });
});

test("start-fixture takes a name and a size, and opens the merge page", () => {
  expect(parseCommand(["start-fixture", "--name", "fx", "--size", "1280x800"])).toEqual({
    kind: "start-fixture",
    name: "fx",
    size: { width: 1280, height: 800 },
    search: "",
  });
});

test("start-fixture --range-case opens one range fixture, never with a compare option", () => {
  expect(parseCommand(["start-fixture", "--name", "fx", "--range-case", "review"])).toMatchObject({
    search: "?range=review",
  });
  expect(parseCommand(["start-fixture", "--name", "fx", "--range-case", "a b"])).toMatchObject({
    search: "?range=a%20b",
  });
  const alone = /--range-case without --diff or --diff-case/;
  const ranged = ["start-fixture", "--name", "fx", "--range-case", "empty"];
  expect(() => parseCommand([...ranged, "--diff"])).toThrow(alone);
  expect(() => parseCommand([...ranged, "--diff-case", "words"])).toThrow(alone);
  expect(() => parseCommand(["start-fixture", "--name", "fx", "--range-case"])).toThrow(
    /--range-case needs a value/,
  );
});

test("start-fixture --threads and --gitlab pick the review scripts of a range fixture, and only of one", () => {
  const ranged = ["start-fixture", "--name", "fx", "--range-case", "review"];
  expect(parseCommand([...ranged, "--threads", "seeded", "--gitlab", "refusal"])).toMatchObject({
    search: "?range=review&threads=seeded&gitlab=refusal",
  });
  expect(parseCommand([...ranged, "--gitlab", "a b"])).toMatchObject({
    search: "?range=review&gitlab=a+b",
  });
  expect(parseCommand([...ranged, "--threads", "seeded"])).toMatchObject({
    search: "?range=review&threads=seeded",
  });
  const onlyRange = /--threads, --gitlab, --reviewed, --heading and --ai only with --range-case/;
  expect(() => parseCommand(["start-fixture", "--name", "fx", "--gitlab", "moved"])).toThrow(
    onlyRange,
  );
  expect(() =>
    parseCommand(["start-fixture", "--name", "fx", "--diff", "--threads", "seeded"]),
  ).toThrow(onlyRange);
});

test("start-fixture --ai turns the range fixture's AI on, --ai-case picks its agent fixture, --ai-changes a changed checkout", () => {
  const ranged = ["start-fixture", "--name", "fx", "--range-case", "review", "--threads", "seeded"];
  expect(parseCommand([...ranged, "--ai"])).toMatchObject({
    search: "?range=review&threads=seeded&ai=",
  });
  expect(parseCommand([...ranged, "--ai", "--ai-case", "crash", "--ai-changes"])).toMatchObject({
    search: "?range=review&threads=seeded&ai=crash&ai-changes=",
  });
  const needsAi = /--ai-case and --ai-changes only with --ai/;
  expect(() => parseCommand([...ranged, "--ai-case", "crash"])).toThrow(needsAi);
  expect(() => parseCommand([...ranged, "--ai-changes"])).toThrow(needsAi);
  expect(() => parseCommand(["start-fixture", "--name", "fx", "--ai"])).toThrow(
    /--threads, --gitlab, --reviewed, --heading and --ai only with --range-case/,
  );
});

test("start-fixture --diff opens the compare page, --diff-case one compare fixture in its first tab", () => {
  expect(parseCommand(["start-fixture", "--name", "fx", "--diff"])).toMatchObject({
    search: "?diff",
  });
  expect(
    parseCommand(["start-fixture", "--name", "fx", "--diff-case", "json-payload"]),
  ).toMatchObject({ search: "?diff=json-payload" });
  expect(() => parseCommand(["start-fixture", "--name", "fx", "--diff-case"])).toThrow(
    /--diff-case needs a value/,
  );
});

test("click takes one accessible name, an optional role, a 0-based --nth, --x11 and --double", () => {
  expect(parseCommand(["click", "--name", "fx", "Next change"])).toEqual({
    kind: "click",
    name: "fx",
    query: { name: "Next change", role: null, nth: null },
    x11: false,
    double: false,
  });
  expect(
    parseCommand(["click", "--name", "fx", "Dark", "--role", "button", "--nth", "0", "--x11"]),
  ).toEqual({
    kind: "click",
    name: "fx",
    query: { name: "Dark", role: "button", nth: 0 },
    x11: true,
    double: false,
  });
  expect(parseCommand(["click", "--name", "fx", "File list width", "--double"])).toEqual({
    kind: "click",
    name: "fx",
    query: { name: "File list width", role: null, nth: null },
    x11: false,
    double: true,
  });
  expect(() => parseCommand(["click", "--name", "fx", "Dark", "--nth", "-1"])).toThrow(/≥ 0/);
  expect(() => parseCommand(["click", "--name", "fx", "Next", "change"])).toThrow(
    /exactly one accessible name/,
  );
});

test("drag takes one target by name or css, a signed --dx, an optional --dy, --role and --nth", () => {
  expect(parseCommand(["drag", "--name", "a", "Local and Result widths", "--dx", "-120"])).toEqual({
    kind: "drag",
    name: "a",
    query: { name: "Local and Result widths", role: null, nth: null },
    dx: -120,
    dy: 0,
  });
  expect(
    parseCommand([
      "drag",
      "--name",
      "a",
      ".chunk-action-apply",
      "--dx",
      "0",
      "--dy",
      "60",
      "--nth",
      "1",
    ]),
  ).toEqual({
    kind: "drag",
    name: "a",
    query: { name: ".chunk-action-apply", role: null, nth: 1 },
    dx: 0,
    dy: 60,
  });
  expect(() => parseCommand(["drag", "--name", "a", "x"])).toThrow(/drag needs --dx <px>/);
  expect(() => parseCommand(["drag", "--name", "a", "x", "--dx", "1.5"])).toThrow(/whole number/);
  expect(() => parseCommand(["drag", "--name", "a", "x", "--dx", "right"])).toThrow(/whole number/);
  expect(() => parseCommand(["drag", "--name", "a", "x", "--dx", "5", "--dy", "-"])).toThrow(
    /--dy -: expected a whole number/,
  );
  expect(() => parseCommand(["drag", "--name", "a", "--dx", "5"])).toThrow(
    /exactly one accessible name/,
  );
  expect(() => parseCommand(["drag", "--name", "a", "x", "--dx", "5", "--double"])).toThrow(
    /unknown option --double/,
  );
});

test("press parses every key, in order", () => {
  expect(
    parseCommand(["press", "--name", "a", "Ctrl+Z", "Shift+Tab", "Enter", "a", "--x11"]),
  ).toEqual({
    kind: "press",
    name: "a",
    chords: ["Ctrl+Z", "Shift+Tab", "Enter", "a"].map(parseChord),
    x11: true,
  });
  expect(() => parseCommand(["press", "--name", "a"])).toThrow(/at least one key/);
  expect(() => parseCommand(["press", "--name", "a", "Ctrl+Nope"])).toThrow(/unknown key/);
});

test("type, read and shot take exactly one positional; -- lets one start with --", () => {
  expect(parseCommand(["type", "--name", "a", "--", "--not-an-option"])).toEqual({
    kind: "type",
    name: "a",
    text: "--not-an-option",
    x11: false,
  });
  expect(parseCommand(["read", "--name", "a", "document.documentElement.dataset.theme"])).toEqual({
    kind: "read",
    name: "a",
    expression: "document.documentElement.dataset.theme",
  });
  expect(parseCommand(["shot", "--name", "a", "/tmp/a.png", "--display"])).toEqual({
    kind: "shot",
    name: "a",
    file: "/tmp/a.png",
    display: true,
  });
  expect(() => parseCommand(["read", "--name", "a"])).toThrow(/exactly one js expression, got 0/);
});

test("scroll takes a target and --to top, bottom or a whole pixel offset", () => {
  function scroll(to: string): Command {
    return parseCommand(["scroll", "--name", "a", ".cm-scroller", "--to", to, "--nth", "1"]);
  }
  expect(scroll("top")).toEqual({
    kind: "scroll",
    name: "a",
    query: { name: ".cm-scroller", role: null, nth: 1 },
    to: { kind: "top" },
  });
  expect(scroll("bottom")).toMatchObject({ to: { kind: "bottom" } });
  expect(scroll("250")).toMatchObject({ to: { kind: "px", px: 250 } });
  expect(() => scroll("middle")).toThrow(/whole number/);
  expect(() => parseCommand(["scroll", "--name", "a", "x"])).toThrow(/--to <bottom\|top\|px>/);
});

test("hover takes one target like scroll, by name or css, with --role and --nth, and no --to", () => {
  expect(parseCommand(["hover", "--name", "a", ".chunk-removal", "--nth", "2"])).toEqual({
    kind: "hover",
    name: "a",
    query: { name: ".chunk-removal", role: null, nth: 2 },
  });
  expect(parseCommand(["hover", "--name", "a", "Save", "--role", "button"])).toEqual({
    kind: "hover",
    name: "a",
    query: { name: "Save", role: "button", nth: null },
  });
  expect(() => parseCommand(["hover", "--name", "a"])).toThrow(/exactly one accessible name/);
  expect(() => parseCommand(["hover", "--name", "a", "x", "--to", "top"])).toThrow(
    /unknown option --to/,
  );
});

test("colours takes a file and at least one colour, and needs no session", () => {
  expect(parseCommand(["colours", "/tmp/s.mkv", "26282c", "#191A1C"])).toEqual({
    kind: "colours",
    file: "/tmp/s.mkv",
    colours: [
      { hex: "26282c", rgb: 0x26282c },
      { hex: "191a1c", rgb: 0x191a1c },
    ],
  });
  expect(() => parseCommand(["colours", "/tmp/s.mkv"])).toThrow(/at least one <hex>/);
  expect(() => parseCommand(["colours", "/tmp/s.mkv", "--name", "a", "26282c"])).toThrow(
    /unknown option --name/,
  );
});

test("unknown commands show the usage; unknown, valueless or repeated options are errors", () => {
  expect(() => parseCommand([])).toThrow(/no command\nusage: app-session/);
  expect(() => parseCommand(["tap", "--name", "a"])).toThrow(/unknown command "tap"\nusage:/);
  expect(() => parseCommand(["read", "--name", "a", "--x11", "1"])).toThrow(/unknown option --x11/);
  expect(() => parseCommand(["read", "x", "--name"])).toThrow(/--name needs a value/);
  expect(() => parseCommand(["stop", "--name", "a", "--name", "b"])).toThrow(/--name given twice/);
  expect(() => parseCommand(["click", "--name", "a", "--x11", "--x11", "b"])).toThrow(
    /--x11 given twice/,
  );
  expect(() => parseCommand(["stop", "--name", "a", "extra"])).toThrow(/unexpected arguments/);
});
