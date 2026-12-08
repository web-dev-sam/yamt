import { Channel } from "@tauri-apps/api/core";

import {
  commands,
  type HostEvent,
  type LogValue,
  type ProgramFolders as ProgramFoldersDto,
  type SettingsRead as SettingsReadDto,
} from "./bindings";
import type { ChunkSource, SettingsSource } from "./ChunkSource";
import {
  toDomain,
  toListing,
  toSides,
  toStartReply,
  type ClipboardSelection,
  type ProgramFolders,
  type SettingsRead,
  type SourceFailure,
  type SourceResult,
} from "./domain";
import type { LogEntry } from "./log";
import type { ServerHost } from "./ServerHost";
import { toSettingsRead } from "./settingsRead";

// `typedError` (bindings.ts) re-throws only `Error`s and returns any other rejection as the command's
// error. Tauri rejects invalid arguments, unknown commands and ACL denials with a plain JSON value, a
// string so far (tauri 2 `ipc/mod.rs` `InvokeError::from_error`, `webview/mod.rs` "not allowed by ACL").
type CommandResult<T> =
  | { status: "ok"; data: T }
  | { status: "error"; error: SourceFailure | string | number | boolean | null | undefined };

export function toResult<T>(result: CommandResult<T>): SourceResult<T> {
  if (result.status === "ok") {
    return { ok: true, value: result.data };
  }
  if (typeof result.error !== "object" || result.error === null) {
    throw new Error(String(result.error));
  }
  return { ok: false, failure: result.error };
}

export function converted<T, U>(result: SourceResult<T>, to: (raw: T) => U): SourceResult<U> {
  return result.ok ? { ok: true, value: to(result.value) } : result;
}

function toSettingsResult(result: CommandResult<SettingsReadDto>): SourceResult<SettingsRead> {
  return converted(toResult(result), toSettingsRead);
}

export function createTauriSettings(): SettingsSource {
  return {
    async loadSettings(current) {
      return toSettingsResult(await commands.loadSettings(current));
    },
    async setTheme(current, theme) {
      return toSettingsResult(await commands.setTheme(current, theme));
    },
    async setAntialiasing(current, antialiasing) {
      return toSettingsResult(await commands.setAntialiasing(current, antialiasing));
    },
    async setDiscussionDetails(current, details) {
      return toSettingsResult(await commands.setDiscussionDetails(current, details));
    },
    async setAi(current, ai) {
      return toSettingsResult(await commands.setAi(current, ai));
    },
    async setKeys(current, changes) {
      return toSettingsResult(await commands.setKeys(current, [...changes]));
    },
    async moveSettings(current, path) {
      return toSettingsResult(await commands.moveSettings(current, path));
    },
    async setServerAnswer(current, answer) {
      return toSettingsResult(await commands.setServerAnswer(current, answer));
    },
    async setServerSwitch(current, server, on) {
      return toSettingsResult(await commands.setServerSwitch(current, server, on));
    },
    async setAddedServers(current, added) {
      return toSettingsResult(await commands.setAddedServers(current, [...added]));
    },
    async setAgent(current, agent) {
      return toSettingsResult(await commands.setAgent(current, agent));
    },
  };
}

function createTauriStops(): Pick<
  ChunkSource,
  "listStop" | "continueOperation" | "abortOperation" | "pushMergedBranch" | "closeEndedMerge"
> {
  return {
    async listStop() {
      return converted(toResult(await commands.listStop()), toListing);
    },
    async continueOperation() {
      return toResult(await commands.continueOperation());
    },
    async abortOperation() {
      return toResult(await commands.abortOperation());
    },
    async pushMergedBranch() {
      return toResult(await commands.pushMergedBranch());
    },
    async closeEndedMerge() {
      await commands.closeEndedMerge();
      return { ok: true, value: null };
    },
  };
}

export function createTauriSource(): ChunkSource {
  return {
    async loadFile(path) {
      return converted(toResult(await commands.loadFile(path)), toDomain);
    },
    async finishFile({ path, text, diskVersion }) {
      return toResult(await commands.finishFile(path, text, diskVersion));
    },
    async saveFile({ path, text, diskVersion }) {
      return toResult(await commands.saveFile(path, text, diskVersion));
    },
    async resetFile(path, diskVersion) {
      return toResult(await commands.resetFile(path, diskVersion));
    },
    async describeFile(path) {
      return converted(toResult(await commands.describeFile(path)), toSides);
    },
    async takeSide(path, side, diskVersion) {
      return toResult(await commands.takeSide(path, side, diskVersion));
    },
    ...createTauriStops(),
    ...createTauriSettings(),
  };
}

export function createTauriServerHost(): ServerHost {
  return {
    context: () => commands.serversContext(),
    async start(command, onEvent) {
      const events = new Channel<HostEvent>(onEvent);
      return toStartReply(
        await commands.startServer(
          { ...command, args: [...command.args], folders: foldersDto(command.folders) },
          events,
        ),
      );
    },
    send(run, message) {
      void commands.sendToServer(run, message);
    },
    stop: (run) => commands.stopServer(run),
    findProgram: (program, project, folders) =>
      commands.findProgram(program, project, foldersDto(folders)),
    projectFiles: (paths) => commands.projectFiles([...paths]),
  };
}

export function readClipboard(selection: ClipboardSelection): Promise<string | null> {
  return commands.readClipboard(selection);
}

function foldersDto(folders: ProgramFolders): ProgramFoldersDto {
  return { project: [...folders.project], home: [...folders.home] };
}

// JSON.stringify writes NaN and ±Infinity as `null` (ECMA-262 SerializeJSONProperty); the app's
// `f64` field rejects `null`, so the whole entry would be lost.
export function forwardLog(entry: LogEntry): Promise<void> {
  const fields = Object.fromEntries(
    Object.entries(entry.fields).map(([key, value]): [string, LogValue] => [
      key,
      typeof value === "number" && !Number.isFinite(value) ? String(value) : value,
    ]),
  );
  return commands.log({ level: entry.level, event: entry.event, fields });
}
