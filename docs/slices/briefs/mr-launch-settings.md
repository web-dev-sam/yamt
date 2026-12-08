# Slice MrLaunchSettings — the AI switch in the settings file and the last-project file (yamt-settings)

Feature: Dock / app-menu start and the AI switch (request `docs/slices/request-mr-review-launch.md` part D rules 1, 5;
design `docs/slices/briefs/mr-launch-design.md` option A, decisions 4 and 7; proposed plan §2 #210, RK82, RK83). First
slice of this part; `MrLaunchShell` starts once it has landed.

## Target

Owned: `crates/settings/src/**` (new: `last_project.rs`), `crates/settings/tests/**` (new: `ai.rs`,
`last_project.rs`), `crates/settings/AGENTS.md`.

Read-only: everything else — `src-tauri/**` (the shell slice calls you), `frontend/**`, `docs/**`, `.omp/skills/**`
(the design's §3.3 lists what the docs keeper writes), `Cargo.lock` (no dependency is added).

Non-goals: who calls `set_ai`, `remember_project`, `last_project` and when (shell slice); what a launcher start does
with the answer; checking that a remembered root still exists or is a repository (shell slice); keeping more than one
project (request non-goal: no recent-projects list); the window's words.

## Contract

Sourced facts, given (design §1.4): `StoredSettings` is one serde for the file and the IPC, with no `serde(default)` on
the struct — specta-serde 0.0.12 would export every field optional (`crates/settings/src/lib.rs:95-115`, comment at
`:109-110`); `DiscussionDetails` is the pattern for a switch (`lib.rs:70-91`: `#[default]`, `name()` = the serde
spelling); a file key is read by `file.rs` `entry` (missing → `Default`, wrong → `Error::Broken` naming the key,
`file.rs:131-141`) and written by `Loaded::entries` only when not the default (`file.rs:59-62`); `change` re-reads,
edits one entry, writes (`lib.rs:324-335`); `file::write_text` writes `<file>.<pid>.tmp` then renames it over the end
of the symlink chain, creating the folder (`file.rs:155-178`).

Fixed (add-only) — `yamt-settings`, `lib.rs`:

```rust
/// The AI agent switch (plan §2 #210): every window started while it is `On` answers review comments with the AI in its
/// range windows and passes it to the changes windows its merge-request page opens. Off by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum Ai {
    #[default]
    Off,
    On,
}

impl Ai {
    /// The spelling in the settings file.
    #[must_use]
    pub fn name(self) -> &'static str; // "off" | "on"
}

pub struct StoredSettings {
    // … the six fields as today, then:
    pub ai: Ai, // file and IPC key "ai"; no serde attribute needed
}

/// Replaces `ai`; `Off` removes the key from the file.
pub fn set_ai(places: &Places, current: &StoredSettings, ai: Ai) -> Result<SettingsRead, Error>;

pub use crate::last_project::{last_project, remember_project};
```

`last_project.rs` (new; the data folder's one file of this crate):

```rust
/// Remembers `root` — a repository's absolute root as text — as the project the last yamt window opened:
/// `<folder>/last-project`, the root and a newline, written through `file::write_text` (last write wins).
pub fn remember_project(folder: &Path, root: &str) -> Result<(), Error>;

/// The root `remember_project` wrote last; `Ok(None)` when there is no such file. A file whose line (without its
/// trailing newline) is empty or not an absolute path is `Error::Broken`; an unreadable one `Error::ReadFailed`.
pub fn last_project(folder: &Path) -> Result<Option<String>, Error>;
```

File key `"ai"`: `"on"` written only when `On`; absent → `Off`; any other value → `Error::Broken` (`` `ai`: … ``) and
nothing written, like `discussionDetails`.

## Change

1. `Ai` and `StoredSettings.ai` in `lib.rs`; `file.rs`: the `AI` key constant, `parsed` reads it through `entry`,
   `Loaded::entries` writes it only when `On`; `set_ai` through `change`.
2. `last_project.rs`: the file name a `const` next to its user; `remember_project` → `write_text`; `last_project` →
   `fs::read_to_string`, `NotFound` → `Ok(None)`, trim one trailing `\n`/`\r\n`, check absolute (`Path::is_absolute`).
3. Tests (integration, temp folders, `tests/config/` helpers as the other files use them) — `tests/ai.rs`:
   `a_file_without_ai_reads_as_off_and_off_is_not_written` (read leaves the text byte-identical; `set_ai(On)` then
   `set_ai(Off)` leaves no `ai` key), `ai_on_is_written_and_read_back` (`"ai": "on"` in the file; `read` gives `On`;
   `stored_at_start` gives `On`), `an_unknown_ai_value_is_broken_and_nothing_is_written`, `ai_crosses_the_ipc_spelled_as_in_the_file`
   (`serde_json` of `Ai` and of `StoredSettings` → `"ai": "off"|"on"`, read back; `name()` equals the spelling),
   `unknown_entries_are_kept` for a set_ai change. `tests/last_project.rs`: `nothing_is_remembered_before_the_first_window`,
   `the_last_root_written_is_the_one_read` (two roots, the second read), `remembering_creates_the_folder`,
   `a_relative_or_empty_line_is_broken`, `a_crlf_line_reads_as_its_root`.
4. `AGENTS.md`: the new type, operation and file (the crate now also owns `<data_dir>/yamt/last-project`).

`lib.rs` is already over 400 lines (RS6) with its unit tests: put the new tests in `tests/`, not in `lib.rs`.

## Acceptance

- `cargo test -p yamt-settings` passes with the tests above; `cargo clippy -p yamt-settings --all-targets -- -D warnings`
  clean; `just arch-check` ok (no new dependency).
- `just mutants HEAD` in your workspace: no survivor on a changed line, or each kept with its reason.
- Evidence: the test run's summary lines; for `ai_on_is_written_and_read_back`, the written file's text.

## Skills

`skill://rust-conventions`, `skill://ipc-contract` (a type crossing the IPC; the bindings are regenerated by the
orchestrator after the shell slice), `skill://risk-register` (RK82, RK83 as proposed in the design §3.2),
`skill://verification`.
