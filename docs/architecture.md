# 3-way merge tool — technical architecture

Companion to `docs/plan.md` (decisions, milestones, risks). That file is the
_what and why_; this one is the _how_: repository shape, module boundaries, contracts,
algorithms, toolchain, gates. Written so that every boundary here can be turned into a
lint, a test, a hook, or a skill — see `docs/ai-system.md`.

Decisions resolved since the plan: **frontend chrome = Vue 3**; **all AI tooling lives in
the repo under `.omp/`**; **one model tier (Opus) for every role**.

Name: `yamt`. Repository: `~/Projects/yamt`.

## 0. Core visions — every technical decision is derived from one of these

1. **Readable by the product owner.** TS-proficient, Rust beginner. Clever is a defect;
   a construct needs a reason a beginner can follow. Names and structure replace comments.
2. **One source of truth per fact.** Types generated, not mirrored; state owned by exactly
   one layer (§5.1); palette, gap constant, decisions — each lives in one place.
3. **Boundaries are enforced, not described.** Every rule in this document names its
   detector (lint, test, hook); a rule without one is temporary.
4. **Illegal states don't compile.** Branded line spaces, constructive ranges, exhaustive
   matches, sum types over flag bags — on both sides of the IPC.
5. **Small surface, boring design.** No abstraction without two concrete users; no
   dependency the stdlib or an already-chosen library covers; v0 scope stays v0.

When two visions conflict, the lower number wins. The orchestrator cites the vision when it
records a technical decision; a decision that cites none is a question for the human.

---

## 1. Repository layout

```
yamt/
├─ Cargo.toml                 workspace: members = crates/*, src-tauri
├─ justfile                   the ONLY task runner; CI runs `just check`
├─ rust-toolchain.toml        pinned stable
├─ deny.toml                  cargo-deny (licenses, bans, advisories)
├─ AGENTS.md                  ≤ 25 lines, points at skills (see ai-system doc)
├─ .omp/                      agents, skills, hooks, config.yml, GUARDRAILS.md
├─ docs/
│  ├─ plan.md                 moved from Desktop; decision record lives here
│  ├─ architecture.md         this file
│  └─ slices/SLICES.md        orchestrator's durable work board
├─ crates/
│  ├─ merge-core/             pure diff3 chunk model and the 2-way compare (plan §2 #95). NO I/O, NO git, NO tauri
│  ├─ gitio/                  git subprocess layer. NO merge logic
│  ├─ session/                MergeSession state machine; depends on merge-core + gitio
│  ├─ cli/                    headless binary (M0): classify / scan / golden / fixture / compare tooling
│  ├─ conflict-repo/          test-only: scripted conflict repos for gitio + session tests (dev-dependency)
│  ├─ settings/               the per-user settings file (theme — ten names, plan §2 #102 —, changed keys, its location). NO tauri, NO git
│  ├─ lsp-host/               starts language servers and frames their messages (plan §2 #70). NO yamt-*, NO tauri
│  └─ compare/                the `yamt --diff` window's stored tabs (plan §2 #97). Depends on merge-core only; NO tauri, NO git
├─ src-tauri/                 Tauri shell: commands + DTO export + DMABUF guard. Depends on session, settings, lsp-host, compare, range, review, reviewed, agent, merge-requests, local-merge
├─ frontend/
│  ├─ package.json            pnpm; Vite + Vue 3 + TS strict
│  ├─ src/
│  │  ├─ ipc/                 ChunkSource interface; tauri.ts (createTauriSource); fixture.ts
│  │  │  └─ bindings.ts       GENERATED from Rust (tauri-specta). Never hand-edited
│  │  ├─ model/               pure TS, framework-free: chunk state, scroll map, apply math
│  │  ├─ editor/              CodeMirror integration; exports ONLY MergeController and CompareController (plan §2 #96)
│  │  ├─ connectors/          pure geometry → SVG path strings
│  │  ├─ ui/                  Vue components + one store. Never imports @codemirror/*
│  │  └─ main.ts              wiring: the merge root (source, store, App) or, for `yamt --diff`, the compare root (plan §2 #94)
│  └─ fixtures/               golden/<case>.json: the engine's output per golden (`just fixtures`); compare/<case>.json (the compare window's cases); sample/ for `just smoke-cli`
├─ tests/golden/<case>/       base.<ext> local.<ext> remote.<ext> expected.json README.md  (real conflicts from public projects, plan §2 #26)
├─ tests/compare/<case>/      left.txt right.txt: the compare window's fixture pairs (`yamt-cli compare`, plan §2 #95)
├─ crates/range/              yamt-range: the `--diff=<a>..<b>` range, its changed files and texts, the pair lock (§3.8)
├─ crates/review/             yamt-review: the range window's threads (`threads.json`) and posting to GitLab through glab (§3.8)
├─ crates/reviewed/           yamt-reviewed: the range window's Reviewed marks per review and their kept texts (§3.8)
├─ crates/pipe/               yamt-pipe: the process core language servers and the AI share (§3.8)
├─ crates/agent/              yamt-agent: the AI's temporary checkout and its `omp acp` process (§3.8)
├─ crates/merge-requests/     yamt-merge-requests: the GitLab project's open merge requests through glab (people, labels, pictures' addresses), opening one's changes, job pages, resolving one, re-requesting a review, searching, adding and removing its people, reading its description (§3.9)
├─ crates/local-merge/        yamt-local-merge: the merge of a merge request yamt starts in the user's checkout, its record, Abort's restore, the push (§3.10)
├─ tests/glab/<scenario>/     the fake glab's answers (scripts/fake-glab/glab), pinned to scripts/range-repo.sh's ids
└─ tests/agent/<case>/        the fixture agent's diff pairs
```

Two toolchains, one entry point: `just check` runs every gate below (§8).

---

## 2. Dependency direction

````mermaid
graph LR
  subgraph Rust
    core[merge-core]
    gitio[gitio]
    session[session] --> core
    session --> gitio
    cli[cli] --> session
    cli --> core
    tauri[src-tauri] --> session
    tauri --> settings[settings]
    tauri --> lsphost[lsp-host]
    tauri --> compare[compare]
    compare --> core
  end
  tauri -. generates .-> bindings[ipc/bindings.ts]
  subgraph Frontend
    bindings --> ipc[ipc/]
    editor[editor/] --> ipc
    editor --> connectors[connectors/]
    ui[ui/] --> editor
    ui --> ipc
    main[main.ts] --> ui
    main --> ipc
  end
```

The range window adds (plan §2 #104, #109, #110, #117, #195): `gitio, merge-core ◄── range ◄── review ◄── src-tauri`;
`gitio, merge-core, range ◄── reviewed ◄── src-tauri`;
`pipe ◄── lsp-host`; `gitio, pipe, range ◄── agent ◄── src-tauri`; `settings` gains the `agent` entry. The
merge-request page adds (plan §2 #129): `gitio, range ◄── merge-requests ◄── src-tauri`, `merge-core` too for the conflict count (#208; `review`, `session` and `local-merge` only as its
dev-dependencies); resolving a merge request's conflicts adds `gitio ◄── local-merge ◄── src-tauri` (§3.10). In the window:
`jsonrpc/` imports no `src/` module; `lsp/` and `agent/` reach it only through `jsonrpc/index.ts`; `agent/` imports only
the `ipc/` and `jsonrpc/` indexes and is built only in `main.ts`; the range root (`Range*.vue`, `range*.ts`, the AI views)
never imports the merge or compare roots or `lsp/` (PM9); `mergeRequests/` (the page's pure core) imports no other `src/`
module, as `search/`; the shared page files (`ui/MergeRequest*`, `ui/mergeRequest*`, `ui/CiStatus*`) import no window
root and nothing from `lsp/` (PM10).

Rules (each one is enforced, not advised — §8 says by what):

| rule                                                                                                                                                         | enforced by                                                                                                                     |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------- |
| `merge-core` has no `std::process`, `std::fs`, `tokio`, `tauri`, `serde_json`                                                                                | clippy `disallowed_methods`/`disallowed_types` + no such deps in `Cargo.toml` (cargo-deny `bans` wildcard check per crate)      |
| `gitio` contains no diff logic (never depends on `merge-core`)                                                                                               | workspace `Cargo.toml` graph; `cargo tree -e normal -p gitio` must not list merge-core (just recipe)                            |
| `src-tauri` depends only on `session`, `settings`, `lsp-host`, `compare`, `range`, `review`, `reviewed`, `agent`, `merge-requests`, `local-merge` + tauri crates; command bodies ≤ 15 lines (thin); `settings` and `lsp-host` depend on no `yamt-*` crate and not on tauri; `compare` depends on `merge-core` only among `yamt-*` and not on tauri; `merge-requests` depends on `range`, `gitio` and `merge-core` only among `yamt-*` and not on tauri; `reviewed` depends on `range`, `gitio` and `merge-core` only among `yamt-*` and not on tauri; `local-merge` depends on `gitio` only among `yamt-*` and not on tauri | `scripts/arch-check.sh` (yamt-app's, yamt-settings', yamt-lsp-host's, yamt-compare's, yamt-merge-requests', yamt-reviewed's and yamt-local-merge's direct deps); reviewer rule |
| `ui/**` never imports `@codemirror/*`, `@tauri-apps/*`, `editor/internal/**`, `model/**` directly (only `ipc/` talks to the app)                             | oxlint `no-restricted-imports` in a per-directory `overrides` block (`/**` globs); `frontend/scripts/fences.test.ts`            |
| `model/**` and `connectors/**` import nothing from `vue`, `@vueuse/*`, `editor/`, `ui/`, `@tauri-apps/*`; `editor/**` imports nothing from `vue`/`@vueuse/*` | oxlint `no-restricted-imports` overrides; `import/no-cycle` globally                                                            |
| The compare window's root (`ui/Compare*.vue`, `ui/compare*.ts`, `ui/useCompare*.ts`: every compare-only file carries the prefix) never imports `ui/store.ts`, `ui/App.vue` or `lsp/` (plan §2 #94) | `frontend/scripts/windowFence.ts` PM7 (called by `fences.ts`) + its failing-path test |
| The merge-request page's shared files (`ui/MergeRequest*`, `ui/mergeRequest*`, `ui/CiStatus*`) never import a window root (`store.ts`, `App.vue`, `compareStore.ts`, `CompareApp.vue`, `rangeStore.ts`, `RangeApp.vue`) or `lsp/` (plan §2 #128) | `frontend/scripts/windowFence.ts` PM10 (called by `fences.ts`, with PM7 and PM9) + its failing-path test |
| Only `ui/linuxPaste.ts` reads the clipboard through WebKit: no other file reads a `clipboardData` or calls `navigator.clipboard.read`/`readText` (plan §2 #99) | `frontend/scripts/clipboardFence.ts` PM8 (called by `fences.ts`) + its failing-path test |
| `ipc/bindings.ts` is generated and byte-identical to `cargo run -p yamt-app --features bindings --bin export-bindings` output                                | `just bindings-check` diff in CI; hook blocks `edit`/`write` on the path                                                        |
| No `unwrap`/`expect`/`panic!` outside tests in Rust                                                                                                          | clippy `unwrap_used`, `expect_used`, `panic` = deny; `#[cfg(test)]` allowed                                                     |
| No `any`, no non-null assertions, no `as` casts outside `ipc/fixture.ts`                                                                                     | oxlint `no-explicit-any`, `no-non-null-assertion`, `consistent-type-assertions: never` (override for the fixture parser)        |
| Every `switch` over a union is exhaustive; every Rust `match` over a domain enum lists all variants                                                          | oxlint type-aware `switch-exhaustiveness-check`; clippy `wildcard_enum_match_arm = deny`                                        |
| No magic numbers                                                                                                                                             | oxlint `no-magic-numbers` (ignore `0, 1, -1`); Rust: reviewer rule, constants in `merge_core::Options` and module-level `const` |
| Line numbers of different spaces never mix                                                                                                                   | Rust newtypes `BaseLine`/`LocalLine`/`RemoteLine`, `LeftLine`/`RightLine` for the compare; TS brands applied in `ipc/` (§4)     |

---

## 3. Rust crates

### 3.1 `merge-core` — the IP

```rust
#![forbid(unsafe_code)]

/// 0-based line index in one specific document's line space. Newtypes so that a
/// base-space line can never be passed where a local-space line is expected.
pub struct BaseLine(pub u32);
pub struct LocalLine(pub u32);
pub struct RemoteLine(pub u32);

/// Constructive range: `start` + `len`, so an inverted range cannot be built.
pub struct LineRange<L> { pub start: L, pub len: u32 }
impl<L> LineRange<L> { pub fn end(&self) -> L; pub fn is_empty(&self) -> bool; }

pub enum ChunkKind { LocalOnly, RemoteOnly, BothSame, Conflict }

pub struct ChunkId(pub u32);  // index, stable for the file's lifetime

pub struct Chunk {
    pub id: ChunkId,
    pub kind: ChunkKind,
    pub base: LineRange<BaseLine>,     // may be empty (pure insertion)
    pub local: LineRange<LocalLine>,
    pub remote: LineRange<RemoteLine>,
}

pub struct Options { pub gap: u32 }
pub const DEFAULT_GAP: u32 = 1;   // tuned by goldens; the only tuning constant

pub fn compute_chunks(base: &str, local: &str, remote: &str, opts: &Options) -> Vec<Chunk>;

/// Expected merge text when every non-Conflict chunk is applied — used by tests and
/// by `cli classify` to cross-check against `git merge-file`.
pub fn apply_non_conflicting(base: &str, local: &str, remote: &str, chunks: &[Chunk]) -> String;
````

The chunk types (`BaseLine`, `LocalLine`, `RemoteLine`, `LineRange`, `ChunkKind`, `ChunkId`,
`Chunk`) derive `serde::Serialize` + `specta::Type` and cross the IPC as they are; `session` and
`src-tauri` reuse them instead of mirroring them (plan §2 #25). `apply_non_conflicting` keeps a
`Conflict` chunk's base lines (the result starts from base, plan §2 #9).

Algorithm (plan §4), made precise:

1. `d1 = diff(base, local)`, `d2 = diff(base, remote)` via `imara-diff` (histogram, then its
   `postprocess_lines` hunk placement; interned lines with terminators so a missing trailing
   newline is a real difference). Lines are split on `\n` only; `\r` stays in the line content,
   so CRLF↔LF shows up as a change, exactly as git sees it.
2. Each hunk → `{ base: LineRange, side: LineRange }`. Both lists are sorted by `base.start`.
3. Sweep: merge all hunks (both sides) in base order into regions. Open a region at the first
   hunk; absorb the next hunk if `next.base.start <= region.base.end + gap`. Two zero-length
   insertions at the same base line **always** merge (they are the classic add/add conflict).
4. For each region: side ranges are not the union of hunk side ranges — they are the base
   endpoints mapped through that side's edit script (`map_base_to_side(script, line)`), so a
   region that only one side touched still has a correct, possibly identical, range on the other
   side. This is what makes connectors and scroll anchors trivial.
5. Kind: hunks from one side only → `LocalOnly`/`RemoteOnly`; both → compare the side texts of
   the region; equal → `BothSame`, else `Conflict`.

Invariants (property-tested with `proptest`):

- chunks sorted by `base.start`, pairwise disjoint in base space, same for local and remote.
- when yamt finds no `Conflict` chunk **and** `git merge-file -p --diff-algorithm=histogram`
  exits 0, `apply_non_conflicting` `==` git's output (the CLI test harness shells out to git;
  `merge-core` itself never does). Equality on every triple yamt calls conflict-free is not
  achievable: imara-diff and git's xdiff place ambiguous runs of repeated lines differently, so
  the two can disagree on _whether_ a region conflicts. yamt applies nothing on its own
  (plan §2 #9), so such a region is still reviewed by the user; the test prints how often each
  side disagrees.
- for any triple, every non-Conflict chunk's text on the "other" side equals the base text
  of that region (otherwise it is by definition a conflict).
- `local == base` ⇒ every chunk is `RemoteOnly`; `local == remote` ⇒ no `Conflict`.
- `base == ""` (add/add) with `local` and `remote` both non-empty ⇒ exactly one chunk, base range
  empty at line 0, `Conflict` unless `local == remote` (then `BothSame`).
- reconstruction: base with each chunk's base range replaced by its local lines `==` local,
  byte for byte; same for remote (proves the side-range mapping of step 4).

**Word changes** (plan §2 #30, #31): `pub fn word_changes(base, local, remote, chunks: &[Chunk]) -> Vec<WordChanges>`,
one per chunk in order; each side is compared with base on its own, line by line
(`line_pairs.rs`, `word.rs`, tokens in `token.rs`):

1. anchors — the chunk's lines diffed with all whitespace removed (imara-diff histogram), so a
   re-indented line pairs with its original; exact line equality is not a separate anchor;
2. gaps between anchors — base and side lines paired in order by shared words (Dice ≥
   `MIN_SHARED_PERCENT` = 50; wordless lines by their symbols; a maximum-sum table, at most
   `MAX_GAP_COMBINATIONS` cells, above it the gap's side lines are new);
3. inside each pair — a token diff (word runs, whitespace runs, single other characters).

Output per side, `SideWordChanges<L> { changed: Vec<InlineRange<L>>, removals: Vec<Removal<L>> }`:
`changed` = side text not in base (an unpaired side line whole; ranges on one line separated only by
whitespace joined), `removals` = `Removal<L> { at: InlinePoint<L>, text: String }`, the zero-width
places where base text the side removed would sit (inside a pair, or one per run of unpaired base
lines with nothing new in their place) with that base text, line breaks as `\n`, never empty;
removals meeting at one place join in base order (plan §2 #73).
`InlineRange<L> { line, start, len }` and `InlinePoint<L> { line, column }` stay on one line, columns
in UTF-16 code units (the unit of JavaScript strings and CodeMirror positions). A side whose chunk
text or base text is empty gets nothing (the block tint says it all). Pure.

**2-way compare** (plan §2 #93, #95; `compare.rs`): `pub fn compare(left: &str, right: &str) -> Vec<Difference>` for the
`yamt --diff` window. One `compute_chunks(left, left, right, &Options { gap: COMPARE_GAP })` (`COMPARE_GAP` = 0: one
difference per hunk, as WebStorm's 2-way; with `local == base` every chunk is `RemoteOnly`, `chunk.base` the left
range, `chunk.remote` the right), then the word step's `side_word_changes` once per direction: the right against the
left lines, the left against the right lines. `Difference { left: LineRange<LeftLine>, right: LineRange<RightLine>,
words: DifferenceWords { left: SideWordChanges<LeftLine>, right: SideWordChanges<RightLine> } }` (an empty range is
an insertion point); `LeftLine`/`RightLine` are line spaces of their own. Property-tested in `tests/compare.rs`
(rebuilding the right from the left, sorted and disjoint, `compare(t, t)` empty, equal to `compute_chunks(l, l, r, gap
0)`); the line-text generators are shared with the word tests (`tests/texts/`). Measured (release): two 8 MiB texts
with 50 scattered edits 0.10 s, every line different 1.0 s.

**Text rule and line counts** (plan §2 #208; `text.rs`, `count.rs`): `pub fn is_binary(bytes) -> bool` (a NUL in the
first 8000 bytes, git's `FIRST_FEW_BYTES`) and `pub fn decode_texts(sides: [Vec<u8>; 3]) -> Result<[String; 3],
WhyNotText>` (`Binary` when any side is, else `TooLarge` when any is over `MAX_TEXT_BYTES` 8 MiB, else `NonUtf8`; the
order of the sides kept) are the one text rule of the merge window (session maps it, §3.3) and of the conflict count
(§3.9). `pub fn line_counts(chunks: &[Chunk]) -> LineCounts` counts one file as the merge window shows its chunks:
`LineCounts { added, deleted, conflicting }` (Serialize + Type, crosses the IPC); a `LocalOnly`/`RemoteOnly`/`BothSame`
chunk adds its changed side's lines (`BothSame` once) to `added` and its base lines to `deleted`, a `Conflict` chunk
`local.len + remote.len` to `conflicting`; every sum saturates (`LineCounts::saturating_add`, the one sum, also used
across files). Property-tested in `tests/counts.rs`: swapping local and remote changes nothing, three equal sides count
nothing, `local == remote` has no conflict lines, and without conflicts `added − deleted` is
`apply_non_conflicting`'s line delta (the triple generator `tests/texts/triple.rs` is shared with the word tests).

### 3.2 `gitio` — subprocess only

```rust
pub struct Repo { root: PathBuf, git: PathBuf /* resolved `git` */ }

pub struct Oid(String);                    // 40 or 64 hex chars; Oid::parse, as_str; Hash (a key of yamt-merge-requests' `MergedPairs`)
pub enum Stage { Base, Local, Remote }     // index stages 1, 2, 3 — no stage 0 or 4 can be built
pub struct StageEntry { pub mode: u32, pub oid: Oid, pub stage: Stage, pub path: PathBuf }
impl StageEntry { pub fn is_regular_file(&self) -> bool; }   // mode type bits 0o100000 (git S_IFREG): not a link or a submodule

impl Repo {
    pub fn discover(cwd: &Path) -> Result<Repo>;                 // rev-parse --show-toplevel
    pub fn root(&self) -> &Path;
    pub fn unmerged(&self) -> Result<Vec<StageEntry>>;            // ls-files -u -z
    pub fn blob_reader(&self) -> Result<BlobReader>;              // cat-file --batch, long-lived
    pub fn local_blob_reader(&self) -> Result<BlobReader>;        // the same with GIT_NO_LAZY_FETCH=1: a blob a partial clone lacks → Error::BlobMissing, never fetched (the conflict count, #208)
    pub fn restore_stages(&self, entries: &[StageEntry]) -> Result<()>; // update-index -z --index-info
    pub fn checkout_merge(&self, path: &Path) -> Result<()>;      // checkout -m -- <path>
    pub fn add_paths(&self, paths: &[&Path]) -> Result<()>;       // add -- <paths> (one call for a batch)
    pub fn resolve_with(&self, entry: &StageEntry) -> Result<()>; // update-index --index-info: one stage-0 record replaces every stage
    pub fn remove_paths(&self, paths: &[&Path]) -> Result<()>;    // update-index --force-remove -- <paths>
    pub fn checkout_from_index(&self, path: &Path) -> Result<()>; // checkout-index -u --force -- <path> (links, exec bit, filters, fresh stat)
    pub fn index_records(&self, path: &Path) -> Result<Vec<u8>>;  // ls-files -s -z -- <path>: opaque snapshot before a take
    pub fn restore_index_records(&self, path: &Path, records: Vec<u8>) -> Result<()>; // puts that snapshot back (or --force-remove when empty)
    // what git wrote at start (plan §2 #53)
    pub fn version(&self) -> Result<GitVersion>;                  // `git version` (Apple and Windows suffixes parsed)
    pub fn attributes(&self, paths: &[&Path]) -> Result<Vec<MergeAttributes>>; // check-attr -z --stdin conflict-marker-size merge working-tree-encoding
    pub fn merge_config(&self) -> Result<MergeConfig>;            // config -z --get-regexp: merge.default + configured merge.<name>.driver names
    pub fn hash_objects(&self, paths: &[&Path]) -> Result<Vec<Oid>>; // hash-object --stdin-paths (clean filters per path)
    pub fn merge_file(&self, scratch: &Path, base: &[u8], local: &[u8], remote: &[u8], options: &MergeFileOptions) -> Result<Vec<u8>>; // merge-file -p; exit 0..127 = conflict count
    pub fn submodule_head(&self, path: &Path) -> Result<Option<Oid>>; // rev-parse HEAD inside a checked-out submodule
    // the sides' names (plan §2 #50, #62)
    pub fn commit_named(&self, name: &str) -> Result<Option<Oid>>; // rev-parse --verify --quiet <name>^{commit}; missing → None
    pub fn branches_at(&self, commit: &Oid) -> Result<Vec<Vec<u8>>>; // for-each-ref --points-at refs/heads refs/remotes, symbolic refs skipped
    pub fn merge_message(&self) -> Result<Option<Vec<u8>>>;        // MERGE_MSG through rev-parse --git-path
    pub fn commit_summary(&self, commit: &Oid) -> Result<CommitSummary>; // log -1 %h %s %B
    pub fn current_branch(&self) -> Result<Option<Vec<u8>>>;      // branch --show-current; detached (empty output) → None
    // what git is doing (plan §2 #85, #91; operation.rs, sequence.rs, todo.rs): git's `wt_status_get_state` order plus a squash merge
    pub fn stop(&self) -> Result<Stop>;                            // Stop { operation: Option<Operation>, head }; state files through one batched rev-parse --git-path, refs through rev-parse --verify
    // Abort and Continue (plan §2 #88, #89; abort_continue.rs): git's own command per operation, no deadline, the user's locale, stdin closed
    pub fn abort(&self, operation: &Operation) -> Result<()>;       // merge/rebase/cherry-pick/revert/am --abort, a squash merge reset --merge; a refusal is GitFailed with git's stderr
    pub fn continue_operation(&self, operation: &Operation) -> Result<GitRun>; // GIT_EDITOR=: (git keeps its prepared message); GitRun { succeeded, output } (stdout then stderr)
    pub fn rerere_tracked(&self) -> Result<Option<Vec<PathBuf>>>;  // MERGE_RR's paths (`--git-path`); None while rerere is not enabled (rerere.c `is_rerere_enabled`) or nothing is recorded (plan §2 #90)
    // the merge-request page (plan §2 #129, #130, #132)
    pub fn remote_urls(&self) -> Result<Vec<RemoteUrl>>;          // config -z --get-regexp ^remote\..*\.url$ (one reader with merge_config, `config_entries`); RemoteUrl { name, url } bytes, config order
    pub fn fetch_without_refs(&self, remote: &str, refspecs: &[&str], timeout: Duration) -> Result<(), String>; // fetch --no-tags --no-write-fetch-head --no-recurse-submodules --no-auto-maintenance --refmap= --quiet --end-of-options: no ref, no FETCH_HEAD; GIT_TERMINAL_PROMPT=0, GCM_INTERACTIVE=never, SSH_ASKPASS_REQUIRE=force + SSH_ASKPASS=false (Unix; `refuse_prompts`); killed at `timeout` (FETCH_TIMEOUT 120 s); through `fetch.rs` `stdout_without_prompts`: Err = git's first stderr line, else "git <verb> failed: <status>"
    // the local conflict check (plan §2 #149, #197; ls_remote.rs, objects.rs, merge_tree.rs)
    pub fn remote_refs(&self, remote: &str, patterns: &[&str], timeout: Duration) -> Result<Vec<RemoteRef>, String>; // ls-remote --refs --end-of-options <remote> <patterns> through `stdout_without_prompts`: RemoteRef { name: Vec<u8>, id: Oid }, git's order; nothing fetched or written; Err as fetch_without_refs, or "git ls-remote printed …"
    pub fn missing_commits(&self, ids: &[Oid]) -> Result<Vec<Oid>>; // one cat-file --batch-check (`batch_check`, `%(objecttype)`): the ids missing or not a commit, input order; no lazy fetch
    pub fn merge_tree(&self, first: &Oid, second: &Oid, timeout: Duration) -> Result<MergeOutcome>; // -c attr.tree=<first> -c core.attributesFile= merge-tree --write-tree -z --no-messages <first> <second> with GIT_ATTR_NOSYSTEM=1 (never --quiet: git 2.50.1 answered clean for a real conflict): attributes from <first>'s tree only, never the worktree, global or system file ($GIT_DIR/info/attributes still applies; git < 2.43 ignores attr.tree); exit 0 Clean, exit 1 with empty stderr Conflicts with the stages it lists after the tree id (`entry.rs` `parse_unmerged`, `ls-files -u -z`'s records; git also exits 1 for a commit it cannot find, with stderr), else GitFailed; output not in that shape → UnexpectedOutput; killed at `timeout` → Timeout (`run.rs` `finished_within`); Access::Write, leaves unreferenced objects; no index, worktree or ref; no lazy fetch
    pub fn local_blob_sizes(&self, ids: &[Oid]) -> Result<Vec<Option<u64>>>; // `blob_sizes` with LazyFetch::Refused: a blob the clone lacks → None, never fetched (the conflict count, #208)
    // the merge of a merge request in the user's checkout (plan §2 #138–#143; fetch.rs, branch.rs, push.rs): every network run goes through `fetch.rs` `run_without_prompts`
    pub fn fetch_branches(&self, remote: &str, branches: &[&str], timeout: Duration) -> Result<(), String>; // the same fetch with +refs/heads/<b>:refs/remotes/<remote>/<b> per branch: writes those remote-tracking refs only; the caller refuses a name holding ':'
    pub fn git_path(&self, name: &str) -> Result<PathBuf>;          // rev-parse --git-path <name>
    pub fn is_ancestor(&self, ancestor: &Oid, of: &Oid) -> Result<bool>; // merge-base --is-ancestor: exit 0 true, 1 false, else Err
    pub fn has_tracked_changes(&self) -> Result<bool>;               // status --porcelain=v1 -z --untracked-files=no lists anything
    pub fn checkout_branch_at(&self, branch: &str, commit: &Oid) -> Result<()>; // checkout --quiet -B <branch> <commit>; no deadline
    pub fn checkout_branch(&self, branch: &str) -> Result<()>;       // checkout --quiet --end-of-options <branch> --; no deadline
    pub fn set_upstream(&self, branch: &str, remote: &str) -> Result<()>; // config branch.<b>.remote <remote> + branch.<b>.merge refs/heads/<b> (what --track writes)
    pub fn delete_branch(&self, branch: &str) -> Result<()>;         // branch --quiet -D --end-of-options <branch> (its branch.<b>.* config goes too)
    pub fn move_branch(&self, branch: &str, commit: &Oid) -> Result<()>; // branch --quiet --force --end-of-options <branch> <commit>; refused while checked out
    pub fn reset_keep(&self, commit: &Oid) -> Result<()>;            // reset --quiet --keep <commit>: the checked-out branch; no deadline
    pub fn merge_no_commit(&self, rev: &str) -> Result<GitRun>;       // merge --no-ff --no-commit --end-of-options <rev>; no deadline; a non-zero exit is not an Err (read the stop)
    pub fn push_branch(&self, remote: &str, branch: &str, timeout: Duration) -> Result<(), String>; // push --porcelain --no-follow-tags --recurse-submodules=no --end-of-options <remote> refs/heads/<b>:refs/heads/<b>: never forced; killed at `timeout` (PUSH_TIMEOUT 120 s); Err = the ref's porcelain `!` summary (checked before the exit status), else git's first fatal:/error: line
}
pub enum Operation { Merge { merging }, SquashMerge { merging }, Rebase(Rebase { branch, onto, replaying, redoing_merge, progress, editor_steps_ahead }),
                     CherryPick { picking, progress }, Revert { reverting, progress }, Am { subject, message, progress } }
impl Stop { pub fn id(&self) -> StopId; }                          // the stop's identity: the operation's kind, its ids and HEAD, never progress or the todo (`rebase --edit-todo` is the same stop)
impl BlobReader { pub fn read(&mut self, oid: &Oid) -> Result<Vec<u8>>; }
pub fn merge_tree_supported(version: GitVersion) -> bool;          // --write-tree exists from 2.38 (FIRST_WITH_WRITE_TREE)
pub enum MergeOutcome { Clean, Conflicts { stages: Vec<StageEntry> } } // stages: every conflicted stage in git's order (by path), <first>'s side as stage 2, as `git merge` would leave them in the index; empty for a conflict no file shows (a directory rename, git-merge-tree(1) "MISTAKES TO AVOID")
// objects.rs: `batch_check(ids, fields, LazyFetch)` (pub(crate)) is the one `cat-file --batch-check='%(objectname) <fields>' --buffer` runner, answers in input order (`blob_sizes` with `%(objecttype) %(objectsize)` and LazyFetch::Allowed, `local_blob_sizes` the same with LazyFetch::Refused, `missing_commits` with LazyFetch::Refused); `refuse_lazy_fetch` sets GIT_NO_LAZY_FETCH=1 (git 2.45+; an older git ignores it and fetches), used by `missing_commits`, `merge_tree`, `local_blob_sizes` and `local_blob_reader`
impl Glab {                                                         // glab.rs: PATH lookup (`find`), GLAB_TIMEOUT 20 s per call, NO_COLOR, GIT_TERMINAL_PROMPT=0
    pub fn get(&self, cwd: &Path, args: &[&str]) -> Result<Vec<u8>, String>; // stdout; Err = glab's last stderr line, its exit words or TIMED_OUT
    pub fn post(&self, cwd: &Path, args: &[&str], body: Vec<u8>) -> Result<Vec<u8>, String>; // the same with `body` on stdin; one failure rule with `get` (`printed_or_failure`)
    pub fn send(&self, cwd: &Path, args: &[&str], body: Option<Vec<u8>>) -> HttpCall; // `glab api --include …` (args must hold --include), read by glab/http.rs `http_call` (plan §2 #181)
    pub fn auth_status(&self, cwd: &Path) -> AuthStatus;           // `glab auth status`: LoggedIn | LoggedOut { detail: first line } | Failed { message }
}
pub struct HttpAnswer { pub status: u16, pub body: Vec<u8>, pub glab_line: Option<String> } // glab/http.rs: the status line's code, the body after the first CRLF CRLF, glab's last stderr line
impl HttpAnswer { pub fn reason(&self) -> String; pub fn is_success(&self) -> bool; } // reason: GitLab's string `message` (another `message` as JSON text), else its `error`, else `glab_line`, else "HTTP <status>"; is_success: 2xx
pub enum HttpCall { Answered(HttpAnswer), NotAnswered(String) } // NotAnswered: glab could not run, TIMED_OUT, or no `HTTP/` status line (glab's last line, else "glab printed no HTTP answer")
pub fn first_line(output: &[u8]) -> Option<String>; pub fn last_line(output: &[u8]) -> Option<String>; // the one pair of glab-output helpers (TIMED_OUT the one timeout word); yamt-review's glab calls go through `get`/`auth_status` and its posts through `send`, yamt-merge-requests' through `get`/`post`/`send`/`auth_status`
```

- Every git call: explicit argv, `-c core.quotepath=false`, `LC_ALL=C`, `GIT_OPTIONAL_LOCKS=0`
  for reads, cwd = repo root, timeouts, stderr captured into the error.
- Bytes in, bytes out. No UTF-8 assumptions here; `session` decides.
- Integration tests build real repos in `tempdir` with a scripted conflict (crate
  `yamt-conflict-repo`, `conflict_repo(files)`, shared with `session`'s tests), including
  add/add, delete/modify, and a CRLF file. These tests are the only place `git` runs during `just check`.

### 3.3 `session` — the state machine

```rust
pub struct MergeSession { repo: Repo, stop: Stop /* read at open, plan §2 #85 */, orientation: Orientation /* which git side each pane shows, #86 */, side_names: SideNames /* read at open, #87 */, first_disk_version: DiskVersion, files: Vec<FileState> /* private: captured stages, decoded content, `at_open` (the entry this run found, set once, #66), `seen` (what the disk looked like), `settled` (last disk result + version) */ }

pub enum Eol { Lf, CrLf, Mixed }
pub enum FileStatus { Unresolved, Remembered /* unmerged for git, git rerere's replayed resolution on disk, not reviewed yet, #90 */, Resolved }
pub enum UnsupportedReason { Binary, NonUtf8, TooLarge, LocalDeleted, RemoteDeleted, Symlink, Submodule }

// DTOs (serde::Serialize + specta::Type), see §4
pub struct FileEntry { pub path: String, pub status: FileStatus, pub unsupported: Option<UnsupportedReason> }
pub struct MiddleLine(pub u32);   // a line of the middle pane's starting text
pub struct DiskVersion(pub u32);  // bumped by each settle of the file (plan §2 #53); a session git moved on from hands its highest to the next (`open_after`), so versions never repeat within one run (#1383)
pub enum Middle { Stages { text: String } /* base; "" for add/add */, Disk { text: String }, DiskNotText { found: NotText } }
pub struct MergeChunk { pub chunk: Chunk, pub middle: LineRange<MiddleLine>, pub words: WordChanges, pub waiting: Waiting }
pub enum Waiting { SideLines, Markers { open: String, first: Side, between: Vec<String>, close: String }, AsShown, Remembered } // what Save writes while a side waits (#69): the side applied; git's marker lines copied from the file's first block (`MarkerStyle`, size, labels, diff3 base section; `first`: the pane git's first section is, #86) or a disk block's own; the Result as shown; a rerere-replayed block as shown (#90)
pub struct FileMergeData { pub path: String, pub middle: Middle, pub local: String, pub remote: String,
                           pub deleted: Option<Side>, pub eol: Eol, pub chunks: Vec<MergeChunk>, pub disk_version: DiskVersion }
pub enum DiskResult { Staged, MarkersLeft { conflicts: u32 }, LeftAsIs, StageFailed { message: String } }
pub struct DiskChange { pub path: String, pub result: DiskResult }
pub enum Refreshed { Files(StopList), MovedOn }                    // MovedOn: git is at another stop now, nothing was settled (#89)
pub struct StopList { pub files: Vec<FileEntry>, pub disk_changes: Vec<DiskChange>, pub operation: Option<OperationView>, pub sides: SideNames }
pub enum OperationView { Merge { merging, into }, SquashMerge { merging, into }, Rebase { branch, onto, replaying, progress, editor_steps_ahead },
                         CherryPick { picking, progress }, Revert { reverting, progress }, Am { subject, message, progress } } // names as SideName (#87), progress { step, total }
pub enum Continued { Finished { kind: OperationKind, output: String }, Stopped { message: String } }
pub enum WriteReply { Written { files: Vec<FileEntry> }, ChangedOnDisk { files: Vec<FileEntry>, change: DiskChange } }

impl MergeSession {
    pub fn open(cwd: &Path) -> Result<Self>;                         // reads the stop, decides the orientation, captures every file's stages, decodes its blobs, reads the disk, compares it with what git wrote
    pub fn open_after(cwd: &Path, previous: DiskVersion) -> Result<Self>; // the next stop of one run: disk versions start above `previous` (#1383)
    pub fn refresh_stop(&mut self) -> Result<Refreshed>;             // reads the stop first (another → MovedOn); else settles disk changes (stage or reopen), re-reads `ls-files -u`, the operation as now, the names as at open
    pub fn stop(&self) -> &Stop;
    pub fn highest_disk_version(&self) -> DiskVersion;
    pub fn files(&self) -> Vec<FileEntry>;
    pub fn load(&mut self, path: &str) -> Result<FileMergeData>;     // from the stages (base + compute_chunks), or from the disk (one Conflict per open block)
    pub fn finish(&mut self, path: &str, result: &str, v: DiskVersion) -> Result<WriteReply>; // look first; write worktree, git add, Resolved; on a failed add the worktree is put back
    pub fn save(&mut self, path: &str, text: &str, v: DiskVersion) -> Result<WriteReply>; // finish without git add (#65/#69): look first; skips identical bytes; the own write updates `seen` only, no DiskChange, the disk version stays
    pub fn describe(&mut self, path: &str) -> Result<FileSides>;     // per side: Missing | Text{lines} | Binary/NonUtf8/TooLarge{bytes} | Link{target} | Commit{id}
    pub fn take(&mut self, path: &str, side: Side, v: DiskVersion) -> Result<WriteReply>; // look first; resolve with one side (plan §2 #36): stage 0 first, then worktree; deleted side = git rm
    pub fn reset(&mut self, path: &str, v: DiskVersion) -> Result<WriteReply>;  // look first; restore_stages, then the at-open bytes (`AtOpen::reset_to`, #66); checkout -m only for a link, submodule, other entry or unread file; all or nothing
    pub fn root(&self) -> &Path;
    pub fn remaining(&self) -> usize;
    pub fn operation_kind(&self) -> Option<OperationKind>;          // the stop's operation as read at open
    pub fn abort_operation(&mut self) -> Result<OperationKind>;      // re-reads the stop (none → NoOperation, another → StopMovedOn), then git's abort (#88)
    pub fn continue_operation(&mut self) -> Result<Continued>;       // re-reads the stop, then git's continue; a refusal → GitRefused { message }, nothing settled (#89)
}
```

Edge cases owned here (plan §6 → code):

| case                                                           | handling                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| -------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| no stage 1 (add/add)                                           | `base = ""`; chunk model yields one Conflict                                                                                                                                                                                                                                                                                                                                                                                                                          |
| no stage 2 or 3 (delete/modify)                                | kept side and base text → loads with `FileMergeData.deleted` (that side's text = base, every chunk one-sided; the window shows the kept side read-only with Keep / Delete, plan §2 #47); otherwise `unsupported: LocalDeleted / RemoteDeleted` and the two-button choice. `take`: the kept side's stage 0 + `checkout-index`, or `--force-remove` + delete (#36)                                                                                                      |
| binary (NUL in first 8000 bytes, git's heuristic) or non-UTF-8 | `unsupported: Binary / NonUtf8`; the window shows each side's size and offers take left / take right (`take`, same result as `git checkout --ours/--theirs` + add), plan §2 #36. The rule is merge-core's `decode_texts` (§3.1, shared with the conflict count, #208); `decode.rs` `decode_sides` maps each `WhyNotText` to its `UnsupportedReason`                                                                                                                   |
| line endings                                                   | `Eol` detected on the first of base, local, remote that contains a line break (none → `Lf`): `Lf`, `CrLf`, `Mixed`; `finish` writes text as given by the frontend (frontend joins with the configured separator); `Mixed` is passed through untouched with a UI warning                                                                                                                                                                                               |
| `git add` destroys stages                                      | `stages` captured in `open()`; `reset` replays them                                                                                                                                                                                                                                                                                                                                                                                                                   |
| file > 8 MiB                                                   | `Unsupported(TooLarge)` (`decode_texts`' `TooLarge`, `MAX_TEXT_BYTES`) — CM6 handles it, the webview IPC does not enjoy it; revisit                                                                                                                                                                                                                                                                                                                                   |
| a conflicted file changed on disk (plan §2 #52/#53)            | `refresh_stop()` and each write look at the disk; no marker lines, not text, or gone → staged in one batch; markers left → the view is the disk, one `Conflict` per open block (`markers.rs`, `locate.rs`, `seed.rs`); a write with an old `DiskVersion` or after an unseen change writes nothing and replies `ChangedOnDisk`; a version from before this session (an older stop) → `StopMovedOn`; `finish` never writes through a link or into a folder (`NotAFile`) |
| a file already changed before start                            | `start.rs`: two-sided text is compared with `git merge-file` of the stages (ours/theirs views, any conflict style), other kinds with the stage git leaves through `hash-object`; the merge driver is resolved as git does (attribute, `merge.default`, configured drivers); a differing file starts as `GitOutput` and the first `refresh_stop()` settles it                                                                                                          |
| a resolution git rerere replayed (plan §2 #90)                 | `start.rs`: rerere enabled, the path in `MERGE_RR` (`rerere_tracked`), git's output had conflict blocks, the disk has none → `AtOpen::Remembered`, `Seen::ViewRemembered`: never settled, so never staged at open; `remembered.rs` shows the remembered text as the Result, each block git wrote a `Waiting::Remembered` conflict at the lines `line_map` finds (one text rule with the disk view, `locate::mapped_text`); Mark resolved stages it                    |
| a rebase replays the user's own commit (plan §2 #86/#91)       | `orientation.rs`: `Orientation` from the `Stop`, once per stop: git's theirs on the left only for `Rebase { replaying: Some(_), redoing_merge: None }`; every consumer of git's sides (describe, take, Keep/Delete, names, line ranges) goes through it; disk and index stay in git's order, so Save writes git's own bytes                                                                                                                                           |
| git moved on to another stop (plan §2 #89)                     | every list, Continue and Abort re-reads `Repo::stop()` first; another `StopId` → `Refreshed::MovedOn` / `StopMovedOn`, nothing settled or staged; the app opens the next stop with `open_after`                                                                                                                                                                                                                                                                       |

### 3.4 `cli`

```
yamt-cli classify <base> <local> <remote> [--gap N] [--json]   # chunk table, or the chunks as JSON (§4 `Chunk[]`)
yamt-cli scan [<repo>]                                         # unmerged files + per-file chunk counts or unsupported reason
yamt-cli golden run|update [<dir>]                            # compare / rewrite every case's expected.json (default tests/golden)
yamt-cli fixture <case-dir>                                    # FileMergeData JSON for M1 (`session::merge_data`), same DTO as IPC
yamt-cli compare <case-dir>                                    # { left, right, differences } of <case-dir>/{left,right}.txt (`merge_core::compare`), the compare window's fixtures
```

`cli` uses `merge-core` directly only for pure text work (`classify`, `golden`, `compare`);
everything that touches a repository goes through `session`. A case is
`tests/golden/<case>/{base,local,remote}.<ext>` with the original file extension (so PhpStorm
and the window highlight it), a generated `expected.json` (the chunks; written only by
`just golden-update`), and a `README.md` (source project, license, commits, original path,
how to open it in PhpStorm). `scripts/golden-repo.sh <case> <dir>` builds a git repo holding
that conflict for PhpStorm's own merge window.

M0 acceptance lives here: `just golden` (`golden run`) passes, the `git merge-file` cross-check
(RK13) passes, and the human compares the 10 goldens against PhpStorm once.

### 3.5 `src-tauri`

- `tauri::State<Mutex<Merge>>` (`merge.rs`: `Merge = Held(Box<MergeSession>) | Running(OperationKind) | MovedOn { root,
  highest_disk_version } | Aborted(OperationKind) | Committed { root, offer: PushOffer } | Finished(OperationKind)`,
  plan §2 #88/#89/#141) and
  `tauri::State<Mutex<Host>>` (the language-server host, plan §2 #70), never locked together. `Merge::session()` is the
  one state → error mapping: `Running` → `GitRunning`, `MovedOn` → `StopMovedOn`, `Aborted` → `MergeAborted`,
  `Finished` and `Committed` → `MergeFinished`. Continue and Abort hand the session to a `spawn_blocking` worker (`on_worker`), so the
  main thread never waits on git; the state is `Running` meanwhile. git's refusal puts the session back (`Held`); a
  refusal that says git moved on (`StopMovedOn`, #1440) and a worker panic leave `MovedOn` (the version from before the
  hand-over) and answer `StopMovedOn`, so the window's one `nextStop` lists the stop git is at (#1435, plan §2 note
  after #91).
- Commands (thin, typed with `tauri-specta`; plan §2 #41): `list_stop() -> Result<Listing>` (`Listing = Files { files,
  disk_changes, operation, sides, merge_request } | MovedOn`; in `MovedOn` it first opens the next stop with `open_after`, then lists
  through `refresh_stop`: settles disk changes and re-reads git's unmerged entries, so the marks are git's view, plan
  §2 #49/#53; `operation` is what git is doing now, `sides` both panes' names as read at open, #85/#87;
  `merge_request: Option<MergeView>` is the merge yamt started here, read fresh by `yamt_local_merge::find_live` on
  every list, #140),
  `load_file(path) -> FileMergeData` (`deleted` names the deleted side of a
  deleted-on-one-side text file, whose text is base, #47; `middle` is the stages' base or the disk),
  `finish_file(path, text, disk_version) -> WriteReply`, `save_file(path, text, disk_version) -> WriteReply`
  (`finish_file` without `git add`: the own write updates `seen` only, the disk version stays, plan §2 #65/#69),
  `reset_file(path, disk_version) -> WriteReply` (back to this run's start: the stages captured at open and the
  bytes found at open, `FileState.at_open`, #66/#69),
  `describe_file(path) -> FileSides`, `take_side(path, side, disk_version) -> WriteReply` (plan §2 #36;
  `ChangedOnDisk` when the disk changed first or the version is old, #53), `continue_operation() -> Result<ContinueReply>`
  (`Finished` | `ReadyToPush { branch }` | `Stopped { message }`: git's continue on the worker; `Finished` →
  `Merge::Finished` and the window is destroyed; with a live record of a merge yamt started, `LiveMerge::committed()`
  removes it and the state becomes `Committed { root, offer }` (not ended: the window stays and asks whether to push,
  #141); `Stopped` → `MovedOn`, the window lists the next stop; a refusal is `Git` with git's message, #89),
  `abort_operation() -> Result<AbortReply>` (git's abort for the operation, #88, then, for a merge yamt started, the
  record's restore on the same worker, `AbortReply { leftovers: Vec<Leftover> }`, #140: on success `Aborted` and the
  calling window is destroyed when `leftovers` is empty, which emits no close request, so the page's unsaved-work
  question never runs; with leftovers the window stays to list them; a refusal is `Git` with its message and the
  session stays held), `push_merged_branch() -> Result<PushReply>` (`Committed` only, else `NoOperation`;
  `yamt_local_merge::push` on a `blocking_reply` worker while `Running`; `Pushed` → `Finished` and the window is
  destroyed; `Failed { message }` or a stopped worker → `Committed` again), `close_ended_merge() -> ()` (Keep Local and
  the leftovers' Close: `Committed` → `Finished`; destroys the window when ended, else nothing). The async commands
  destroy the window only when `has_ended()` (`Finished` or `Aborted`). `log(entry)`. No
  `quit_if_done`: the app stays open after the last file (#37); the exit status at close goes through
  `outcome::ending_when_git_is_done` (waits for a running worker, then lists through `refresh_stop`, so it settles disk
  changes and uses git's view, #49; a stop git moved on from counts the new stop's files, staging nothing); after an
  abort it is 1 with `<operation> aborted`, after a finished Continue (or a `Committed` merge) 0 with `<operation>
  finished`, nothing re-read.
- Settings commands (`settings.rs`, plan §2 #57, #60, #163, #210), each given the window's settings in use
  (`current: StoredSettings`) and answering `SettingsRead { path, default_path, stored }`:
  `load_settings(current)`, `set_theme(current, theme)`, `set_antialiasing(current, antialiasing)`,
  `set_discussion_details(current, details)`, `set_ai(current, ai)`, `set_keys(current, changes)`, `move_settings(current, path)`. Each computes `Places` from Tauri's
  path resolver, calls one `yamt_settings` function and applies the returned theme to the native
  window background (`window::show_theme`); no settings state lives in the shell. At start
  `window.rs` `start_settings` reads `stored_at_start` once per window, right after building the app (`open_merge`,
  `open_with_data_folder`), and that one read gives its background, an
  initialization script that sets `<html data-theme>` before the first frame, the AI switch (§ "Start options"), and on Linux
  `font_rendering::apply(antialiasing)` on GTK's own settings (`gtk-xft-antialias`, `gtk-xft-rgba`)
  before the webview exists (WebKitGTK fixes its subpixel layout at start, #60); a changed
  antialiasing or AI switch takes effect at the next start. Three more answer `SettingsRead` for the language servers (plan §2 #67,
  #70, #83): `set_server_answer(current, answer: "start" | "dontStart" | null)` (keyed by the host's repository root, the
  string `servers_context().root` gives; `null` forgets it), `set_server_switch(current, server, on)` (the same root;
  `on: false` adds the server's key to that root's set, `true` removes it, an emptied root goes) and
  `set_added_servers(current, added)`; the file's entry is `languageServers { repositories, off: { <root>: [keys] },
  added: [{ command, fileTypes }] }` (`off` defaults to empty, so a 0.4.0 file reads with nothing off).
- Language-server commands (`servers.rs`, crate `yamt-lsp-host`, plan §2 #70; Rust never parses a server message):
  `servers_context() -> ServerContext { root, process_id }`, `start_server(command: ServerCommand { program, args,
  project, folders }, events: Channel<HostEvent>) -> StartReply` (`Started{run}` | `NotFound{program, searched}` |
  `SpawnFailed` | `OutsideRepository`; events `Message{text}` | `Log{line}` | `Exited{code}`, `Exited` once and last),
  `send_to_server(run, message)`, `stop_server(run)` (signals; the child is killed 2 s later if it has not exited),
  `find_program(program, project, folders: ProgramFolders { project, home }) -> ProgramFound` (each `folders.project`
  entry in the project and its parents up to the root, then PATH, then each `folders.home` entry in the home folder,
  place `Project` | `Path` | `Home`; the window chooses the folders, plan §2 #72; `searched` in order),
  `project_files(paths) -> Vec<ProjectFile>` (repo-relative, text up to 64 KiB). A
  page load stops the previous page's runs (`on_page_load` in `with_session`); `stop_all` after `run_return` leaves no
  child.
- Errors: one `#[serde(tag = "kind")] enum IpcError` in `ipc_error.rs` (`Git`, `UnknownPath`,
  `Unsupported`, `WriteFailed`, `NotAFile`, `ReadFailed`, `SettingsBroken`, `NotAbsolute`,
  `NoConfigFolder`, `MergeAborted`, `StopMovedOn`, `GitRunning`, `MergeFinished`, `NoOperation`, and for the compare
  window `UnknownTab { tab }`, `ColumnTooLarge { limit }`, `WorkerStopped`) mirrored into TS; no stringly errors
  (`yamt_local_merge::Error`, `Git` or `LockFailed`, maps to `Git` with its words). A disk
  change is never an error.
- **The compare window** (`yamt --diff`, plan §2 #93/#94; `args.rs` `Invocation::Compare { start }`, `window.rs`
  `run_compare(folder: Result<PathBuf, NoProject>, start)`, `compare.rs`): never opens a `MergeSession`, never manages `Mutex<Merge>` or the
  language-server host. It runs git and glab only for the merge-request page (#94 as amended, #130): the remotes once
  at start, in its start folder (`args.rs` `START_FOLDER` through `lib.rs` `from_start_dir`, `OWD` under an AppImage;
  a launcher start hands in the remembered root instead, below),
  glab on use, a fetch only when a merge request's commit is missing (#132), and on each load the local conflict check
  (#149: `git version`, one `ls-remote`, one `cat-file --batch-check`, at most one fetch, `merge-tree` per pair). It
  never sets `data-ai`; "Show Diff" starts a changes window that reads the AI switch itself (#144, #210).
  **Start options** (plan §2 #167, #210): `args::parse(args, started: StartedBy)` is pure; `lib.rs` `run` reads
  `YAMT_LAUNCHER` (`LAUNCHER_VAR`) once: set and not empty → `StartedBy::Launcher`, else `Command`. `--help`/`--version`
  win; an argument starting `-psn_` (`PROCESS_SERIAL_NUMBER`, macOS Gatekeeper's first open) is skipped, except as
  `--repo`'s value; `--last-project` (`LAST_PROJECT_FLAG`) alone → `Invocation::LastProject`, with anything else
  `LAST_PROJECT_ALONE`; no argument left and `Launcher` → `LastProject`, and `Command` → `Merge { "." }`; `--ai` is an
  unknown argument. `--mr` sets
  `StartScreen::MergeRequests` (`Files` otherwise), applied after every flag is read (`Window::started_on`): alone it
  means `--diff`, with `--diff=<range>` it marks the range window, with `--repo` and no range it is refused as `--diff
  --repo` is (`DIFF_WITH_REPO`). `window.rs` `WindowKind = Merge | Compare { start } | Range { start }` carries
  each window's start options; `start_script(theme, kind, ai)` adds
  `data-ai="on"` only for a `Range` kind with `Ai::On` and `data-open="mergeRequests"` for a compare or range kind with
  `MergeRequests`, never for the merge window; `open_with_data_folder(kind, manage, at_exit)` reads the settings once
  (`start_settings`), hands `stored.ai` to `manage(app, yamt_folder, ai)` and the whole read to
  `open_and_wait(app, title, kind, stored)`, so a range window's `AiState` and its page's agent come from one read (#108);
  `manage` answers the window's title (`COMPARE_TITLE` for the
  compare window, a range's `range_title`, plan §2 #199).
  **The launcher start** (plan §2 #210, RK81, RK82): the Linux desktop entry runs `yamt --last-project`
  (`src-tauri/yamt.desktop`, tauri-cli 2.13.0's default template with `Exec={{exec}} --last-project`, named by
  `tauri.conf.json` `bundle.linux.deb.desktopTemplate`; the AppImage reuses it); on macOS `src-tauri/Info.plist`
  (`bundle.macOS.infoPlist`) `LSEnvironment` sets `YAMT_LAUNCHER=1` and Homebrew's and the system's `PATH` for a
  Launch Services start (Dock, Finder, Spotlight, `open`). `LastProject` → `lib.rs` `remembered_folder`
  (`last_project::launcher_folder(yamt_folder)`: the remembered root while it is a folder, else `NoProject::FolderGone
  { folder }`; nothing remembered, an unreadable file or no data folder → `NotRemembered`, logged) →
  `run_compare(folder, StartScreen::MergeRequests)`, what `yamt --mr` in that folder runs. `last_project.rs` `remember
  (yamt_folder, root)` is the one writer (through `yamt_settings::remember_project`; a non-UTF-8 root or a failed write
  is logged and never stops the window), called where each window learns its root: `lib.rs` `merge` (the session's
  root), `range.rs` `manage_range_in` (the range's root) and `compare.rs` `manage_compare_in` (the root
  `merge_requests::manage` returns, only for a found GitLab project). Second windows are command starts:
  `second_window.rs` `second_yamt` removes `YAMT_LAUNCHER` from their environment. A macOS launcher start asks the
  login shell for `PATH` before logging starts (`login_path.rs`, compiled on macOS and in Unix tests:
  `asks_login_shell(started)` only for `Launcher`; `take_login_shell_path` runs `$SHELL` (else `/bin/zsh`) `-i -l -c`
  printing `PATH` between two markers, its stdout in a temp file, killed after `SHELL_WAIT` 5 s; the `PATH` found is
  set through `start_environment::set_before_any_thread`, else the `Info.plist` `PATH` stays; `run` logs which once
  tracing is up).
  `window.rs` `yamt_folder()` is `dirs::data_dir()` joined `yamt`, the folder Tauri's `data_dir()` names (pinned by a
  test): `open_with_data_folder` hands it to `manage`, and the terminal's merge request reads it before any toolkit.
  `compare::manage_compare_in(app, folder, app_folder)` is the compare window's `manage`: `manage_store_in(app, data_dir)`
  opens `yamt_compare::TabStore` in `<data_dir>/yamt/compare/` and manages it
  as `CompareState = Mutex<TabStore>` (the third `Mutex`, never held with another, plan §2 #97), then
  `merge_requests::manage` and `last_project::remember` for a found project; a failure ends before
  any window with exit 2 and one line (`another yamt --diff window is open (<folder>)`, the crate's `Broken`/`NewerFormat`
  words, `no data folder: …`). Both windows go through one `open_and_wait`; the start script sets `<html data-window=
  "merge|compare">` beside `data-theme`; the compare window is titled `Compare — yamt` and ends with exit 0, no question.
  Commands: `open_compare() -> CompareStart`, `load_tab(tab) -> TabTexts` and `set_column(tab, column, text, version) ->
  Comparison` (async: the store is locked only to call it, the reply's diff runs on a `spawn_blocking` worker after the
  lock is released; a worker panic answers `WorkerStopped` and the lock recovers), `add_tab`, `close_tab(tab)`,
  `rename_tab(tab, name)`, `set_tab_language(tab, language)`, `show_tab(tab)` (each `-> TabList`). The merge commands are
  registered there too and answer Tauri's "state not managed"; the compare page never calls them.
- **Merge requests** (`merge_requests.rs`, crate `yamt-merge-requests`, plan §2 #128–#137, #144, #149, #152, #153, #158, #162, #169, #171–#173, #176, #180–#182, #187, #210, #212): `manage(app, folder:
  Result<&Path, NoProject>, app_folder) -> Option<PathBuf>` runs for the compare window (its start folder or the
  launcher start's answer, `compare.rs` `manage_compare_in`) and the range window (its
  repository, `range.rs`), answers the found repository's root, and manages `MergeRequestState { gitlab: Result<GitLabRepository, NoProject>, range_dir, pages:
  Mutex<BTreeSet<WebPage>>, merged: Mutex<MergedPairs>, pictures: Pictures, job_logs: JobLogs }` (`gitlab_repository`: offline, once; a
  folder without one → `NoProject::NotOnGitLab { folder }`, the folder absolute and lossy UTF-8 (`not_on_gitlab`); the
  `GitLabRepository` holds glab's login and project once asked, §3.9, locked only inside the crate; `pages`, `merged`, `pictures`' shelf and `job_logs` never held together or with another `Mutex`;
  `merged`, the run's merged pairs, is locked for a whole check, so a second load's check waits and then merges no
  pair twice). Commands,
  registered for every window (the merge window never calls them): `find_gitlab_project() -> GitLabProject`
  (`merge_requests/project.rs`, the shell's IPC types: `none { why: NoProject }` | `found { repository }`, the absolute
  common git dir from `GitLabRepository::repository()`, the key the window remembers filters and due dates by; `NoProject =
  notRemembered | folderGone { folder } | notOnGitLab { folder }`); async `ask_gitlab_again() -> ()` (on a `blocking_reply` worker:
  `GitLabRepository::forget_project`, which waits for an ask in flight, so the next GitLab action asks glab for the
  login and the project again; nothing without a project; the window calls it at every explicit refresh button,
  §5.4); async `list_merge_requests(messages: Channel<ListMessage>) -> ()` sends every page
  as `ListMessage::Page { page }`, then exactly one `ListMessage::End { end: ListEnd }` on the channel (tauri 2.12
  delivers a channel message of 8 KiB or more by a later fetch, so the end cannot be the command's answer), each page's
  merge-request and failed-job pages (`row_pages`) added to `pages` and its uploaded pictures offered to `pictures` before it is sent (`merge_requests/list.rs` `forward_page`
  through `offer(state, pages, pictures)`, one of the two writer paths of `pages` with `offer_described` (below): `pages` and the pictures' shelf locked one after the other, never together); then, when the list reached
  the project (`Listed::to_check` is `Some`), it runs `check_conflicts` under `merged` and sends each row the check
  changed as `ListMessage::Checked { row: CheckedRow }`, then each GitLab conflict it could not merge, with why (a send failure is not logged: the check logs one line per
  load); the command answers only after the check; async
  `open_merge_request(iid) -> OpenReply` (`prepare_open`, then `second_window::start_range`); `open_page(page) -> PageOpened`
  opens only a page in `pages` (else `NotOffered`, warning "a GitLab page this window was never sent"). Resolving a merge request's conflicts in this checkout (plan §2
  #138–#143, crate `yamt-local-merge`, §3.10), each async on a `blocking_reply` worker: `resolve_merge_request(iid) ->
  ResolveReply` (`prepare_resolve`, then `yamt_local_merge::start`, then `second_window::start_merge`: `Started {
  started }` | `WindowFailed { started, message }` (the merge and its record stay) | `Refused { refusal: Refusal }` |
  `GitLabRefused { refusal: ResolveRefusal }`; a window without a project answers `GitLabRefused` `Failed`);
  `continue_merge_request(iid) -> ContinueMergeReply` (`find_live`: none, another iid's record or a read problem →
  `Ended`; `window_is_open` → `AlreadyOpen`; else `start_merge` → `Opened { branch, target }` | `WindowFailed {
  message }`; nothing in git changes; no project → `Ended`). After a window started, both answer only once it holds
  its claim (`wait_for_window_claim`: `window_is_open` every 50 ms, `CLAIM_PROBE_INTERVAL`, for at most 5 s,
  `CLAIM_WAIT`; a time-out logs a warning and the reply stays), so the page's next `find_local_merge` never reads the
  new window as closed. `find_local_merge() -> LocalMerge` (`free` | `merging {
  iid, windowOpen }`; no project → `Free`). Async `rerequest_review(iid, username) -> RerequestReply` (on a `blocking_reply`
  worker: `yamt_merge_requests::rerequest_review` with `Glab::find()`; no project → `Failed`). Async `read_job_log(page) ->
  JobLogReply` (on a `blocking_reply` worker, `merge_requests/job_logs.rs` `job_log_reply`, RK57): a page not in `pages`
  → `NotOffered` with a warning and no glab run; a `Log` kept for the page → that log, no glab run; no project →
  `Failed`; else `yamt_merge_requests::read_job_log` with `Glab::find()`, and a `Log` is kept in `job_logs` (`JobLogs`:
  `Mutex<BTreeMap<WebPage, JobLog>>`, the run's logs; a failure is never kept, so the next ask reads GitLab again;
  never locked while glab runs). Async `read_discussions(iids) -> Vec<RowDiscussions>` (#162, #193, on a `blocking_reply`
  worker, `merge_requests/discussions.rs` `discussions_reply`, RK41, RK53, RK60): no project → `unread_discussions(iids,
  NO_PROJECT)` (each row of the batch `Failed`); else `yamt_merge_requests::read_discussions` with `Glab::find()`, then
  the read's `pages` (every answered note's page and every first comment's link page) and the authors' uploaded pictures
  go through `offer`, then the first comments' uploads through `Pictures::offer_uploads`, before the rows are returned
  (`pages` never held while glab runs), so a click on a comment or a first comment's link opens through `open_page` and
  a first comment's uploaded image loads through the picture scheme. Async `read_activity(username, iids) ->
  Vec<RowActivity>` (#212, on a `blocking_reply` worker, `merge_requests/activity.rs` `activity_reply`, RK53, RK60): no
  project → `unread_activity(iids, NO_PROJECT)` (each row of the batch `Failed`); else `yamt_merge_requests::read_activity`
  with `Glab::find()`, then the read's `pages` (every comment's and resolve's page) go through `offer` (no pictures: an
  entry names no person) before the rows are returned, so a click on an entry opens through `open_page`. Async `search_people(text) ->
  PeopleSearchReply` and `change_people(iid, change: PeopleChange) -> PeopleChangeReply` (#169, on a `blocking_reply`
  worker each, `merge_requests/people.rs` `search_reply`/`change_reply`, RK53): no project → `Failed { NO_PROJECT }`;
  else `yamt_merge_requests::search_people`/`change_people` with `Glab::find()`, then the people found, or everyone in
  GitLab's answered lists, offered to `pictures` through `Pictures::offer` before the reply is returned. Async
  `read_description(iid) -> DescriptionReply` (#171–#173, on a `blocking_reply` worker, `merge_requests/description.rs`
  `description_reply`, RK41, RK53): no project → `Failed { NO_PROJECT }`; else `yamt_merge_requests::read_description`
  with `Glab::find()`, then `offer_described` remembers its linked `pages` (in `pages`) and then its uploads (through
  `Pictures::offer_uploads`), each lock held alone, before the reply is returned, so a click on a link opens through
  `open_page` and an uploaded image loads through the picture scheme. Async `read_links(iid) -> LinksReply` (#176, on a
  `blocking_reply` worker, `merge_requests/links.rs` `links_reply`, RK41): no project → `Failed { NO_PROJECT }`; else
  `yamt_merge_requests::read_links` with `Glab::find()`, then every line's and parent's page (`ReadLinks.pages`) goes
  through `offer` (no pictures) before the reply is returned, so a line or a parent button opens through `open_page`.
  A discussion's thread, its writes and the preview (#180–#182, `merge_requests/discussion_thread.rs`, registered as
  `merge_requests::discussion_thread::<name>`, each async on a `blocking_reply` worker with `Glab::find()`; no project →
  `Failed { NO_PROJECT }`): `read_discussion_thread(iid, discussion) -> DiscussionThreadReply` (`thread_reply`, RK41,
  RK53: `yamt_merge_requests::read_discussion_thread`, then its pages and uploads through `offer_described`, then its
  pictures through `Pictures::offer`, each lock held alone, before the reply is returned);
  `reply_to_discussion(iid, discussion, kind: ReplyKind, text)`, `resolve_discussion(iid, discussion, resolve)` and
  `submit_review(iid)` -> `DiscussionWriteReply` (`written`: the crate's one write; a write answers no page, so
  nothing is offered); `preview_markdown(iid, text) -> MarkdownPreviewReply` (`preview_reply`: the preview's pages and
  uploads through `offer_described` before the reply). `offer` and `offer_described` are the two writers of `pages`
  and, with `thread_reply`'s `Pictures::offer`, of the pictures' offered set. GitLab, git and launch
  problems are values (`ListEnd`, `OpenReply`,
  `PageOpened`, `ResolveReply`, `ContinueMergeReply`, `RerequestReply`, `JobLogReply`, `DiscussionsAnswer`, `ActivityAnswer`, `PeopleSearchReply`, `PeopleChangeReply`, `DescriptionReply`, `LinksReply`, `DiscussionThreadReply`, `DiscussionWriteReply`, `MarkdownPreviewReply`), never an `IpcError`; a window without a project answers `Failed`.
- **Profile pictures and uploads** (`merge_requests/pictures.rs`, plan §2 #152, #173, RK53): the asynchronous URI scheme `yamt-picture`
  (`PICTURE_SCHEME`, registered in `commands.rs` for every window; the window's `PICTURE_SCHEME` names the same) answers
  `GET yamt-picture://localhost/<name>` on a `spawn_blocking` worker (`answer_picture`), so the webview never waits:
  `picture_answer` takes a name that is a username of `[A-Za-z0-9._-]` or an `UploadKey` (`UploadKey::is_key`:
  `upload~` and 32 lowercase hex digits) that this run offered — a username from a list, a `read_discussions` reply, a
  `search_people` or a `change_people` reply or a `read_discussion_thread` reply (`Pictures::offer` from `offer`,
  `merge_requests/people.rs` or `discussion_thread.rs` `thread_reply`), an upload key from a `read_description`, a
  `read_discussion_thread` or a `preview_markdown` reply (`Pictures::offer_uploads` from `offer_described`); each name's latest `PictureAddress`
  wins — fetches it once per run through `fetch_picture` (an avatar: `glab api <address>`; an upload: its uploads API
  route, then its web path on `(HTTP 403)`/`(HTTP 404)`; failures remembered too), and answers its bytes with the sniffed
  `Content-Type` and `X-Content-Type-Options: nosniff`; anything else is 404 with an empty body and no glab run.
  `Pictures` is the one gate: a `Mutex<PictureShelf>` (offered, fetched, `running` ≤ `PICTURE_FETCHES` 4) and a `Condvar`
  the askers wait on for a running fetch of the same picture or a free turn; the shelf is never held across a glab run.
  A Gravatar picture or another site's image in a description never passes through yamt: the window loads Rust's checked
  address itself. The CSP (`tauri.conf.json` `csp` and `devCsp`): `img-src 'self' data: yamt-picture:
  http://yamt-picture.localhost https:` (Gravatar's two hosts inside `https:`); scripts, frames, media, fonts and
  `connect-src` stay the app's only (pinned by `merge_requests/tests/csp.rs`).
- **A second process** (`second_window.rs`, plan §2 #132, #138; amends "one process, one window": opening a merge
  request's changes or resolving its conflicts starts another yamt): `start_range(range)` runs `yamt --diff=<base_sha>..<head_sha>
  --repo <root> --review-of=<project>!<iid> --mr-title=<title> --mr-source=<source> --mr-target=<target>`
  (`range_arguments`, one argv element per flag, never `--ai`: the second yamt reads the AI switch at its start, #210; #195: the marks belong to the
  merge request, #199: the window names it; a spawn failure → `OpenReply::StartFailed`), `start_merge(root)` runs
  `yamt --repo <root>` (`merge_arguments`: the merge window, yamt's default mode; `Err` is why it did not start); both
  through one `spawn` (`second_yamt`) with cwd `root`, stdin and stdout null, stderr inherited, `YAMT_LAUNCHER` removed; the program is `$APPIMAGE` when this one runs from
  an AppImage (`appimage.rs` `running_appimage`: the mount goes away with this process), else `current_exe`; in a
  process group of its own on Unix (`process_group(0)`), `DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP` on Windows; a
  thread waits for its exit (`reap`).
- **The terminal's merge request** (plan §2 #205, #206; request `docs/slices/request-unreviewed-flag.md`): `--diff=!<iid>`
  (a `--diff=` value starting with `!` and holding no `..`) and `--mr=<iid>` (the same without the quotes a shell
  needs) parse in `args/window.rs` to `Window::MergeRequest(iid)` (`merge_request_number`: a `u32` above 0, the one
  number rule `--review-of` shares; another window flag → `DIFF_TWICE`), then `Invocation::MergeRequest { iid, repo,
  start }`; `--review-of` or a `--mr-*` name with it → `MERGE_REQUEST_NAMES_ITSELF`. `range.rs`
  `run_merge_request(folder, iid, start)`: `merge_request_lookup.rs` `gitlab_repository_in(folder)` (no GitLab remote
  → one line), `prepare_open` with glab on PATH and `<yamt_folder>/range`, as the page's open does, then
  `MergeRequestWindow::of(RangeToOpen)` — the root, spec and `RangeOf::MergeRequest` with names the page's second yamt
  parses from `range_arguments` (equal by a `second_window.rs` test) —, then `run_range`; each `OpenReply` refusal is
  `refusal_line(reply, iid)`, one line, exit 2, before any window. `--unreviewed` → `Invocation::Unreviewed { iid, repo
  }` only with a merge request (else `UNREVIEWED_WITHOUT_MERGE_REQUEST`; it takes no `--mr` flag): `unreviewed.rs` `print_unreviewed` runs `merge_request_changes` (no pair lock: a window showing the
  range does not stop it), lists the range and prints `yamt_reviewed::unreviewed_paths` from `<yamt_folder>/reviewed/`
  (`range.rs` `reviewed_folder`, the window's too): the whole list first, then each path and `\n` on stdout, exit 0; a
  refusal `yamt: <line>` on stderr, exit 2, stdout empty; a reader gone (`BrokenPipe`) exit 0 quietly, another write
  error one line, exit 2. No window, no toolkit; `lib.rs` `log_default` sets its default log level off (`YAMT_LOG`
  still asks). Tests: `args/tests/merge_request.rs`, `merge_request_lookup/tests.rs`, `unreviewed/tests.rs`,
  `range/tests.rs` and `tests/cli.rs` over `fake_gitlab.rs` (`FakeGitLab`: `scripts/range-repo.sh`'s repository and
  the fake glab on `tests/glab/merge-requests`, `MERGE_REQUEST_12`; test-only).
- **A merge yamt started, at start-up** (`outcome.rs` `startup`, plan §2 #140, #143): it opens the session, then
  `claim_recorded_merge`: with a live record it takes the window claim (`yamt_local_merge::claim_window`, retrying for
  up to 1 s); another window holding it → exit 2 "the merge of !<iid> is already open in another yamt window". A live
  record opens the window even when the stop lists no file, so a clean merge can be committed. `Startup::Merge {
  session, claim }` hands the `WindowClaim` to `lib.rs` `merge()`, which holds it until `window::run` returns.
- **Pasting on Linux** (`clipboard.rs`, plan §2 #99): `read_clipboard(selection: ClipboardSelection) -> Option<String>`
  (`ClipboardSelection = Clipboard | Primary`), registered for both windows, no managed state. GTK's text request is
  started on the main thread (`run_on_main_thread`) and its answer awaited on a `spawn_blocking` thread, so a hung
  owner never blocks the window; `None` = no owner, no text, unreadable, or the main thread gone; other systems always
  `None`. Never asks GTK for the clipboard's format list: WebKitGTK 2.54.0/2.54.1 crash reading a failed one
  (`Clipboard::formats`, upstream bug 324466), which is why the window takes every paste on Linux (§5.4 `linuxPaste.ts`).
- `run()` (from `main()`): on Linux the NVIDIA DMABUF guard first (`graphics.rs`, plan §2 #43), then the start signal
  (`started_by`) and on macOS a launcher start's login-shell `PATH` (`login_path.rs`), all before logging and
  `tauri::Builder`; both set a variable only through `start_environment.rs` `set_before_any_thread`, the workspace's one
  `unsafe` block (`std::env::set_var`, sound only while no other thread exists; `arch-check` allows `unsafe` only in that
  file and the call only from `graphics.rs` and `login_path.rs`). CLI `yamt [--repo <path>]` / `yamt --diff`
  (`--diff` with `--repo` is a usage error) / `yamt --diff=<a>..<b> [--repo <path>]` / `yamt --last-project`; every window's folder goes through
  `from_start_dir` (a relative path read from `OWD` under an AppImage);
  nothing to merge → message, exit 0; not a repository → message, exit 2; at close exit 0 iff
  `remaining() == 0`, else 1; after Abort exit 1 with `<operation> aborted`, after a finished Continue exit 0 with
  `<operation> finished` (#88/#89). Window title `<repository folder> — yamt`.
- `export-bindings` bin writes `frontend/src/ipc/bindings.ts`. It needs the `bindings` feature, so
  `cargo tauri build` neither builds nor bundles it: tauri bundles every bin of the package unless
  its required features are off, and the universal macOS build makes only the main binary.

### 3.6 `settings` — the per-user settings file

Plan §2 #57, #163, #210. Owns the file, never what a key means (the window does, `frontend/src/ipc/keys.ts`).

- `Places::new(config_dir, home)`: the default file `<config>/yamt/settings.json` and the location
  file `<config>/yamt/settings-location` (one line: the file in use when it is not the default).
- `StoredSettings { theme, antialiasing, keys, languageServers, agent, discussionDetails, ai }`: `antialiasing` is `subpixel` (default) or
  `greyscale` (#60); `keys` maps an action id to key strings, only for actions whose keys differ
  from the window's defaults; ids and key strings are opaque text here; `languageServers { repositories:
  { <root>: "start" | "dontStart" }, off: { <root>: [keys] }, added: [{ command, fileTypes }] }` (#67/#70/#83), written
  only when not empty; `off` defaults to empty (a 0.4.0 file reads with nothing off), its keys are the window's text;
  `discussionDetails` (`DiscussionDetails` `full` (default) | `lazy` | `off`, file key `"discussionDetails"`, #163: when
  the merge-request page reads each row's open discussions) is written only when not `full`, so a file without it reads
  as `full`; `ai` (`Ai` `off` (default) | `on`, file key `"ai"`, #210: the AI agent switch each window reads once at its
  start) is written only when `on`, so an older file reads as off; an unknown value of either is `Error::Broken`.
- `read`, `set_theme`, `set_antialiasing`, `set_keys`, `set_repository_answer`, `set_server_switch`, `set_added_servers`,
  `set_agent`, `set_discussion_details`, `set_ai`, `relocate`, `stored_at_start`. A read never
  rewrites an existing file; a change re-reads the file, changes one entry, and writes `theme` and
  `antialiasing` always, `keys` when not empty and every other entry as it was, through a temporary
  file and a rename (the end of a symlink chain is written, the links stay); broken JSON →
  `Error::Broken` with line and column, and nothing is written; `relocate` takes an absolute or
  `~/` path, uses an existing file or creates a missing one from the window's settings, then
  records it. `stored_at_start` never writes and falls back to the defaults.
- The last project (`last_project.rs`, #210, RK82), in the folder the shell passes (`<data_dir>/yamt/`, not the
  settings folder): `remember_project(folder, root)` writes `last-project`, the root and a newline, through the same
  temporary file and rename (last write wins); `last_project(folder)` → `Ok(None)` without the file, one trailing LF or
  CRLF trimmed, an empty or relative line `Error::Broken`, an unreadable file `Error::ReadFailed`.
- Dependencies: `serde`, `serde_json` (line/column errors and kept entries), `specta`,
  `thiserror`.

### 3.7 `compare` — the compare window's stored tabs

Plan §2 #93, #97. Package `yamt-compare`; depends on `merge-core` only among `yamt-*`, never on tauri or git
(`scripts/arch-check.sh`). Owns what is stored, never what a language name means (the window does).

- Files in the folder the shell passes (`<data_dir>/yamt/compare/`): `tabs.json` = `{ format: 1, shown, nextId, tabs:
  [{ id, number, name, language: { kind: "auto" } | { kind: "picked", name } }] }`, `<id>-left.txt`/`<id>-right.txt`
  (plain UTF-8; missing = an empty column; the one name rule `column_file_name`, also used to recognise them), `lock`.
  Every write is a temp file + rename; `tabs.json` only on add, close, rename, language and shown, a column file only
  by `set_column` for that column.
- `TabStore::open(dir)`: reads `tabs.json` before writing anything (unreadable → `ReadFailed`, not format 1, no tabs, a
  repeated id, an id at or above `nextId`, a shown tab not listed, `nextId` or a number at `u32::MAX` → `Broken` with
  line and column, format > 1 → `NewerFormat`; in each case nothing in the folder changes), then `File::try_lock` on
  `lock` for the store's life (`Locked`; the OS releases it on any exit), first use → "Compare 1", orphan column and
  temp files removed.
- Tabs: a new tab's number is 1 + the highest, its name `Compare <number>`, its id `nextId` (ids never repeat), added
  last and shown; closing writes the index first, then deletes the files; the shown tab closed → the next, else the
  previous; the last closed → a fresh "Compare 1"; a rename is trimmed, empty keeps the old name; an add (or the last
  close) that would bring an id or number to `u32::MAX` is refused as `Broken`, nothing written (`no_room_left`, the one
  rule `open` also checks).
- Columns: `Arc<str>` in memory; versions in memory only (0 per tab at open); `load_tab` reads the files once;
  `set_column` with a version not above the stored one stores nothing and returns the stored texts and versions;
  `MAX_COLUMN_BYTES` = 8 MiB (`TooLarge`); a failed write changes nothing in memory. `LoadedTab` shares the `Arc`s, so
  `comparison`/`tab_texts` (`merge_core::compare`) run after the caller released the store's lock.
- Dependencies: `serde`, `serde_json`, `specta`, `thiserror`, `yamt-merge-core`.

---

### 3.8 The range window, its threads, its Reviewed marks and the AI (plan §2 #103–#127, #145–#148, #195, #196, #199)

- **`range` (yamt-range).** `spec` keeps `a..b` / `a...b` as typed; `open` resolves both sides (the merge base on the
  left for three dots) into `Compared` with git's `%h` short ids; `entries` reads one `diff-tree -r -z --raw --numstat
  -M --diff-algorithm=histogram --ignore-submodules=none` run into one entry per file (kind, paths, counts, binary, too
  large over `MAX_TEXT_BYTES`, submodule); `load` gives a file's two texts; `search` pages the text files' sides with
  their line changes for the window-wide search (`Range::search_texts(from)`, `SEARCH_PAGE_BYTES` ~4 MiB of blobs
  read per page, the files left out by the same `decide`/`read_sides`/`decoded` rule `load` uses; `merge-core`
  `line_changes`, which `compare` builds on, #127); `lock` takes `PairLock` on
  `<data_dir>/yamt/range/<repo key>/<left>-<right>/lock` (one window per repository and commit pair, #107;
  `PAIR_SEPARATOR`, `pair_right_commit`; `Range::repo_key()` the repository folder name it uses, the FNV-1a 64 in
  `fnv1a_64`). For the Reviewed marks (#195): `side_names` answers `Range::side_names()` → `SideNames { left, dots,
  right }`, each typed side a `SideName::Ref { full_name }` when git's `symbolic_full_name` starts with `refs/` (`HEAD`
  on a branch is that branch), else `SideName::Commit { id }` — the commit it names now (an id, a detached `HEAD`,
  `HEAD~2`); the left is the typed left, never the merge base. `Range::sides(file)` → `FileSides { left, right }` of
  `SideObject { id, kind: RangeEntryKind }` (git's object id, `None` for a missing side); `Range::right_text(file)` the
  right column's text exactly as `load` shows it (`""` for a deleted file), `None` when `load` answers anything but texts.
  `Range::start(heading) -> RangeStart { range, heading, totals, left, right, files }` (#199): `RangeHeading` (tag
  `kind`) = `Typed | MergeRequest { iid, names: MergeRequestNames { title, source, target } } | UnnamedMergeRequest
  { iid }`, carried as given; `totals: RangeTotals { added, removed }` from `entries::totals`, every `Counted` file's
  lines summed with `saturating_add` (capped at `u32::MAX`), a `NotCounted` file adding nothing — the one sum the title
  bar and the window's line read. `yamt-cli range` starts `Typed`.
- **`review` (yamt-review).** `ThreadStore` owns `threads.json` format 2 in the pair folder (#117, #146): threads on a
  `ThreadPlace { start: DiffLine, end: ThreadLine }` (#145: the lines from `start` to `end` in GitLab's one-column
  order, both included; `DiffLine` = `Removed { left } | Added { right } | Unchanged { left, right }` carries no column,
  `end`'s `ThreadLine` decides the column of the box and the badge; a one-line thread is `ThreadPlace::one_line(line)`,
  whose start is its end's own line), messages with a `Note { text }` or `AiAnswer { session, turn }` body (#121) and a
  `Posting` (`NotQueued | Queued | Refused | Pending`). A format-1 file (`thread_file/format_1.rs`) reads as one-line
  places and is never rewritten by a read; the first change writes format 2; format > 2 is `NewerFormat`, so an older
  yamt refuses a format-2 file by name, untouched (RK49). `runs_forward` (where both ends have a left line, start's is
  not after end's; the same for right lines) refuses a backward place at `add_thread` (`BackwardPlace`, after
  `EmptyMessage` and `UnknownFile`; the app answers it as `Git` with its words) and makes a loaded one `Broken`; ends
  with no side in common are ordered only by the editor. `edit_note`/`delete_message` change only an unsent `Note`
  (#123: an edited waiting note waits with its new text; a thread emptied by a delete goes; `NotANote` for an AI
  answer); `set_session`/`add_ai_answer` (the one turn-numbering rule: the count of
  that session's answers in the thread). `check_gitlab` answers `LinedUp | NotLinedUp { why }` from the pure #119 rule.
  `send_queue` lists the user's drafts first, never lets one draft stand for two messages, re-reads each message just
  before its post (a message unqueued or edited mid-send wins), posts through `glab api --include` to the draft-notes
  route with an explicit position (#118) — `glab_answer.rs` `sent` (one `Glab::send`) and `posted`, one status `match`
  over gitio's `HttpCall`: a 2xx is a draft (its id read from the body), 401/403/429 and any other non-4xx stop the
  send with `HttpAnswer::reason`, another 4xx refuses that message, no HTTP answer stops in glab's words —, and
  reports progress per message. `send_message(range, glab, threads, message, progress)` is the same send restricted to
  that one message (#198, `Covers { Queue | Message }`): `UnknownMessage` for a message not shown in the range before
  the GitLab check (`ThreadStore::require_shown`), every other message left as it is, and a message that does not wait
  answered `Sent` 0/0 without listing drafts. The position's `old_line`/`new_line` name the place's
  end (`gitlab_lines`, the 1-based `DiffLine::left`/`right` every end of a body uses); a one-line place posts that body
  unchanged, a range adds `position[line_range] { start, end }` (#147, `gitlab/line_range.rs`: each end
  `{ line_code, type?, old_line?, new_line? }`, `type` `old` for a removed end, `new` for an added one, left out for an
  unchanged one, absent keys never `null`). `position/line_codes.rs` numbers the ends from the file's differences,
  loaded once per range message through `Range::load` (`FileDiff`: the differences and whether each side has no line):
  `line_code` = `<SHA-1 of the new path>_<old>_<new>` by GitLab's parser (an unchanged line its own two numbers, a
  removed line the new number of the line after its difference's removed lines, an added line the old number of that
  line, 0 for a side with no line at all); a changed end inside no difference is refused, "the thread's lines are not
  in this diff any more" (RK48: yamt's differences are `merge_core::compare`'s, GitLab's git's). Drafts read back
  (`gitlab/drafts.rs`) parse `line_range` (`null` or missing: none); `same_draft` also compares both range ends by
  `type`, `old_line`, `new_line`, so a one-line draft never stands in for a range nor a range draft for one line.
- **`reviewed` (yamt-reviewed).** The user's Reviewed marks per review (#195, RK79; request
  `docs/slices/request-range-reviewed.md`). The folder is `<data_dir>/yamt/reviewed/<repo key>/<16 hex>/` — a sibling of
  `range/`, so `pair_folders` never lists it — holding `lock`, `reviewed.json` format 1 and `texts/<blob id>`; the 16 hex
  are the FNV-1a 64 of the review's `ReviewOf::key_text()`: `ReviewOf::Range(SideNames)` →
  `range ref:refs/heads/dev...ref:refs/heads/x` (or `commit:<hex>` for a side), `ReviewOf::MergeRequest { project, iid }`
  (from `--review-of`) → `merge-request group/project!12`; the file names its `review`, and another one there is
  `Broken`. A stored mark is the path, both sides' `{ id, kind }` (`Range::sides`) and `keptText`: when the right side
  has a text (`Range::right_text`), it is kept as `texts/<right id>`; no other text is copied. `ReviewedStore::open(reviewed_dir,
  review, range)`: no folder → no marks, nothing written; else under the lock it reads `reviewed.json` — format > 1
  `NewerFormat`; serde's error with line and column, a mark missing `left` or `right`, marks out of path order, an id
  that is not git's, another review → `Broken`; the file untouched —, drops the marks on paths the range does not list
  (written only then), sweeps the texts no mark keeps, and classifies each listed file: `ReviewMark::Reviewed` while
  its right side's id and kind are the marked ones, else `ChangedSinceReview`. `marks()` answers `FileReview { file,
  mark }` in list order. `mark(range, file)` and `unmark(range, file)` (no mark: nothing written) each take `lock`,
  re-read `reviewed.json`, write the text first, apply their one change by path and write temp + rename, so two
  windows on one review keep both clicks; a window's own list is classified at its open and changed only by its own
  clicks until it is reopened (#196). A failed write changes nothing in memory. `since_review(range, file)` →
  `SinceReview::Texts { reviewed, current, differences }` (`merge_core::compare` of the kept text — `""` for a
  deleted right side — against today's `right_text`) or `NoText` (the mark kept no text, today's file is not text,
  the file has no mark, or another window's open swept the kept text). `unreviewed_paths(reviewed_dir, review, range)`
  (#204, #206): every listed path whose mark is not `Reviewed` (no mark or `ChangedSinceReview`, `open`'s
  classification), in `Range::entries` order; reads `reviewed.json` without the lock and writes nothing (no folder or
  no file → every listed path), `NewerFormat` and `Broken` refused as `open` refuses them; the terminal's
  `--unreviewed`. `Error`: `ReadFailed`, `Broken`, `NewerFormat`,
  `WriteFailed`, `UnknownFile`, `Range`. Depends on range, gitio, merge-core; no tauri (arch-check).
- **`pipe` (yamt-pipe).** `Running::start`/`start_without(removed env)`: one supervisor, a stdin writer, a stdout
  reader per `Framing { ContentLength, Lines }`, stderr as 8 KiB log lines; `Exited` once and last; a stop is a grace,
  then a kill. `lsp-host` and `agent` both use it (#109).
- **`agent` (yamt-agent).** `Workspace` owns the AI's checkout and process (#110): a shared clone without remotes,
  branches or tags made in `checkout.partial` and renamed to `checkout`; the user's `GIT_*` repository variables never
  reach a git run on it or the agent; `look` answers `Missing | Clean | Changed { files, refs, head_moved } |
  Unreadable` (ignored-only new files are clean, #115; the AI's branches and stash are changes, #122); `discard` and
  `end` stop the agent before any removal by construction; a partial-clone source is refused by name; other pairs'
  leftovers are swept outside the window's AI lock.
- **`src-tauri`.** `args`: `Invocation::Range { spec, repo, start, range_of }` (the AI is the settings' switch, read
  at the window's start, §3.5; `--mr` → `start`, §2 the compare window;
  `range_of: RangeOf { SideNames | MergeRequest { project, iid, names: Option<MergeRequestNames> } }`, what the window
  is of, which its Reviewed marks and its heading follow; `MergeRequest` from `--review-of=<project>!<iid>` —
  only with `--diff=<range>` (else "--review-of goes with --diff=<range>"), split at the last `!`, a non-empty project
  and an iid > 0; a second one is refused, "give one --review-of=<project>!<iid>", #195; `names` from `--mr-title=`,
  `--mr-source=` and `--mr-target=` (#199: each value everything after its prefix, collected by the private
  `NameFlags`; all three, each once, or none, else `MR_NAMES_APART`; only with `--review-of`, else
  `MR_NAMES_WITHOUT_REVIEW_OF`), attached last by `Invocation::named`, so the window and `--review-of` refusals come
  first; `--review-of` alone (an older yamt's arguments) gives `names: None`; tests in `args/tests.rs`).
  `start_script` writes `data-window="range"`, `data-ai="on"` for a `WindowKind::Range` with the switch `Ai::On` and
  `data-open="mergeRequests"` with `start: MergeRequests`. `range.rs`: `RangeState` with `heading: RangeHeading`,
  `Mutex<ThreadStore>`, `Mutex<ReviewedStore>` and the send guard (the guard `try_lock`ed for a whole send, the thread store locked only between glab
  calls), commands `open_range` (`range.start(heading)`), async `load_range_file` and async `search_range_texts(from) -> SearchTexts` (#127);
  `manage_range_in` derives the heading from `range_of` first (`heading_of`: `SideNames` → `Typed`, a merge request
  with names → `MergeRequest`, without → `UnnamedMergeRequest`), takes the pair lock, lists the range, opens `ThreadStore`, then `ReviewedStore` in
  `<app_folder>/reviewed/` on `ReviewOf::Range(range.side_names())` or the merge request `--review-of` named: every
  refusal (a broken or newer `threads.json` or `reviewed.json`, named, exit 2) comes before any write and before any
  window (tests in `range/tests.rs`); it answers the window's title, built after listing by `range_title` over
  `range.start(heading)` (#199): the range as typed, `!<iid> <title>  <source> → <target>` (the title's control
  characters as spaces, `without_controls`) or `!<iid>  <left short id>..<right short id>`, then `  +<added> −<removed>
  — <repository folder> — yamt`, parts `TITLE_GAP` (two spaces) apart, no `·`, `|` or `•` (VU18).
  `second_window.rs` `start_range` passes `--review-of=<project>!<iid>` and the three `--mr-*` names from
  `RangeToOpen { root, spec, project, iid, names }` (`prepare_open` fills the logged-in project's full path and the names). `reviewed.rs`:
  `list_reviewed`, async `mark_reviewed(file)`, `unmark_reviewed(file)` and `load_since_review(file)` on the blocking
  pool (`blocking_reply`), each one `ReviewedStore` call; `From<yamt_reviewed::Error> for IpcError` uses existing kinds
  only: `WriteFailed` → `WriteFailed`, `ReadFailed`/`Broken`/`NewerFormat` → `ReadFailed { path, message }`,
  `UnknownFile` → `UnknownRangeFile`, `Range` as the range's.
  `review.rs`: `list_threads`, `add_thread`, `add_note`,
  `queue_message`, `unqueue_message`, `edit_note`, `delete_message` (both refused with `SendRunning` while a send
  runs, #123), `set_thread_session`, `add_ai_answer`, `check_gitlab`, async `send_queue` and `send_message(message)`
  (the queue's send for that one message, #198; a progress `Channel`). `ai.rs`: `Mutex<AiState>` (`AiState { Off | On(Workspace) }`, `AiState::workspace()` the one
  `AiOff` mapping), commands `prepare_checkout`, async `start_agent`, `send_to_agent`, `stop_agent`,
  `checkout_changes`, `discard_checkout`, `diff_texts` (`merge_core::compare` on a worker, #114); a page load stops
  the agent (deferred while the lock is held), the exit ends the workspace. `settings.rs` gains `set_agent`.
  `IpcError` gains `AiOff`, `RemoveFailed`, `UnknownThread`, `UnknownMessage`, `EmptyMessage`, `MessagePending`,
  `NotANote`, `SendRunning`.
- **Window.** `RangeSource` extends `SettingsSource, ReviewSource, ReviewedSource, MergeRequestSource` (§4) with `openRange(): RangeStart`,
  `loadRangeFile(file)` and `searchTexts(from)` (#127); `ReviewedSource`: `listReviewed`, `markReviewed(file)`,
  `unmarkReviewed(file)`, `loadSinceReview(file)` (#195); `ReviewSource`: `listThreads`, `addThread(file, place, text)`, `addNote(thread, text)`,
  `queueMessage(message, text)`, `unqueueMessage(message)`, `editNote(message, text)`, `deleteMessage(message)`,
  `setThreadSession(thread, session)`,
  `addAiAnswer(thread, session)`, `checkGitLab()`, `sendQueue(onProgress)`, `sendMessage(message, onProgress)`; `SettingsSource`/`ChunkSource` gain
  `setAgent(current, agent)`; `AgentSource` (the seven agent commands) is built only in `main.ts` with AI on.
  `jsonrpc/` is the one JSON-RPC connection; `agent/` is the ACP client (`AgentClient { ask, loadConversation,
  editDiff, isRunning, destroy }`, the permission table, the fold of a turn); `ipc/threadLine.ts` holds the domain
  `ThreadPlace`/`DiffLine` (`toThreadPlace` brands every number of both ends, `diffLineOf`, `onePlace`, `sameDiffLine`,
  `isOneLine`); `editor/range.ts` `RangeController`
  shows two read-only columns with the threads' block rows and collapses unchanged lines behind the merge window's
  wave (`options { preferences, collapsed, threads, startsThreads }`, `setCollapsed`; a thread's unchanged lines are never hidden,
  #126, #145), starts a thread from a drag over the line numbers (`events.startThread(place)` on release, #145, #148;
  with `startsThreads: false`, the since-review view's, a press on a number starts no drag),
  tints the drag's, every draft's and the hovered thread's lines (§5.2) and goes to
  a search finding (`goTo({ pane, match })`, #127);
  `editor/markdown.ts` `MarkdownView` renders Markdown as DOM nodes only (`show(text)`, #112) and one code block in
  its look and the panes' colours (`showCode(language, text)`, the description panel's code, #171), reached only through
  `ui/useMarkdown.ts` (`useMarkdown`, `useMarkdownCode`). The same subset also draws a merge-request comment's preview
  when it renders exactly as GitLab would (plan §2 #186, RK74): `editor/index.ts` exports `localPreview(text):
  Description | null` (`editor/internal/localPreview.ts`, the one owner of that decision), which `ui/mergeRequestPreview.ts`
  `previewHere` calls before GitLab. Null — GitLab must render it — for a NUL, front matter, mixed `-` and `*` items, any
  line rule outside fenced code read through every container layer (`>`, list markers and indents; a 4+ indent
  stripped first): a setext underline, indented code, a fence info with white space, `1)` and `+` items, `>>>`, `: `
  description lines, a tab or other white space, a `/` quick action, an empty item; any `\`, `[`, `<`, `{` or `$`
  outside code; a text trigger (`#`/`!`/`%`/`@` references, `&` entities, `~`, `:emoji:`, pictographs, schemes,
  `www.`, `mailto:`/`xmpp:`, commit ids, `GL-1`, `iteration:`, `group/project>`); a fenced block with a blank edge, an
  unknown language or one of `GITLAB_DRAWN_LANGUAGES` (diagrams, math, suggestions, GeoJSON, STL); nesting past
  `MAX_NESTING − 1`. Else the blocks GitLab's preview reduces to (`parseInline(source, "commonMark")`: CommonMark's
  flanking rules, a run's neighbours read past `~`; the AI chat keeps the default `"yamt"` mode), each table cell its
  column's Markdown alignment (`CELL_ALIGN`: `:-:` `center`, `-:` `end`, `:-` and `-` `start`). `localPreview.test.ts`
  checks it against every entry of `frontend/fixtures/markdown/gitlab-preview.json` (§3.9). The range root
  (`RangeApp`, `rangeStore.ts`) owns the threads (`rangeThreads.ts`, `rangeOpen.ts` — each
  stored thread's box key and open state —, `rangeDrafts.ts`: a draft holds its `place`, and a drag of the same place
  — the same `start`, the same shown column and line of `end` — focuses it, any other opens a new draft;
  `rangeAdds.ts` the one reactive record of adds in flight, which Ask AI reads, #124; `addTyped(to: AddTo, text) →
  { thread, message } | null` the one add of a box's typed text, the new thread for a draft key or the note for an
  open thread, used by Note, Queue and Ask AI; `queue` answers whether the queue was stored), GitLab (`rangeGitLab.ts`;
  its `linedUpRow` gives the Post box's `@` completion the lined-up merge request's loaded row, #191, §5.4; the one
  owner of every box's primary button, a `ButtonView { label, title, disabled }`: `queueButton(text, sendNow)` — Queue,
  or Send while Shift is held, off while not lined up, Send also while a send runs — and `postButton`, whose action on
  a note is `queue` (Post queues at once) and on an AI answer `write` (the Post box); `queueTyped(to, text, sendNow)`
  adds, queues and, with `sendNow`, sends only that message through `sendMessage`, a failed step stopping the rest;
  `queuePost(message, text, sendNow)` the Post box's same chain; a send already running is reported `SendRunning`,
  #198) and the AI (`rangeAi.ts`: `ask(from: AddTo, typed)` is Ask AI's one step — a non-blank typed text added first
  through `addTyped`, then asked — and `canAsk(from, typed)` its one enabled rule, #124; `rangeAiRules.ts` the pure
  rules it reads: the prompt rule, the held tables, the replay checks; `rangeAiView.ts` the answer's view);
  `RangeThreadBox.vue` offers Queue (primary, first) and Note (outlined, keeps the comment local; Ctrl/Cmd+Enter),
  `RangeMessageEditor.vue` takes its `text` and its `button: ButtonView` from `RangeMessage.vue` and emits
  `submit(text, sendNow)`; only a note gets an Edit draft and only an AI answer a Post draft (#198); Shift held while a
  text field has focus reaches only the box holding that field (#202): the thread box's Queue reads
  `useShiftHeld(field)`, its own textarea (its section also holds the AI answers' Post boxes), a message's
  `useShiftHeld(root)`, its row; every
  thread word is in `rangeThreadText.ts` (`threadPlaceText`: `path:N`, `path:a-b`, `path:-a to +b`, and both paths for a
  renamed file's mixed range; the box header, its label and the AI's place value use it), every AI word in `aiText.ts`; closing asks `aiMayClose` (Keep Changes
  preferred, #111).
  `AiTurn`'s "Thinking and steps" list is capped at 20rem and follows its end through `ui/useFollowEnd.ts`, the server
  log's one follow rule (#124).
  The tree's folder rows show the sum of their files' `+a −r` (#125): `rangeFolderSums.ts` `folderSums` keys git's
  counts by the folder path a row carries (through `fileTree.ts` `folderPaths`, so a joined chain finds its deepest
  folder's sum), built once per list by `RangeApp`, which fills the tree's optional `folder` slot (after the label;
  the merge window passes none) with `RangeCounts.vue`, the one `+a −r` pair of file and folder rows. A folder's pair
  shows only while Shift is held and no text field has focus (#200, #202: `useShiftHeld()` with no `within`;
  otherwise `invisible`, so it keeps its place and the name
  and check do not move); file rows' pairs always show. After it, a folder whose every file below is marked reviewed
  (`reviewedFolders`, same keys; a `changedSinceReview` or unmarked file keeps it out) shows the reviewed file row's
  muted `check`, titled "every file reviewed", its name not muted.
  The sidebar's heading shows what is left to review (#201): `rangeFolderSums.ts` `leftToReview(files, marks)` sums the
  `+a −r` of the counted files whose mark is not `reviewed` (a `changedSinceReview` or unmarked file counts whole,
  `notCounted` files are skipped; `notCounted` when nothing counted is left, which shows nothing). `RangeApp` fills
  `FileList`'s optional `total` slot (between the "Files" heading and the view button; the merge window passes none)
  with a `muted` `RangeCounts` (both counts `text-fg-muted`) as a `role="group"` titled and named "left to review"
  (`rangeText.ts` `LEFT_TO_REVIEW_WORD`).
  The Files header's ⋮ menu copies what is left to review (#204): `RangeApp` fills `FileList`'s optional `menu` slot
  (after the view button; the merge window passes none) with `RangeFilesMenu.vue` given `rangeFolderSums.ts`
  `unreviewedPaths(files, marks, listMode)` — the path of every file whose mark is not `reviewed`, in
  `sidebarOrder` for the shown view. The opener (Lucide `ellipsis-vertical`, "More actions") opens one
  `useDropdownMenu` list with one item, "Copy unreviewed paths": it writes the paths joined by `\n` (no trailing
  newline) through `copyOrSelect` and closes the menu; a failed copy keeps the menu open, reads "Copy failed" until it
  closes and logs `range.copy_unreviewed_failed` with the count. With nothing left the item is `aria-disabled` (still
  focusable), titled "Every file is reviewed", and a click does nothing. Every word is in `rangeText.ts`.
  One rule says a file is reviewed: `rangeReviewed.ts` `isReviewed(marks, file)` (its mark is `reviewed`), read by the
  marks' `counted`, `toggle` and next file, `RangeView`'s Reviewed button, `reviewedFolders`, `leftToReview` and
  `unreviewedPaths`.
  The Reviewed marks (#195, #196): `rangeReviewed.ts` `createRangeReviewed(source, window)` is the window's one mirror
  of the marks — `marks` (`ReadonlyMap<RangeFileId, ReviewMark>`) written only after Rust answered ok (`load` from
  `listReviewed`, a mark, an unmark), `counted` ("N of M reviewed": only `reviewed` marks over `start.files`), `busy`
  (true until the first list answers ok and while a write runs: one write at a time, a click while busy is ignored);
  `toggle(entry)` (a `reviewed` file is unmarked and stays; any other is marked, then the next file in the sidebar's
  order — `fileTree.ts` `sidebarOrder(start.files, listMode)`, #201 — whose mark is not `reviewed` shows, wrapping,
  never itself, through `nextFile.ts` `nextOpen`, the rule `nextUnresolved` uses too), `reviewFromStart(entry)`
  (unmarks), `loadSince(entry)`; failures
  reach the problem bar as `{ action: "reviewed", step: list | mark | unmark | since, path }`. `rangeVisited.ts` holds
  the mounted views (`visited` ≤ `MOUNTED_FILES` 16, `markShown`) and the one view-load rule `loadView(state, entry,
  call, problem)`: a failure unmounts the file's view and reports, a success clears the problem about its path —
  `rangeStore.ts` `loadFile` and `loadSince` both load through it. At start-up `openRange` answers, the threads'
  list starts, `listReviewed` answers (ok or failed) before the first file shows, then GitLab is checked.
  `useRangeController.ts` `viewKind(mark)`: a `changedSinceReview` file opens the since view, any other the whole
  change; `viewParts` for the since view loads `loadSinceReview` (never `loadFile`), shows no threads and builds with
  `startsThreads: false`; `sinceShown` puts the kept text left and today's right (`noText` → `SINCE_NO_TEXT`);
  `takesSearchMove(view, pane)`: in the since view a search hit on the left pane opens the file without moving.
  `RangeApp` keys each `RangeView` by file and view kind, so a mark change remounts it. `RangeView`'s header starts with
  the Reviewed button (`aria-pressed`, the filled Mark-resolved look when reviewed, disabled while `busy`), then the
  file's heading, in the since view the note "Changed since you reviewed it" and "Review from start", and after the
  collapse toggle the count (`role="status"`); the since view's left heading is "As you reviewed it". `RangeFileRow`
  ends a marked row with Lucide `check` (the name muted) or `refresh-ccw-dot` in the warning colour. Every word is in
  `rangeText.ts`.
  The two columns (#203): `RangeView` builds its grid from the store's `diffSplit` (`diffColumns`); the header cell
  between the headings and the strip both carry the columns' `PaneDivider.vue` (`useDiffDivider`), as in
  `CompareView`; a file shown as a sentence keeps a plain header cell and no divider.
  What the window compares (#199): `ipc/rangeDomain.ts` `toRangeStart` keeps `heading` and `totals` as Rust sent them,
  branding `heading.iid` (`isMergeRequestIid`, refused naming `heading.iid`). `rangeText.ts` `columnNames(start) →
  ColumnNames { left, right }` is the one rule naming a side, each a `ColumnName` `named { name, branchedOff, shortId,
  subject }` | `commit { shortId, subject }`: a merge request's left is its target "where <source> branched off", its
  right the source; `a...b`'s left is `a` "where `b` branched off"; `a..b` each typed name; a merge request without
  names the short ids. `RangeApp` computes it once and hands it to each `RangeView`, whose two headers are
  `RangeColumnHeading.vue` (the name emphasised, `branchedOffNote` muted, the short id muted mono, the subject as title,
  words one space apart so a copy reads as shown; the since view's left stays "As you reviewed it"); `columnText` is
  the same name as one line for `rangeSearch.ts` `rangePanes`' titles and `emptyRangeText`. `RangeHeadingLine.vue`, the
  first bar above the views, only on the files screen (`role="group"`, `RANGE_HEADING_LABEL`), shows `headingLine(start)`
  — a merge request's `!iid` (`mergeRequestReference`), title, source chip `→` target chip; an unnamed one's `!iid`
  and the two short ids; a typed range its two names around its own `..`/`...` — then `RangeCounts.vue` with
  `start.totals`, the file rows' `+a −r` colours. Fixture mode's `?heading=mergeRequest|fork|hiddenFork|unnamed`
  replaces the shown case's heading only; an unknown value logs `range.fixture_heading_miss` and keeps it.

### 3.9 `merge-requests` — the GitLab project's open merge requests (plan §2 #128–#139, #149, #151–#153, #158, #162, #169, #171–#173, #176, #179–#184, #187, #193, #208, #212)

Package `yamt-merge-requests`; depends on `gitio`, `range` and `merge-core` among `yamt-*` (`yamt-session` and `yamt-local-merge` only as dev-dependencies, for RK80's test), never on tauri
(`scripts/arch-check.sh`); one `Mutex`, `project.rs` `Remembered` (the login's project, below); besides it, the one
memory across loads is the run's `MergedPairs`, held by the shell and
lent to `check_conflicts` (plan §2 #149). Every glab call goes through `Glab::get`/`Glab::post`/`Glab::send`/`Glab::auth_status`
(§3.2); GitLab, git and launch problems are values, never errors. The writes to GitLab are the re-request mutation,
per people change one `APPEND` or `REMOVE` of one username, and per press in the thread panel one reply, one draft
reply, one resolve or unresolve, or one `bulk_publish` (RK54).

- **Types crossing the IPC** (`lib.rs`, re-exporting `row.rs`, `people.rs`, `labels.rs`, `picture.rs`, `rerequest.rs`, `people_search.rs`, `people_change.rs`, `job_log.rs`, `discussions.rs`, `discussion_thread.rs`, `markdown_preview.rs`, `description.rs`, `links.rs` and
  `list.rs`'s types; the list's row types live in `row.rs`; `GitLabProject` is the shell's, §3.5): `MergeRequestIid`, `Person { username, name, picture:
  PersonPicture }` (`uploaded` — the window asks the scheme by username — | `gravatar { address: GravatarAddress }` |
  `none`), `Reviewer { person, state: ReviewState }` (`requested` | `reviewed` | `approved` | `changesRequested`, folded
  as GitLab's reviewer list does: `approved` first, `UNREVIEWED`/`REVIEW_STARTED`/none → requested, `REVIEWED`/`UNAPPROVED`
  → reviewed, `REQUESTED_CHANGES` → changes requested; an unknown state → requested, warned once per load), `Label {
  title, colors: LabelColors | null }` (`LabelColors { background, text }`, each `#rgb` or `#rrggbb`, else none), `CiStatus` (GitLab's
  fifteen folded into seven: `passed`, `failed`, `running`, `pending`, `canceled`, `skipped`, `manual`; an unknown one
  `pending` with a warning), `WebPage` (a string only `WebPage::job`, `WebPage::merge_request`, `WebPage::note` and `WebPage::linked` make), `FailedJob {
  name, stage, allowFailure, page }`, `Pipeline { status, failedJobs, moreFailedJobs }`, `MergeRequestRow` (`createdAt`
  as GitLab sent it, `author: Option<Person>`, `assignees`, `reviewers: Vec<Reviewer>`, `labels: Vec<Label>` in GitLab's
  order, `openDiscussions` = resolvable − resolved saturating, `approvedBy: Vec<Person>` in GitLab's order,
  `mayRerequest` (your `updateMergeRequest` permission: re-request a review, add and remove people), `page` its
  GitLab page or `None` off https, `size: Option<ChangeSize { additions, deletions, files }>` (the sums over
  `diffStats`, `files` its entry count; +0 −0 for no entries with `diffRefs` set — a computed empty diff —, none
  without `diffRefs` — not yet computed), `readiness: Readiness`, `fromFork`; #138; `hasDescription`: GitLab's
  `description` holds more than white space, #171; `sourceBranch`: GitLab's bare `sourceBranch` as sent, a fork's
  included, #211), `RerequestReply` `requested {
  reviewers }` | `notReviewer` | `notOpen` | `glabMissing` | `notLoggedIn { detail }` | `refused { message }` | `failed
  { message }`, `PeopleSearchReply` `found { people: Person[] }` | `glabMissing` | `notLoggedIn { detail }` | `failed {
  message }`, `PeopleChange { group: PeopleGroup (assignees | reviewers), action: PeopleAction (add | remove), username }`,
  `PeopleChangeReply` `changed { people }` | `unchanged { people }` (`people: MergeRequestPeople { assignees, reviewers }`
  as GitLab answered) | `glabMissing` | `notLoggedIn { detail }` | `refused { message }` | `failed { message }`,
  `DescriptionReply` `read { description: Description { blocks } }` | `glabMissing` | `notLoggedIn { detail }` | `failed
  { message }` with `DescriptionBlock` `paragraph { inlines }` | `heading { level: HeadingLevel }` | `code { language,
  text }` | `list { numbering: ListNumbering, items: DescriptionItem { task: TaskBox, blocks }[] }` | `quote` | `rule` |
  `table { head, body: DescriptionRow { cells: DescriptionCell { header, align: CellAlign, inlines }[] }[] }` |
  `details { open, summary, blocks }`, `DescriptionInline` `text` | `emphasis` | `strong` | `strike` | `code` | `link {
  link: DescriptionLink, inlines }` | `image { image: DescriptionImage, caption, size: ImageSize | null }` | `lineBreak`, `DescriptionLink`
  `page { page: WebPage }` | `refused { address }`, `DescriptionImage` `uploaded { key: UploadKey }` | `web { address }`
  | `refused` (`description/address.rs`, re-exported), `ImageSize` `width { width }` | `height { height }` | `both { width,
  height }` of `ImageLength` `pixels { value }` | `percent { value }` (`description/size.rs`, #184), the thread's types
  (**Threads**, below), `LinksReply` `read { links: DescriptionLinks { epics: LinkedEpic[],
  issues: LinkedIssue[], commits: LinkedCommit[] } }` | `glabMissing` | `notLoggedIn { detail }` | `failed { message }`
  with `LinkedEpic { reference, page, shown: ShownEpic { title, closed } | null }`, `LinkedIssue { reference, page,
  shown: ShownIssue { title, closed, parent: LinkedParent { reference, title, page } | null } | null }`, `LinkedCommit {
  reference, page, title: string | null }` (`shown`/`title` null: GitLab did not show it, "Not found or no access"),
  `Readiness` `ready` | `conflicts { also:
  BlockedReason[], count: ConflictCount }` | `needsRebase` | `checking` | `blocked { reason }` | `mergesCleanly` (yamt's own merge is clean
  while GitLab still checks or keeps a conflict), `ConflictCount` (#208) `counted { lines: LineCounts, paths (the first
  `SHOWN_PATHS` 5 conflicted paths, git's order, lossy UTF-8), morePaths, notText }` | `notCounted { why:
  NotCountedReason }` (`checking` — GitLab's answer before the check reports — | `gitTooOld` | `noRemote` |
  `remoteUnreachable` | `commitsUnknown` | `headMoved` | `fetchFailed` | `gitFailed` | `tooSlow`), `LineCounts`
  merge-core's (§3.1), `BlockedReason` (GitLab's
  `DetailedMergeStatus` in yamt's words: `draft`, `discussions`, `approvals`, `pipelineMustPass`, …, `other { status
  }`), `MergeRequestPage { me, rows }`, `CheckedRow { iid, readiness }` (a row the local check changed, or a GitLab conflict it could not count, with why), `ListEnd` `loaded` | `cut { limit }` |
  `glabMissing` | `notLoggedIn { detail }` | `failed { message }`, `OpenReply` `opened` | `alreadyOpen` | `preparing` |
  `notOpen` | `noRemote` | `fetchFailed` | `missingCommit` | `startFailed` | `glabMissing` | `notLoggedIn` | `failed`,
  `PageOpened` `opened` | `notOffered` | `failed`, `ResolveRefusal` `notOpen` | `fromFork` | `noRemote { project }` |
  `glabMissing` | `notLoggedIn { detail }` | `failed { message }`; `RangeToOpen { root, spec, project, iid, names }` (`project`
  the logged-in project's full path, for `--review-of`, #195; `names` the `MergeRequestNames` the window shows, #199),
  `MergeRequestChanges { to_open: RangeToOpen, resolved }` and `ResolveTarget { root, iid, remote, branch, target }`
  (not IPC). `PAGE_SIZE` 100,
  `MAX_MERGE_REQUESTS` 500, `MAX_FAILED_JOBS` 50.
- **Detection** (`detect.rs`, #130): `gitlab_repository(folder)`: `Repo::discover`, `Repo::remote_urls`,
  `Repo::common_dir`, no network and no glab; a remote is on GitLab when its URL's host (scp-like or
  `scheme://[user@]host[:port]`; never a local path, `file://` or a drive letter) is `gitlab.com`, has a dot-label
  starting with `gitlab`, or is `GITLAB_HOST`/`GL_HOST`. `GitLabRepository` holds the `Repo`, only those remotes, in
  config order (`gitlab_remotes`), and the remembered project (`Remembered`, private to `project.rs`).
- **The remembered login and project** (`project.rs`, #187, RK75): `GitLabRepository::logged_in_project(glab)`, the one
  path of all 13 actions (the list, opening, resolving, re-requesting, the job log, the discussions, the people search
  and change, the description, its links, the thread, its writes and the preview), answers the remembered `Project`;
  else `glab auth status` (logged out → `NotLoggedIn` with glab's first line, failed → `Failed`) and `glab api
  projects/:fullpath`, remembered when found. `Remembered { project: Mutex<Option<Project>> }` is locked while asking,
  so actions started together ask once; a refusal is never remembered; one `info` line per ask (outcome only). What
  forgets (each one `info` line with its reason): `forget_project` (the shell's `ask_gitlab_again`, `refresh`), and
  `logged_out_after(glab, words)`, applied once by each action to the failure it is about to reply with after the
  project was found (a read's `Failed` words through `refusal`, which turns them into a `ProjectRefusal`; a write's
  `HttpAnswer::glab_line`; `NO_PROJECT`). `lost(words)` reads the login gone (`login`) for words ending `(HTTP 401)`,
  GraphQL's `glab: Invalid token` or GitLab's "does not exist or you don't have permission" denial, the project gone
  (`project`) for `404 Project Not Found` or `NO_PROJECT`, nothing for a 403 or any other words (each measured with
  glab 1.126.0 against gitlab.com, `tests/glab/README.md`). After a forget, one `glab auth status`: logged out → the
  action replies `NotLoggedIn { detail }`, else its own failure words as before; the action's call is never repeated
  (RK54). Without a token glab still calls GitLab anonymously, so after a logout while yamt runs a public project's
  reads answer what anyone may see until a refresh button forgets (owner #2423); writes, a thread read and a private
  project still answer "not logged in".
- **The list** (`project.rs`, `query.rs`, `page.rs`, `readiness.rs`, `list.rs`, #131, #138, #151): glab missing → `GlabMissing`;
  `logged_in_project` (above; `ProjectRefusal` → `ListEnd`/`OpenReply`/`ResolveRefusal`/`RerequestReply`/`PeopleSearchReply`/`PeopleChangeReply`/`DescriptionReply`/`LinksReply`/`DiscussionsAnswer`/`JobLogReply`/`DiscussionThreadReply`/`DiscussionWriteReply`/`MarkdownPreviewReply` by `From`) → `NotLoggedIn`/`Failed`, else
  `Project { full_path, web_path, web_origin }` (`web_path`:
  the `web_url` after the origin, so any sub-path GitLab is installed under stays; origin and path only on https,
  else `None` and empty); then at most 5 pages of the one single-line GraphQL query (`list_args`: `api graphql -f query=… -f
  fullPath=<path> -F first=100 [-f after=<cursor>]`; 172 of GitLab's complexity limit of 250 logged in on gitlab.com; it asks
  `description` (folded to `hasDescription`, the text never kept), `author { username name avatarUrl }`, `avatarUrl` on
  assignees, reviewers and approvers, reviewers' `mergeRequestInteraction { approved reviewState }`, `userPermissions {
  updateMergeRequest }`, labels' `color textColor`, `detailedMergeStatus conflicts diffStats { additions
  deletions } diffRefs { baseSha } sourceProjectId targetProjectId sourceBranch targetBranch diffHeadSha` too (the 172
  measured before the one scalar `sourceBranch` was added) — never `diffStatsSummary`, beside which gitlab.com answers
  `CONFLICT` for clean merge requests in a list), each its own glab call handed to `on_page` as a `ListedPage { page,
  pictures: Vec<OfferedPicture> }` (the page's uploaded pictures, one per username, the last named) as
  it arrives; a 5th page with more to come → `Cut { limit: 500 }`; a failing page → `Failed`, the pages sent stay;
  GraphQL `errors` win over `data`; the first page's `queryComplexity` logged at info. `list_merge_requests` returns
  `Listed { end, to_check: Option<ConflictCheck> }`: `None` when no project was reached, else every sent row's iid,
  `targetBranch`, `diffHeadSha` (`None` when missing or not a commit id) and GitLab's merge (`page.rs` builds each
  row with its `RowToCheck`). `readiness.rs` `GitLabMerge::read(status, conflicts, draft)` keeps GitLab's answer once
  per row; `readiness()` folds the status and the `conflicts` flag into one state: a conflict (the flag or `CONFLICT`)
  comes first, with the status's blocked reason and then `draft` for a draft in `also`; else the status alone
  (`merge_status`: unknown → `blocked { other }` with a warning, none → `checking`); GitLab's conflict carries `count:
  notCounted { checking }`. `readiness_after(&Merged)` (`Merged` `Clean` | `Conflicts { count }`, what `MergedPairs`
  keeps per pair) lets yamt's merge decide the conflict instead of the flag (`Conflicts` → `conflicts { also, count }`;
  `Clean` → `ready` for `MERGEABLE`, `mergesCleanly` for `CONFLICT` or not yet checked, else the status's own state);
  `uncounted(why)` is GitLab's own conflict with `why` in place of `checking`, none when GitLab answers no conflict.
  `is_from_fork`: a
  `sourceProjectId` other than the target's, or null.
- **The local conflict check** (`check.rs`, `check/merges.rs`, `conflict_count.rs`, #149, #208): `check_conflicts(repository, &ConflictCheck, &mut MergedPairs,
  on_checked) -> CheckSummary`, on the calling thread: no row with a head → nothing runs; a row without `diffHeadSha`
  or whose target holds `:` leaves with `commitsUnknown` before git runs (`leave_without_commits`); `Repo::version` →
  `merge_tree_supported` (false → stop `gitTooOld`, "git X.Y cannot merge without a checkout (needs 2.38)"; `require_merge_tree`; `version` failing → `gitFailed`); `remote_for`
  (none → stop `noRemote`, "no remote of the repository names the project <path>"); one `Repo::remote_refs` of `refs/heads/<t>`
  per distinct target (`open.rs` `branch_ref`, a target holding `:` left out) and `refs/merge-requests/*/head`
  (`REMOTE_REFS_TIMEOUT` 20 s; a failure stops `remoteUnreachable`, "ls-remote: …"); per row with a head: a ref not advertised → kept, `commitsUnknown`;
  `refs/merge-requests/<iid>/head` (`head_ref`) other than `diffHeadSha` → moving, kept, `headMoved`; else the pair (target tip,
  `diffHeadSha`). A pair in `MergedPairs` is decided at once (remembered, its count with it); the others' commits go through one
  `Repo::missing_commits` (a failure stops `gitFailed`) and at most one `fetch_without_refs` of the refs whose commits are missing (`FETCH_TIMEOUT`;
  a failure, "fetch: …", drops only the rows that needed it, `fetchFailed`); then `merge_and_send` (`check/merges.rs`):
  each distinct pair's `merged` — `Repo::merge_tree` (`MERGE_TIMEOUT` 10 s; timed out → `tooSlow`, another failure →
  `gitFailed`) and, on conflicts, `conflict_count` by the same deadline from the merge's start —, `MERGES_AT_ONCE` 2 at
  a time in scoped threads (`merged_in_finishing_order`), none started after `MERGE_PHASE_LIMIT` 60 s (their rows
  `tooSlow`), a panic caught as a failed merge; each `Merged` goes into `MergedPairs` (never cleared) and each row of
  the pair whose `readiness_after` differs from `readiness()` goes to `on_checked` as a `CheckedRow`, in finishing order
  (a counted conflict always differs from GitLab's `checking`). When the check ends, the reasons' sweep
  (`uncounted_rows`): each row GitLab calls conflicting that no local merge decided goes to `on_checked` through
  `uncounted` with the reason recorded where it left the check, else the stop's reason (a row's own reason found
  before the stop wins). The count (`conflict_count.rs`, RK80): the stages grouped by path in git's order; the first
  `SHOWN_PATHS` 5 paths named, the rest `morePaths`; a path with a link or submodule stage, without either side, or not
  UTF-8 is `notText` unread (`may_be_text`, the merge window's file rule); one `local_blob_sizes` over the rest's
  stages (a blob the clone lacks → `gitFailed`), a file with a side over `MAX_TEXT_BYTES` `notText` unread; then one
  `local_blob_reader`, one file's three sides in memory at a time (a missing base empty, a missing side = base),
  merge-core's `decode_texts` (not text → `notText`), `compute_chunks(base, source, target, &Options::default())` — the
  source as local, the window's own call — and `line_counts`, summed by `LineCounts::saturating_add`; a read error →
  `gitFailed`, the deadline passed between two files → `tooSlow`.
  Writes no ref, no `FETCH_HEAD`, no index, no working tree, fetches no blob; one log line per load (`CheckSummary`: rows, merges,
  fetched refs, remembered, moving, kept, the first problem; `warn` with a problem, else `info`).
- **Opening** (`open.rs`, `remote.rs`, #132, #206): `merge_request_changes(repository, glab, iid)`: glab, logged in, the
  project, then the details query asked afresh (`state title sourceBranch targetBranch sourceProjectId targetProjectId
  sourceProject { namespace { fullPath } } diffRefs`; not `opened` → `NotOpen`, no `diffRefs` → `Preparing`), whose
  title and branches become `MergeRequestNames` (#199: `shown_source` names a fork's source `<namespace full
  path>:<branch>` as GitLab's page does, `(fork) <branch>` when GitLab sends no `sourceProject`; the fetch reads the
  target from it, the one place it is held); both commits
  local → no fetch, else `remote_for` (the first GitLab remote whose URL, without a final `/` and `.git`, ends in
  `/<full_path>` or `:<full_path>`, any case; none → `NoRemote`) and `Repo::fetch_without_refs` of
  `refs/merge-requests/<iid>/head` and `refs/heads/<target>` (`head_ref`, `branch_ref`: the one place each ref is
  built, shared with `check.rs`; `FetchFailed`; a target holding `:` → `Failed`, `branch_ref` through
  `require_branch_name`); then
  `Resolved::resolve` of `<base>..<head>` (`MissingCommit`, 7 characters) → `MergeRequestChanges { to_open, resolved }`,
  taking no lock (the terminal's `--unreviewed`, §3.5). `prepare_open(repository, glab, iid, range_dir)` is
  `merge_request_changes` then a `PairLock::take` probe let go at once (`AlreadyOpen`); `Ok(RangeToOpen)` for the
  shell to start (§3.5).
- **Resolving** (`resolve.rs`, #139): `prepare_resolve(repository, glab, iid)`: glab (`GlabMissing`),
  `logged_in_project`, then the branches query asked afresh (`branches_args`: `state sourceBranch targetBranch
  sourceProjectId targetProjectId`; no merge request or not `opened` → `NotOpen`), `is_from_fork` → `FromFork`, a
  branch holding `:` → `Failed` (`require_branch_name`), `remote_for` none → `NoRemote { project }`; `Ok(ResolveTarget)`
  for the shell to hand to `yamt_local_merge::start` (§3.10). Nothing is fetched or written.
- **People and pictures** (`people.rs`, `picture.rs`, #151, #152, #173, RK53): `People` turns GraphQL user nodes into
  `Person`s and `Reviewer`s, collecting the page's `OfferedPicture`s and the review states yamt does not know.
  `avatar_source(origin, avatar_url)` is the only maker of both avatar addresses: `Uploaded(PictureAddress)` for a path
  starting with `/`, or an `https` address of the project's origin, whose path is
  `(/segment)*/uploads/-/system/user/avatar/<digits>/<file>` (segments of `[A-Za-z0-9._~-]` — `web_page.rs`
  `is_path_segment`, no `..` —, an optional query of `[A-Za-z0-9=&._-]`); `Gravatar(GravatarAddress)` for
  `https://secure.gravatar.com` or `https://www.gravatar.com` with the path `/avatar/<32 or 64 hex digits>` and a query of
  `[A-Za-z0-9=&%._-]`; anything else (`http`, another host, a custom Gravatar host, null) → none, initials. A
  description's upload address is made only by `description/address.rs` (`PictureAddress::upload(route, web)`, crate-only,
  below). A `PictureAddress` never reaches the window. `fetch_picture(glab, root, address)` (`fetched` with an injected
  getter): an avatar is `Glab::get` of `api <address>`; an upload is `api <its uploads API route>`, then, only when glab's
  line ends in `(HTTP 403)` or `(HTTP 404)` (`page.rs` `FORBIDDEN`, `NOT_FOUND`), `api <its web address>` — glab 1.126.0
  follows a GET's redirect itself, so a `glab: HTTP 3xx` yamt sees is an error, never retried —; then PNG, JPEG, GIF or
  WebP by their first bytes (`ImageKind`, its `mime`) and at most `MAX_PICTURE_BYTES` 1 MiB (an avatar) or
  `MAX_UPLOAD_BYTES` 10 MiB (an upload), else `Err` ("larger than N MiB").
- **Re-requesting a review** (`rerequest.rs`, #153, RK54): `rerequest_review(repository, glab, iid, username) ->
  RerequestReply`: glab (`GlabMissing`), `logged_in_project`, then the reviewers asked afresh (`reviewers_args`: `state
  reviewers { nodes { id username name avatarUrl mergeRequestInteraction { approved reviewState } } }`; no merge
  request or not `opened` → `NotOpen`); not among them → `NotReviewer`, nothing written; still awaiting review
  (`is_awaiting_review`) → `Requested` with the fresh reviewers, nothing written; else the one write,
  `mergeRequestReviewerRereview(projectPath, iid, userId)` through `Glab::post` with the JSON body on stdin
  (`GRAPHQL_BODY_ARGS`: `api graphql --input -`): its first `errors` entry → `Refused`, glab's failure or a top-level
  GraphQL error → `Failed`, else `Requested` with the reviewers it answered. One log line per ask (iid and outcome,
  never a name or a message). The re-request never adds a reviewer; adding and removing people is the next paragraph.
- **People** (`people_search.rs`, `people_change.rs`, #169, RK53, RK54, RK64): `search_people(repository, glab, text)
  -> FoundPeople { reply: PeopleSearchReply, pictures }`: glab (`GlabMissing`), `logged_in_project`, then one
  `query.rs` `people_search_args` call — `project(fullPath) { autocompleteUsers(search: $search) { username name
  avatarUrl } }` as GitLab's own merge-request dropdown asks (GitLab 16.3+; at most 20, GitLab's
  `Autocomplete::UsersFinder::LIMIT`), the text as `-f search=<text>`, a raw field glab never reads as `@file` —; glab's
  failure or the first GraphQL error → `Failed` (an older GitLab's "Field 'autocompleteUsers' doesn't exist" included),
  else `Found` in GitLab's order with each found person's uploaded picture (`OfferedPicture`, one per username); nothing
  is written. `change_people(repository, glab, iid, change) -> ChangedPeople { reply: PeopleChangeReply, pictures }`:
  glab, `logged_in_project`, then one `query.rs` `people_change_body` through `Glab::post` with the JSON body on stdin
  (`GRAPHQL_BODY_ARGS`), nothing read before it: `mergeRequestSetAssignees` or `mergeRequestSetReviewers` aliased
  `changed:`, `assigneeUsernames`/`reviewerUsernames: [username]` and `operationMode` `APPEND` (add) or `REMOVE`
  (remove), the username a variable, never in the query text, so GitLab applies the change to its own list at that
  moment (never `REPLACE`, never a whole list); the payload's first `errors` entry → `Refused`; glab's failure, a
  top-level GraphQL error or an answer naming no merge request (`page.rs` `NO_MERGE_REQUEST`, the re-request's too) →
  `Failed`; else both answered lists as `MergeRequestPeople` (the list's `People` fold), `Changed` when the answered
  group shows the change (`is_shown`: an added username listed, a removed one not, ASCII case ignored as GitLab's
  `unresolved_usernames` does), else `Unchanged` (GitLab Free's one assignee and one reviewer, no permission, an unknown
  user), with every uploaded picture of both lists. One `info` line each: the search's outcome and count, the change's
  iid, group, action and outcome, never a text, a username or a message.
- **A failed job's log** (`job_log.rs`, #158, RK57; GitLab's job page as the reference): `JobLog { text, cut }` (the
  log as GitLab stores it, colour codes and all, non-UTF-8 bytes as U+FFFD; `cut` when earlier lines were left out) and
  `JobLogReply` `log { log }` | `notOffered` | `noLog` | `glabMissing` | `notLoggedIn { detail }` | `failed { message }`.
  `read_job_log(repository, glab, page) -> JobLogReply`: glab (`GlabMissing`); a page that is not
  `…/-/jobs/<digits>` (`WebPage::job_parts`, the one split `WebPage::job` shares) → `NotOffered` before any glab run;
  `logged_in_project` (`ProjectRefusal` → `JobLogReply` by `From`); `trace_route` — `projects/<the page's own project path,
  "/" as "%2F">/jobs/<n>/trace`, the path after the project's origin and without the sub-path GitLab is installed under,
  so a fork's job is asked from the fork; another origin → `NotOffered` — read whole through `Glab::get` (no `Range`
  header, no `byte_offset`); an empty answer or glab's line ending in `(HTTP 404)` → `NoLog`, any other failure →
  `Failed` in glab's words; `tail`, GitLab's `Stream#limit`: at most `MAX_LOG_BYTES` (500 KiB,
  `Stream::LIMIT_SIZE`) whole, else the last 512,000 bytes from just after their first `\n` (the line the cut lands in
  dropped, even a whole one; no `\n` → empty) with `cut`; then lossy UTF-8. One `info` line per call: the page, the
  outcome's kind, the bytes read and `cut`, never the text. Nothing is kept here: the shell keeps the run's logs.
- **Open discussions** (`discussions.rs`, `discussions/{answer,id,mentions,offers,pages,turn}.rs`, #162, #179, #193,
  RK41, RK53, RK60, RK61, RK71):
  `RowDiscussions { iid, answer }`, `DiscussionsAnswer` `open { discussions }` (GitLab's order) | `glabMissing` |
  `notLoggedIn { detail }` | `failed { message }`, `OpenDiscussion { id: DiscussionId, place, earlier: TurnComment[],
  last: DiscussionNote, first: FirstComment }` (the turn data: `earlier` every person note before the last, oldest
  first, so `earlier[0]`, else `last`, started it; `first` that starter's `createdAt` (as sent) and `body: Description`,
  its `bodyHtml` through `described_on` on the merge request's page — the description's reducer and allow-list, never
  the raw text, request `request-mr-person-discussions.md` D1, D2), `TurnComment { author: Option<Person>, mentions }`,
  `DiscussionPlace` `overview` | `file { path, line }` (the first person note's `position`: `newLine`, else `oldLine`),
  `DiscussionNote { author: Option<Person> (People::person), createdAt (as sent), text (the raw body), page:
  Option<WebPage>, mentions }`, `Mention { username, name }`; the shell's `ReadDiscussions { rows, pictures, pages,
  uploads }` (`pages` every last note's page and every first comment's link pages, `uploads` the first comments'
  uploads, each once in the order first named: `offers.rs` `Offers`, the discussions read's and the thread read's one
  collector). `DiscussionId` (`id.rs`) is a string
  of 40 lowercase hex digits: `from_gid` the one reader of GitLab's `gid://gitlab/Discussion/<hex>`, `TryFrom<String>`
  ("not a discussion id") the one door for the window's. `read_discussions(repository, glab, iids) -> ReadDiscussions`
  answers the first `DISCUSSION_BATCH` 10 distinct iids in the asked order, nothing and no glab run for none: glab
  missing → each `GlabMissing`; `logged_in_project` refused → each `NotLoggedIn`/`Failed` (`From<ProjectRefusal>`); one
  `query.rs` `discussions_args` call for the batch (the one-line `discussions_query`, `-F iids=<JSON array of strings>
  -F first=<count>`, reading per merge request `discussionLocked` and `userPermissions { createNote }`, per discussion
  its `id`, `resolvable`, `resolved`, `userPermissions { resolveNote }` and `notes(first: NOTES_READ 200)` with each
  note's `bodyHtml`, `lastEditedAt`, `lastEditedBy`; 88 of 200 for 20 merge requests logged out, 64 of 250 for 10 busy
  ones logged in, 46 for one), its failure or GraphQL `errors` → each `Failed`; per row, `hasNextPage` → the same query
  for that iid alone with `-f discussionsAfter=<endCursor>` (`pages.rs` `later_page`, shared with the thread read), at most
  `MAX_DISCUSSION_PAGES` 10 pages of `DISCUSSIONS_PER_PAGE` 100 (more → "more than 1,000 discussions"), a failing later
  page, a missing cursor or an iid the answer does not name fails that row alone. The batch size, measured logged in on
  gitlab-org/gitlab on 2026-11-04 with the 20 open merge requests with the most comments of the 100 last updated: 20
  took 31.7 s and GitLab answered "Timeout on MergeRequest.iid"; their first 10 took 23.5 s (2.7 MB) and their second
  10 12.2 s; the older query without `bodyHtml` (`notes(last: 20)`) took 19.7 s on the same first 10. 23.5 s is past
  `GLAB_TIMEOUT` 20 s, so "Load fully" fails such a batch's ten rows, with no retry; the 20-row batch of the older query
  failed the same rows. Open = `resolvable && !resolved`; `turn.rs` `person_notes` keeps the notes with `system:
  false` (a bot's note counts; a system note is never read for anything), and a discussion whose notes have
  `hasNextPage` fails its row ("a discussion has more than 200 notes; yamt reads no further"), as does an id yamt
  cannot read ("GitLab sent a discussion id yamt cannot read"); a discussion with no person note is left out;
  `open_discussion` (`turn.rs`) is the one builder of `OpenDiscussion` (the box, a row's reload and the thread); it adds
  the last note's page, then the first comment's pages and uploads, to the read's `Offers`. `mentions.rs`
  `mentions_in`: each `a[data-reference-type="user"][data-user]` of a note's `bodyHtml` without `data-group` or
  `data-project` (a group, `@all`), its username the `href`'s last path segment when `[A-Za-z0-9_.-]+`, its name the
  `title`, else the username; document order, each username once; text and code spans never count
  (`UserReferenceFilter`). A note's `url` is a page only through `WebPage::note`; uploaded pictures one per username
  (`list.rs` `one_per_username`). One `info` line per call (asked, answered, failed, queries, pages, uploads, the batch's
  `queryComplexity`), never a name, a body or an address. `unread_discussions(iids, message)`: the same batch cut, each
  `Failed { message }`.
- **One person's activity** (`activity.rs`, `activity/{answer,pages,entries,kinds,commits}.rs`, `query.rs`, #212, RK53,
  RK60, RK75, RK84): `RowActivity { iid, answer: ActivityAnswer }`, `ActivityAnswer` `read { entries }` (in no promised
  order) | `glabMissing` | `notLoggedIn { detail }` | `failed { message }`, `ActivityEntry { at (GitLab's ISO 8601, as
  sent), what: Activity }`, `Activity` `commits { count, titles }` | `comment { role: CommentRole started | replied,
  place: DiscussionPlace, text (the raw body), page: Option<WebPage> }` | `resolved { place, page }` | `approved` |
  `unapproved` | `requestedChanges` | `markedReady` | `markedDraft` | `editedTitle` | `editedDescription` | `reviewers {
  text }` | `assignees { text }` (GitLab's sentence as sent) | `labels { added, removed }`; an entry names no person
  (every entry is the asked person's); the shell's `ReadActivity { rows, pages }`. `read_activity(repository, glab,
  username, iids) -> ReadActivity` answers the first `ACTIVITY_BATCH` 10 distinct iids in the asked order
  (`discussions.rs` `first_distinct(iids, count)`, the discussions read's cut too), nothing and no glab run for none.
  `ACTIVITY_BATCH` was measured logged in on gitlab-org/gitlab on 2026-12-31: the 10 busiest open merge requests took
  7.7–9.0 s (score 109 of 250), under half of glab's deadline. glab missing → each `GlabMissing`; `logged_in_project`
  refused → each `NotLoggedIn`/`Failed`; one `query.rs` `activity_args` call for the batch (the one-line `query
  MergeRequestActivity`: per merge request a page of `DISCUSSIONS_PER_PAGE` 100 notes, system notes included, with
  `systemNoteMetadata { action }`, the author's username, `body`, `createdAt`, `url`, `position` and `discussion { id
  resolvedAt resolvedBy }`, and a page of 100 `resourceLabelEvents`; `merge_requests_args` shared with
  `discussions_args`); its failure or GraphQL `errors` → each `Failed` through `repository.refusal` (RK75). A merge
  request with an unfinished connection is asked alone (`activity/pages.rs` `every_page`: `-F iids=[<iid>] -F first=1`,
  `-f notesAfter=<cursor>` only while its notes are unfinished, `-f labelsAfter=<cursor>` only while its label events
  are; a finished connection's re-sent nodes ignored), at most `ACTIVITY_PAGES` 10 queries per merge request (more →
  "more than 1,000 notes"); a failing later page, a page without its cursor (`page.rs` `next_cursor`, shared with the
  list) or an iid the answer leaves out (`page.rs` `not_sent`, shared with the discussions read) fails that row alone.
  `activity/entries.rs` `person_entries` keeps only what the asked username did, compared exactly: a non-system note →
  `comment` (`started` for the first non-system note of its `discussion.id` in the read, else `replied`; the place of
  that first note through `discussions/turn.rs` `place_of`; `page` only through `note_page`, `WebPage::note`); a
  discussion `resolvedBy` the person → one `resolved` at `resolvedAt` with its first note's place and page (GitLab
  records no unresolve, so a resolve undone later is gone and no "reopened" entry exists); label events grouped by
  identical `createdAt` in GitLab's order (a null `label` skipped, an empty group dropped). `activity/kinds.rs`
  `system_activity` reads a system note by `systemNoteMetadata.action`: `commit`, `approved`, `unapproved`,
  `requested_changes`, `title` (exactly GitLab's `READY_NOTE` → `markedReady`, starting "marked this merge request as
  **draft**" → `markedDraft`, else `editedTitle`), `description`, `reviewer`, `assignee`; every other action
  ("resolved all threads", `outdated`, `cross_reference`, `reviewed`, …) or none is dropped. `activity/commits.rs`
  `commits_of`: `count` from the first line `added <N> commit(s)` (else the note is dropped and counted `unreadable`),
  `titles` each `li` (`dom_query`, unescaped) whose text is `<7–40 hex digits> - <title>`, never a range id, an `li`
  with markup (`from branch <code>…</code>`) or GitLab's one folded `1 earlier commit`. The read's `pages` hold every
  entry's page once per row. One `info` line per call (asked, answered, failed, entries, unreadable, pages, queries,
  score, limit), never a name, a body or an address. `unread_activity(iids, message)`: the same batch cut, each
  `Failed { message }`.
- **Threads** (`discussion_thread.rs`, `discussion_thread/{read,drafts,write}.rs`, `markdown_preview.rs`,
  `query/rest.rs`, #180–#182, RK41, RK53, RK54, RK60, RK61, RK66): `read_discussion_thread(repository, glab, iid,
  discussion) -> ReadThread { reply: DiscussionThreadReply, pages, uploads, pictures }`, `DiscussionThreadReply`
  `read { thread: DiscussionThread }` | `notFound` | `glabMissing` | `notLoggedIn { detail }` | `failed { message }`,
  `DiscussionThread { discussion: OpenDiscussion (built by `open_discussion`, resolved or not), resolved, comments:
  DiscussionComment[], drafts: PendingDraft { text }[], pending, commenting: Commenting, mayResolve }`,
  `DiscussionComment { author, createdAt, edited: NoteEdit { at, by } | null, body: Description, page }`, `Commenting`
  `allowed` | `locked` | `notAllowed`. The read: glab missing → `GlabMissing`; `logged_in_project`; the discussions
  query for `[iid]` (`discussions/pages.rs` `merge_request_page`), then its later pages (`later_page`) only until one holds
  the asked id (no GraphQL field reads one discussion); the merge request missing, a failing page or the 200-note rule
  → `Failed`, the id on no page (or a discussion with no person note) → `NotFound`; `commenting`: `createNote` →
  allowed, else `discussionLocked` → locked, else not allowed; `mayResolve` = `resolvable && resolveNote`; every person
  note a comment, its `bodyHtml` only through `described_on` on the merge request's page (the description's reducer and
  allow-list), edited as GitLab's `Note#edited?` (`lastEditedBy` named and `lastEditedAt` after `createdAt`; resolving
  moves `lastEditedAt` alone); then one `Glab::get` of `draft_notes_args` (`api --paginate
  projects/<path, "/" as "%2F">/merge_requests/<iid>/draft_notes`; `drafts.rs` `drafts_in`: one JSON array or one per
  page, a draft whose `discussion_id` is the id's hex shows its `note` as written, every draft counts for `pending`),
  its failure → `Failed`. `pages` every comment's page then its links' pages, `uploads` every upload, once each in
  order through one `Offers` (the starter's described twice, once as a comment and once as `first`, offered once),
  `pictures` the authors' and editors' one per username, all empty unless `read`; four glab runs per open
  (login, project, discussions, drafts). The writes (`write.rs`): `ReplyKind` `comment` | `draft`;
  `reply_to_discussion(repository, glab, iid, discussion, kind, text)` (a blank text → `refused` "There is nothing to
  send." before any glab run; the text sent as written), `resolve_discussion(…, discussion, resolve)`,
  `submit_review(…, iid)` → `DiscussionWriteReply` `sent` | `refused { reason }` | `glabMissing` | `notLoggedIn {
  detail }` | `failed { message }`: glab missing → `GlabMissing`, `logged_in_project`, then exactly one `Glab::send` of
  the write's argv and body (`query/rest.rs`: `POST …/discussions/<id>/notes` `{ body }`, `POST …/draft_notes` `{ note,
  in_reply_to_discussion_id }`, `PUT …/discussions/<id>` `{ resolved }`, `POST …/draft_notes/bulk_publish` `{}` — no
  `reviewer_state`, never an approval —, each `api --include --method <m> <route> --input -`, the body by
  `serde_json`); 2xx → `sent` (the body not read), 4xx → `refused` with `HttpAnswer::reason`, any other status →
  `failed` with it, no HTTP answer → `failed` in glab's words; one `info` line per write (iid, kind `comment` | `draft`
  | `resolve` | `unresolve` | `submit`, outcome, status), never the text, a name or the id. The preview
  (`markdown_preview.rs`): `preview_markdown(repository, glab, iid, text) -> ReadPreview { reply:
  MarkdownPreviewReply, pages, uploads }`, `MarkdownPreviewReply` `read { preview: Description }` | `glabMissing` |
  `notLoggedIn { detail }` | `failed { message }`: a blank text → `read` with no blocks and no glab run; else glab,
  `logged_in_project`, one `Glab::post` of `api --method POST markdown --input -` with `{ text, gfm: true, project:
  <full path> }` (a read: no `--include`), the answer's string `html` through `described_on`, else `failed` "GitLab's
  preview is not JSON with html"; one `info` line (iid, outcome, blocks, pages, uploads). Measured logged in on
  gitlab.com (2026-11-04): the playground's !1 thread fields in 0.9 s, score 46; `POST markdown` `201` with `{ html }`
  in 0.7 s, its user links absolute. `project.rs` folds `ProjectRefusal` into the three replies too. The window asks for a
  preview only for a text `localPreview` leaves to GitLab (§5.2, #186). GitLab's corpus,
  `frontend/fixtures/markdown/gitlab-preview.json` (87 entries `{ name, text, html, blocks, local }`, recorded once on
  gitlab.com through that call; `blocks` the reducer's output; `local` whether yamt draws it), is read by
  `description/tests/corpus.rs`: every `html` reduces through `described` to its `blocks`, and no `local` entry holds a
  link, image, details or task box, nor in its html an emoji, math, a diagram, a reference or a link.
- **Description** (`description.rs`, `description/html.rs`, `description/address.rs`, `description/element.rs`, #171–#173,
  RK41, RK53, RK66): `read_description(repository, glab, iid) -> ReadDescription { reply: DescriptionReply, pages:
  Vec<WebPage>, uploads: Vec<OfferedUpload { key: UploadKey, address: PictureAddress }> }`: glab (`GlabMissing`),
  `logged_in_project`, then `fetch_description` (the one request for a description, `read_links` reuses it: `query.rs`
  `description_args`, `MergeRequestDescription { project(fullPath) { mergeRequest(iid) { descriptionHtml } } }`, 10 of
  200 logged out, asked afresh on every call; `Err` with glab's or a GraphQL error's words, `project: null` →
  `NO_PROJECT`, `mergeRequest: null` → `NO_MERGE_REQUEST`, each `Failed` in the reply; `descriptionHtml: null` → empty);
  `described_on(project, iid, html)` builds `base` and calls `html.rs` `described(html, base)`, which parses
  it with `dom_query` and walks it on an allow-list: paragraphs (an inline run beside blocks becomes one; `div` ends a
  run), headings h1–h6, code (`element.rs` `code`: `data-canonical-lang`, else `lang`; the `<pre>`'s text, one final
  newline dropped), lists (`ol start`; `element.rs` `task_box`: GitLab's `task-list-item-checkbox` as the item's first
  element or text, or its first `<p>`'s, → `done`/`open`/`inapplicable`, else `none`), quotes, rules, tables
  (`element.rs` `align`: `align="center"`/`"right"` as gitlab.com writes it, else exactly `text-align: center`/`right`,
  the one style GitLab's sanitizer keeps on a cell, → `center`/`end`, else `start`), `<details>` (`open`, its `summary`;
  a `summary` elsewhere gives nothing); inlines text, emphasis, strong, strike, inline code, line break, links and
  images (`data-src` before
  `src`; the caption `alt`, else `title`, else the address as written; the `size` from the `<img>`'s `width` and
  `height`, each only in GitLab's form `\A\d{1,4}(%|px)?\z` (Banzai `AttributesFilter::VALID_SIZE_REGEX`; a bare number
  is pixels; `size.rs` `image_length`/`image_size`: width, height or both, none when neither side is in that form, #184);
  an image or link inside a link is lifted out
  after it, a link left with no or only white-space content dropped; a heading's anchor link leaves nothing). No
  attribute crosses but these typed fields; unknown elements give their content; `LEFT_OUT` (`script`, `style`,
  `template`, `noscript`, `iframe`, `frame`, `frameset`, `object`, `embed`, `applet`, `video`, `audio`, `source`, `track`,
  `canvas`, `svg`, `math`, `link`, `meta`, `base`, `head`, `title`, `button`, `select`, `textarea`, `option`, `input`
  but the task box) and comments give nothing; content deeper than `MAX_NESTING` 32 is left out. `base` is the merge
  request's GitLab page (`WebPage::merge_request`; `None` off https). `address.rs` makes every address: `link_of` → an
  `http`/`https` address, absolute or `Url::join`ed on `base`, is `page { page }` through `WebPage::linked` (`url`'s
  serialisation: no space, quote or control character), anything else (`mailto:`, `file:`, `javascript:`, `data:`, a
  relative address without `base`, unreadable) `refused { address }` as written; `image_of` → blank or not `https`
  after resolving → `refused`; an upload → `uploaded { key }` plus its `OfferedUpload`; any other `https` image → `web {
  address }` (`url`'s serialisation), never fetched by yamt. An upload is only on `base`'s origin when that origin is
  exactly `https://gitlab.com` (`LOGIN_FETCHED_ORIGIN`; a self-managed GitLab may redirect an upload to object storage
  and glab, following, would carry the login there: on any other origin an upload-shaped image is `web`, loaded by the
  webview without the login, #175), with the path `/-/project/<digits>/uploads/<secret>/<file>` or `<the project's web
  path>/uploads/<secret>/<file>` (secret 32 lowercase hex digits, `file` one segment of `[A-Za-z0-9._~%+-]`, not `..`),
  query and fragment dropped: `UploadKey` `upload~<secret>` (made only here; `UploadKey::is_key` tells the shell's
  scheme a key from a username) and `PictureAddress::upload(projects/<id or encoded path>/uploads/<secret>/<file>, <the
  web address>)`. `pages` and `uploads` once each, in document order; both empty unless `Read`. The walk also keeps
  `commit_titles`: GitLab's non-empty `title` on each link it made from a commit or a commit range (`element.rs`
  `commit_title`: `data-reference-type` `commit` or `commit_range`), the first per page; no other link's `title`. One
  `info` line: iid, the reply's kind, blocks, pages, uploads and web images, never text or an address. Nothing is
  written.
- **Links** (`links.rs`, `links/target.rs`, `links/lookup.rs`, #176, #178, RK41, RK68, RK69): `read_links(repository,
  glab, iid) -> ReadLinks { reply: LinksReply, pages: Vec<WebPage> }`: glab (`GlabMissing`), `logged_in_project`,
  `fetch_description` (its `Err` → `Failed`), `described_on` (the description's one walk: its `pages`, in document
  order, and `commit_titles`), then the lookup when an issue or an epic is linked. `target.rs` `Server::of(project)`:
  the `url::Origin` of `web_origin` (compared as `url.origin() != server.origin`, the rule `description/address.rs`
  uses, so an upper-case host or `:443` matches) and the sub-path `web_path` keeps before `full_path`; none off https or
  when `web_path` does not end in `/<full_path>` (then the reply is three empty groups and no glab lookup). `target_of`
  reads a page on that origin, under the sub-path, every segment plain, as `Target` `item { namespace: Namespace
  project(path) | group(path), iid }` | `commit { project, sha }` | `range { project, from, to }` from GitLab's routes:
  `<project>/-/issues/<n>`, `/-/issues/incident/<n>`, `/-/work_items/<n>`, `groups/<group>/-/epics/<n>`,
  `groups/<group>/-/work_items/<n>`, `<project>/-/commit/<7–40 lowercase hex>`, `<project>/-/merge_requests/<n>/diffs?
  commit_id=<40 hex>`, `<project>/-/compare/<sha>...<sha>` (or `..`); anything else (a merge request, a label, a
  milestone, a person, a branch compare, another server) is not listed. `mentioned`: each thing once at its first page
  (`Target::is_same`: a commit id that starts another of the same project is that commit). `lookup.rs` `calls`: one
  `Part { namespace, iids }` per namespace in order of first mention, ≤ `MAX_IIDS_PER_PART` 100, packed into calls with
  `PART_SCORE` 25 × parts + iids ≤ `LOOKUP_BUDGET` 200; `looked_up` runs them one after another (`query.rs`
  `links_args`: `api graphql -f query=query MergeRequestLinks(…) { queryComplexity { score limit } part<k>:
  project|group(fullPath: $path<k>) { workItems(iids: $iids<k>, first: $first<k>) { nodes { ...linked } } } … }` with
  the fragment `iid title state webUrl workItemType { name } widgets { ... on WorkItemWidgetHierarchy { parent { iid
  title webUrl workItemType { name } } } }`, `-f path<k>`, `-F iids<k>=<JSON strings>`, `-F first<k>`; `part_name`
  names each alias; only fields every edition has: `Group.workItems` 16.3+, the rest at 15.6, never `Issue.epic`,
  `Group.epics`, `onlyTypes`); the first glab or GraphQL error ends the lookup → `Failed` in its words; a null part or
  a missing iid is not shown, never an error. Score 50 of 250 for 3 project iids and 2 group iids, measured logged in
  on gitlab.com on 2026-11-04; one call with a gitlab-org group part took 6–7 s (6.2 s; the group part alone 6.9 s), 100
  iids of one project 1.6 s. `grouped`: an item GitLab typed `Epic` → `epics`, any other type → `issues` with its
  hierarchy parent when that parent's `webUrl` is an item on the server (`linked_parent`; an epic's own parent is
  dropped); one not shown → `epics` for a group's, `issues` for a project's; commits and ranges → `commits`, titled
  from `commit_titles` (none → `title: null`). `target.rs` `reference` writes each as GitLab does from the project
  (`#n`, `<sibling>#n`, `<path>#n`, `&n`, `<group>&n`, `<group>#n` for a group's non-epic, 8 hex digits with `@`
  prefixes, `<a>…<b>`). A line's page is its first mention's; `pages_of`: every line's page, then each issue's parent's
  after its line, once each, empty unless `Read`. One `info` line: iid, the reply's kind, epics, issues, commits, not
  shown, calls, the highest score; never a title, a reference or an address. Nothing is written.
- **Web pages** (`web_page.rs`, `description/address.rs`, #133, #137, #162, #172): `WebPage::job(origin, web_path)` (a job's `/<project>/-/jobs/<digits>`)
  and `WebPage::merge_request(origin, web_path, iid)` (`<web_path>/-/merge_requests/<iid>`) share one check,
  `project_page`: `https://<host[:port]>` plus a path of segments of `[A-Za-z0-9._~-]`, none empty or `..`; anything
  else → no page; `job_parts` splits a job page into its project address and job number; `WebPage::note(origin,
  web_path, iid, url)` accepts GitLab's note `url` only when it is exactly `WebPage::merge_request(…)` followed by
  `#note_<digits>` (GitLab's `merge_request_url(noteable, anchor: dom_id(note))`), else none; `WebPage::linked(url)`
  (crate-only, a description's link) takes an `http` or `https` `Url` as `url` serialises it. `open_page(page)`: `xdg-open
  <url>` from PATH (Linux, BSD), `/usr/bin/open` (macOS), `rundll32.exe url.dll,FileProtocolHandler` (Windows); streams
  null, a process group of its own on Unix, a thread reaps it.
- Tests: unit tests per file (`page/tests.rs` over `tests/glab/merge-requests/`'s and `tests/glab/mr-row-details/`'s
  recorded pages; `check/tests.rs` the check's steps and its scheduler; `picture/tests.rs` the address rules and
  sniffing; `job_log.rs` the cut, lossy bytes, the trace route for the project, a fork and a sub-path, 404 against
  glab's other words; `discussions/tests.rs` system notes after and between replies, open and left out, places, twenty
  system notes, a missing iid, errors, the batch cut, pictures once, ten and eleven pages, no cursor; `web_page.rs` note
  urls; `description/tests.rs` GitLab's measured snippets and planted HTML: every element of request rule 3, the
  left-out elements, `base`/`meta`, nesting past 32, the link and image address rules, uploads only on gitlab.com in
  both path forms, a self-managed origin's upload a web image, the upload key's form, a commit reference's title);
  `links/tests.rs` every route and its refusals, a sub-path, an upper-case host or `:443`, a merge request's own commit,
  the references, one line per thing, short commit ids, the groups by type, unseen namespaces and missing iids, parents
  off the server, an epic's parent dropped, the packing, the query's fields, pages once, off https, the log's counts;
  `activity/tests.rs`, `activity/kinds.rs` and `activity/commits.rs` other people's, deleted users' and case-different
  usernames' notes and events left out, the kind table, "resolved all threads" dropped, summary `li`s that are not
  commits, label groups by user and second, replies in another's thread, one resolve per discussion, follow-up cursors
  and a restarted finished connection ignored, eleven pages, a later page failing or without its cursor, the batch cut,
  unreadable commit notes counted;
  `tests/fake_glab/`
  the one fake-glab helper of `tests/list.rs`, `tests/open.rs`, `tests/resolve.rs`, `tests/local_conflicts.rs`,
  `tests/picture.rs`, `tests/rerequest.rs`, `tests/people.rs`, `tests/job_log.rs`, `tests/discussions.rs`, `tests/activity.rs`, `tests/threads.rs`, `tests/description.rs` and `tests/links.rs` (`scripts/range-repo.sh`'s
  repository and its fake GitLab: !12 local, !13 fetched; `tests/resolve.rs` on scenario `tests/glab/mr-conflicts/`;
  `tests/local_conflicts.rs` on scenario `tests/glab/local-conflicts/` over `scripts/local-conflicts-repo.sh`'s
  repository: the table's rows, the moving row, a second load merging and fetching nothing, refs, status, `HEAD` and
  `FETCH_HEAD` byte-identical, an unreachable remote, a failed fetch; `tests/list.rs`, `tests/picture.rs` and
  `tests/rerequest.rs` on scenario `tests/glab/mr-row-details/`: people, labels, sizes, the pictures fetched, the
  re-request's refusals and its one write; `tests/people.rs` on scenario `tests/glab/mr-people/`: the search's raw
  field, a search writing nothing, one `APPEND` or `REMOVE` of one username per change with the exact body, an append
  GitLab dropped and a remove it did not make `unchanged` with GitLab's lists, a mutation error `refused`, a top-level
  error `failed`, glab missing or logged out before any query; `tests/job_log.rs` on scenario `tests/glab/ci-job-log/`: a log byte for
  byte, one cut at a line start, a fork's path, `NoLog` for 404 and empty, glab missing, logged out, a merge-request
  page or another GitLab's job page asking no trace; `tests/discussions.rs` on scenario `tests/glab/mr-discussions/`:
  !82's three in order, !81 alone in one call, !79's later page, markup kept, a glab failure, glab missing, logged out,
  an empty ask running no glab, and on `tests/glab/mr-threads/` !90's turn data with its starters and mentions and one
  row reloaded in one call; `tests/activity.rs` on scenario `tests/glab/mr-activity/` (fake-glab route
  `graphql-activity-<iids>[-notes-<cursor>][-labels-<cursor>]`): sam's rows !110–!104 with every kind and each entry's
  page once, !109's second notes page read alone and its label events once, !107 left out failed, !104 alone failing
  with glab's words, anna and ben keeping only their own, logged out, a login lost mid-session answering each row
  `NotLoggedIn`, glab missing or an empty ask running no glab; `tests/threads.rs` on scenarios `tests/glab/mr-threads/` (fake-glab routes
  `draft-notes-<iid>`, `markdown`, the discussions, notes and `bulk_publish` writes as posts, and `<answer>.after-post-<k>`
  answers after the k-th write) and `tests/glab/mr-threads-refused/`: d01 whole with its edits, drafts, image size,
  pages, upload and pictures, !91 locked, a read and a preview writing nothing, posts 1–5 one call each in order and the
  thread read after them, 403 and 400 refused in GitLab's words, a write without an answer, a 500, a failed preview,
  glab missing or logged out; `tests/description.rs` on scenario `tests/glab/mr-description/` (a gitlab.com project)
  and its nested `self-managed/`: pages and uploads, an upload through the uploads API with the login, its web path
  after a 404, missing on both, a redirect on either route refused and never retried, another site's image and a
  self-managed upload never reaching glab, the planted description, failures, `hasDescription` in the list, nothing
  written); `tests/links.rs` on scenario `tests/glab/mr-links/` (fake-glab route `graphql-links-<iids0>`): !62's three
  groups in order with titles, states and parents, cross-project, unseen and missing references, a GitLab Free row
  (!59), no lookup for !61 (nothing linked) or !58 (commits only), a failed lookup (!60), glab missing or logged out,
  nothing written, one `api graphql` get with fields per part, every line and parent offered once; `tests/detect.rs`
  over real repositories.

### 3.10 `local-merge` — the merge of a merge request yamt starts in the user's checkout (plan §2 #139–#143)

Package `yamt-local-merge`; depends on `gitio` only among `yamt-*`, never on tauri (`scripts/arch-check.sh`); serde,
serde_json, specta, thiserror, tracing. Every git run goes through `Repo` (§3.2); no state in memory: the record on
disk is read fresh by every caller.

- **Types** (`lib.rs`): `MergeRequestBranches { iid, remote, branch, target }` (not IPC); crossing the IPC: `Started {
  branch, target, conflicts }` (`conflicts: false`: GitLab's flag was stale), `Refusal` `alreadyMerging { iid: u32 |
  null }` (`null`: another start holds the start lock) | `busy` | `uncommittedChanges` | `fetchFailed { message }` |
  `localAhead { branch }` | `alreadyContains { branch, target }` | `gitRefused { message, left: Leftover[] }` |
  `recordUnreadable { path, message }`, `ReturnTo` `branch { name }` | `commit { id }` (7 hex), `Leftover`
  `notReturned { to }` | `returnRefused { to, message }` | `branchKept { branch }` | `branchCheckedOut { branch }` |
  `branchRefused { branch, message }`, `BranchBefore` `created` | `movedFrom { id }` | `unchanged`, `MergeView {
  branch, target, returnTo: ReturnTo | null, branchBefore }` (`returnTo` null when the branch itself was checked out),
  `LocalMerge` `free` | `merging { iid, windowOpen }`, `PushReply` `pushed` | `failed { message }`. Private-field
  handles: `PushOffer` (`branch()`), `LiveMerge` (`view`, `iid`, `restore`, `committed`), `WindowClaim` (dropping it, or
  the process ending, releases the claim). `Error` `Git` | `LockFailed { path, source }`.
- **The record** (`record.rs`, #140): `<git dir>/yamt-merge-request.json` through `Repo::git_path`, format 1 (`iid,
  remote, branch, target, merging, head, returnTo, branchBefore`), written to `<path>.tmp`, synced and renamed before
  the first change; live (`is_live`) only while git is in a merge of the recorded commit at the recorded head on the
  recorded branch. `find_live(root) -> Result<Option<LiveMerge>>` (an unreadable or newer record: `None` with a
  warning); `local_merge(root) -> LocalMerge` (a read problem → `Free` with a warning). The locks
  `yamt-merge-request.lock` (held by `start` while it runs) and `yamt-merge-window.lock` (`claim_window`: `try_lock`
  every 50 ms for up to 1 s, `None` when another process holds it; `window_is_open`: one `try_lock` released at once)
  live in the same git dir and are never removed (`record.rs` `hold`).
- **The start** (`start.rs`, #139): `start(root, branches) -> Result<Started, Refusal>`: the start lock
  (`AlreadyMerging { iid: None }`), the record (live → `AlreadyMerging { iid }`; unreadable → `RecordUnreadable`;
  stale → removed), `Repo::stop` (`Busy`), `has_tracked_changes` (`UncommittedChanges`), `fetch_branches` of both
  branches (`FetchFailed`), the local branch (none → created, equal → unchanged, behind → moved from it, else
  `LocalAhead`), the target already contained (`AlreadyContains`), the branch or commit to return to; any git or io
  problem before the checkout → `GitRefused { left: [] }`. Nothing in the checkout changes before the record is
  written; then `checkout_branch_at` (refused → record removed), `set_upstream` for a created branch, and
  `merge_no_commit` of `<remote>/<target>` (the full `refs/remotes/…` only when the short name is ambiguous, so git's
  message names `origin/main`); git not in that merge afterwards → `restore` and `GitRefused { message, left }`.
- **Abort's restore** (`restore.rs`, #140): after git's merge abort (or a start that failed after the checkout): back
  to the branch or commit before while HEAD is still on the branch at the recorded head (`checkout_branch` /
  `checkout_detached`; else `NotReturned`, refused → `ReturnRefused`), then a created branch deleted while it is still
  at the recorded head and not checked out (`BranchCheckedOut` while checked out), a moved one moved back
  (`move_branch`, or `reset_keep` when checked out); a branch that moved meanwhile → `BranchKept`, git's refusal →
  `BranchRefused`; the record removed. Only what still matches is put back; the rest is listed, never forced.
- **The push** (`push.rs`, #141): `LiveMerge::committed()` removes the record and gives the `PushOffer { remote,
  branch }`; `push(root, offer) -> PushReply` runs `Repo::push_branch` with `PUSH_TIMEOUT`.
- Tests: one integration binary `tests/local_merge/` (`main.rs`, `common.rs`, `start.rs`, `refusals.rs`, `abort.rs`,
  `push.rs`, `locks.rs`) over `scripts/mr-conflict-repo.sh`'s repository and its bare fake GitLab (hermetic git, RK19).

## 4. IPC contract (generated, the single source of truth)

```ts
// bindings.ts — GENERATED
export type LineRange<L> = { start: L; len: number };     // L is a branded number
export type ChunkKind = "LocalOnly" | "RemoteOnly" | "BothSame" | "Conflict";
export type Chunk = { id: ChunkId; kind: ChunkKind; base: LineRange<BaseLine>; local: LineRange<LocalLine>; remote: LineRange<RemoteLine> };
export type Eol = "Lf" | "CrLf" | "Mixed";
export type UnsupportedReason = "Binary" | "NonUtf8" | "TooLarge" | "LocalDeleted" | "RemoteDeleted" | "Symlink" | "Submodule";
export type FileEntry = { path: string; status: "Unresolved" | "Resolved"; unsupported: UnsupportedReason | null };
export type InlineRange<L> = { line: L; start: number; len: number };   // UTF-16 columns, one line
export type InlinePoint<L> = { line: L; column: number };               // zero-width, UTF-16 column
export type Removal<L> = { at: InlinePoint<L>; text: string };          // removed base text, `\n` breaks (plan §2 #73)
export type SideWordChanges<L> = { changed: InlineRange<L>[]; removals: Removal<L>[] };
export type WordChanges = { chunk: ChunkId; local: SideWordChanges<LocalLine>; remote: SideWordChanges<RemoteLine> };
export type MergeChunk = { chunk: Chunk; middle: LineRange<MiddleLine>; words: WordChanges }; // plan §2 #53
export type Middle = { kind: "Stages"; text: string } | { kind: "Disk"; text: string } | { kind: "DiskNotText"; found: NotText };
export type FileMergeData = { path: string; middle: Middle; local: string; remote: string; deleted: Side | null; eol: Eol; chunks: MergeChunk[]; disk_version: DiskVersion };
export type DiskResult = { kind: "Staged" } | { kind: "MarkersLeft"; conflicts: number } | { kind: "LeftAsIs" } | { kind: "StageFailed"; message: string };
export type Listing = { kind: "Files"; files: FileEntry[]; disk_changes: DiskChange[]; operation: OperationView | null; sides: SideNames; merge_request: MergeView | null } | { kind: "MovedOn" }; // DiskChange = { path; result: DiskResult } (#85-#89); merge_request: the merge yamt started here (#140)
export type ContinueReply = { kind: "Finished" } | { kind: "ReadyToPush"; branch: string } | { kind: "Stopped"; message: string };
export type AbortReply = { leftovers: Leftover[] };   // empty: the window is destroyed (#88, #140)
// a merge yamt started (plan §2 #139-#143, crate yamt-local-merge)
export type MergeView = { branch: string; target: string; returnTo: ReturnTo | null; branchBefore: BranchBefore };
export type ReturnTo = { kind: "branch"; name: string } | { kind: "commit"; id: string };
export type BranchBefore = { kind: "created" } | { kind: "movedFrom"; id: string } | { kind: "unchanged" };
export type Leftover = { kind: "notReturned"; to: ReturnTo } | { kind: "returnRefused"; to: ReturnTo; message: string } | { kind: "branchKept"; branch: string } | { kind: "branchCheckedOut"; branch: string } | { kind: "branchRefused"; branch: string; message: string };
export type PushReply = { kind: "pushed" } | { kind: "failed"; message: string };
export type WriteReply = { kind: "Written"; files: FileEntry[] } | { kind: "ChangedOnDisk"; files: FileEntry[]; change: DiskChange };
export const commands: { listStop(): Promise<Listing>; loadFile(path: string): Promise<FileMergeData>; … };
// the compare window (plan §2 #93-#97): TabId, ColumnVersion, LeftLine, RightLine = number; Column = "left" | "right"
export type Difference = { left: LineRange<LeftLine>; right: LineRange<RightLine>; words: { left: SideWordChanges<LeftLine>; right: SideWordChanges<RightLine> } };
export type Comparison = { versions: { left: ColumnVersion; right: ColumnVersion }; differences: Difference[] };
export type TabLanguage = { kind: "auto" } | { kind: "picked"; name: string };
export type TabList = { tabs: { id: TabId; name: string; language: TabLanguage; holds_text: boolean }[]; shown: TabId };
export type CompareStart = { list: TabList; column_limit: number };
export type TabTexts = { left: string; right: string; comparison: Comparison };
// the merge-request page (plan §2 #128-#143, #149, #151-#153; the compare and range windows): MergeRequestIid = number, WebPage = string, GravatarAddress = string
export type ListMessage = { kind: "page"; page: MergeRequestPage } | { kind: "end"; end: ListEnd } | { kind: "checked"; row: CheckedRow }; // every page, then one end, then each row the local check changed and each GitLab conflict it could not merge, with why, on the load's Channel
export type GitLabProject = { kind: "none"; why: NoProject } | { kind: "found"; repository: string }; // the shell's (#210): why = what the page says when the window was asked to open it
export type NoProject = { kind: "notRemembered" } | { kind: "folderGone"; folder: string } | { kind: "notOnGitLab"; folder: string }; // folder absolute, lossy UTF-8
export type MergeRequestRow = { iid: MergeRequestIid; title: string; createdAt: string; draft: boolean; author: Person | null; assignees: Person[]; reviewers: Reviewer[]; labels: Label[]; openDiscussions: number; approvedBy: Person[]; mayRerequest: boolean; pipeline: Pipeline | null; page: WebPage | null; size: ChangeSize | null; readiness: Readiness; fromFork: boolean; sourceBranch: string };
export type Person = { username: string; name: string; picture: PersonPicture };
export type PersonPicture = { kind: "uploaded" } | { kind: "gravatar"; address: GravatarAddress } | { kind: "none" }; // uploaded: the window asks yamt-picture://localhost/<username>
export type Reviewer = { person: Person; state: ReviewState }; export type ReviewState = "requested" | "reviewed" | "approved" | "changesRequested";
export type Label = { title: string; colors: LabelColors | null }; export type LabelColors = { background: string; text: string };
export type RerequestReply = { kind: "requested"; reviewers: Reviewer[] } | { kind: "notReviewer" } | { kind: "notOpen" } | { kind: "glabMissing" } | { kind: "notLoggedIn"; detail: string } | { kind: "refused"; message: string } | { kind: "failed"; message: string };
export type JobLog = { text: string; cut: boolean }; // the raw log, colour codes and all, at most MAX_LOG_BYTES (GitLab's tail); cut: earlier lines left out
export type JobLogReply = { kind: "log"; log: JobLog } | { kind: "notOffered" } | { kind: "noLog" } | { kind: "glabMissing" } | { kind: "notLoggedIn"; detail: string } | { kind: "failed"; message: string };
export type RowDiscussions = { iid: MergeRequestIid; answer: DiscussionsAnswer }; // #162: one asked row's open discussions or why they were not read
export type DiscussionsAnswer = { kind: "open"; discussions: OpenDiscussion[] } | { kind: "glabMissing" } | { kind: "notLoggedIn"; detail: string } | { kind: "failed"; message: string }; // open: GitLab's order
export type OpenDiscussion = { id: DiscussionId; place: DiscussionPlace; earlier: TurnComment[]; last: DiscussionNote; first: FirstComment }; export type DiscussionPlace = { kind: "overview" } | { kind: "file"; path: string; line: number | null }; // #179: earlier = every person note before the last, oldest first; DiscussionId = string (40 lowercase hex)
export type FirstComment = { createdAt: string; body: Description }; // #193: the first person note (earlier[0], else last), its bodyHtml reduced as a description's; the window's createdAt is ms
export type TurnComment = { author: Person | null; mentions: Mention[] }; export type Mention = { username: string; name: string }; // a GitLab user link of the note's bodyHtml (never a group, @all or code)
export type DiscussionNote = { author: Person | null; createdAt: string; text: string; page: WebPage | null; mentions: Mention[] }; // the last note by a person (system notes skipped); text is plain text, never markup; page only WebPage::note
export type DiscussionThreadReply = { kind: "read"; thread: DiscussionThread } | { kind: "notFound" } | { kind: "glabMissing" } | { kind: "notLoggedIn"; detail: string } | { kind: "failed"; message: string }; // #180
export type DiscussionThread = { discussion: OpenDiscussion; resolved: boolean; comments: DiscussionComment[]; drafts: PendingDraft[]; pending: number; commenting: Commenting; mayResolve: boolean }; // drafts: the viewer's in this discussion; pending: all of theirs on the merge request
export type DiscussionComment = { author: Person | null; createdAt: string; edited: NoteEdit | null; body: Description; page: WebPage | null }; export type NoteEdit = { at: string; by: Person }; export type PendingDraft = { text: string }; export type Commenting = "allowed" | "locked" | "notAllowed";
export type ReplyKind = "comment" | "draft"; export type DiscussionWriteReply = { kind: "sent" } | { kind: "refused"; reason: string } | { kind: "glabMissing" } | { kind: "notLoggedIn"; detail: string } | { kind: "failed"; message: string }; // #181: refused = 4xx in GitLab's words, or a blank text
export type MarkdownPreviewReply = { kind: "read"; preview: Description } | { kind: "glabMissing" } | { kind: "notLoggedIn"; detail: string } | { kind: "failed"; message: string }; // #182: GitLab's rendering reduced as a description's; a blank text no blocks
export type ImageSize = { kind: "width"; width: ImageLength } | { kind: "height"; height: ImageLength } | { kind: "both"; width: ImageLength; height: ImageLength }; export type ImageLength = { kind: "pixels"; value: number } | { kind: "percent"; value: number }; // #184: DescriptionInline image's `size`
export type DiscussionDetails = "full" | "lazy" | "off"; // StoredSettings.discussionDetails (#163)
export type Ai = "off" | "on"; // StoredSettings.ai (#210): the AI agent switch, read by each window at its start
export type ChangeSize = { additions: number; deletions: number; files: number };
export type Readiness = { kind: "ready" } | { kind: "conflicts"; also: BlockedReason[]; count: ConflictCount } | { kind: "needsRebase" } | { kind: "checking" } | { kind: "blocked"; reason: BlockedReason } | { kind: "mergesCleanly" };
export type ConflictCount = { kind: "counted"; lines: LineCounts; paths: string[]; morePaths: number; notText: number } | { kind: "notCounted"; why: NotCountedReason }; // #208: counted as the merge window Resolve opens would show; paths ≤ 5, git's order
export type LineCounts = { added: number; deleted: number; conflicting: number }; // merge-core's, summed over the conflicted files in Rust
export type NotCountedReason = { kind: "checking" } | { kind: "gitTooOld" } | { kind: "noRemote" } | { kind: "remoteUnreachable" } | { kind: "commitsUnknown" } | { kind: "headMoved" } | { kind: "fetchFailed" } | { kind: "gitFailed" } | { kind: "tooSlow" }; // checking: GitLab's answer before the check reports
export type CheckedRow = { iid: MergeRequestIid; readiness: Readiness }; // a row yamt's own merge changed, or a GitLab conflict the check could not count, with why
export type ResolveReply = { kind: "started"; started: Started } | { kind: "windowFailed"; started: Started; message: string } | { kind: "refused"; refusal: Refusal } | { kind: "gitLabRefused"; refusal: ResolveRefusal }; // Started = { branch; target; conflicts }
export type ContinueMergeReply = { kind: "opened"; branch: string; target: string } | { kind: "alreadyOpen" } | { kind: "ended" } | { kind: "windowFailed"; message: string };
export type LocalMerge = { kind: "free" } | { kind: "merging"; iid: number; windowOpen: boolean };
// the range window's Reviewed marks (plan §2 #195, crate yamt-reviewed): list_reviewed, mark_reviewed(file), unmark_reviewed(file), load_since_review(file)
export type ReviewMark = "reviewed" | "changedSinceReview"; export type FileReview = { file: RangeFileId; mark: ReviewMark }; // listReviewed: the marked files in list order; a file not in it is unreviewed
export type SinceReview = { kind: "texts"; reviewed: string; current: string; differences: Difference[] } | { kind: "noText" }; // reviewed: the right side's text kept at the mark ("" for a deleted right side); noText: no text kept, today's file not text, no mark, or the kept text swept by another window's open
```

Brands: specta emits the Rust newtypes as plain `number`, so the generated DTOs are
unbranded. `ipc/domain.ts` owns the domain types (`MiddleLine = number & { readonly __brand:
"MiddleLine" }`, `LocalLine`, `RemoteLine`, `ChunkId`, `DiskVersion`, and `Chunk`/`FileMergeData` built on them)
and one `toDomain(dto: Generated.FileMergeData): FileMergeData` mapping; word marks and removals convert in
`ipc/words.ts` (`toSideWords`, with the line guard `domain.ts` passes in, plan §2 #73). Both `ChunkSource`
implementations return domain types; nothing outside `ipc/` sees a generated DTO. `DocPos`
(a CodeMirror offset) is a fourth brand created only inside `editor/`. Mixing any two is a
type error, which is the point: base-vs-local-vs-doc confusion is the merge tool's native bug.

Runtime parsing: Tauri payloads come from our own Rust at the same commit through generated
types — trusted, no runtime parse (deliberate deviation from parse-at-boundary). Fixture JSON
is external and is parsed with `valibot` in `ipc/fixture.ts`, the only file allowed `as`.

Logging crosses the boundary too: `commands.log(entry: LogEntry)` where
`LogEntry = { level: "debug"|"info"|"warn"|"error"; event: string; fields: Record<string, string | number | boolean> }`.
Frontend code calls `log.warn("scroll.drift", { lines })` on the one logger that `ipc/` creates
with `createLog(forward)` (`log.ts` exports the factory, not an instance); `log.ts` is the only file that
may touch `console.*` (oxlint `no-console` with a file override): every entry is mirrored to
the webview console as a structured line (`[warn] scroll.drift {lines: 3}`) so devtools in
Epiphany/Tauri show it live, and forwarded to Rust fire-and-forget. Rust forwards to
`tracing`; `--log <file>` / `YAMT_LOG` select sink and level (default `info`; `--unreviewed`'s default is off, so
its stdout and stderr carry only its paths or its refusal). Debug level is console-only
unless `import.meta.env.DEV`; the IPC call never blocks or throws into caller code.

Workflow for changing it: edit Rust types → `just bindings` → commit both. Hand edits are
blocked by a hook and caught by `just bindings-check`.

`frontend/src/ipc/ChunkSource.ts`:

```ts
export type SourceResult<T> = { ok: true; value: T } | { ok: false; failure: SourceFailure }; // SourceFailure = IpcError
export interface ChunkSource {
  listStop(): Promise<SourceResult<Listing>>; // settles disk changes, then re-reads git: marks are git's view (plan §2 #49/#53); the operation, both panes' names (#85-#87); MovedOn: git is at another stop (#89)
  loadFile(path: string): Promise<SourceResult<FileMergeData>>; // domain Chunk: { id, kind, middle, local, remote, words, waiting }; base is not shown, so not carried; waiting = what Save writes while a side waits (#69)
  finishFile(request: {
    path: string;
    text: string;
    diskVersion: DiskVersion;
  }): Promise<SourceResult<WriteReply>>;
  saveFile(request: {
    path: string;
    text: string;
    diskVersion: DiskVersion;
  }): Promise<SourceResult<WriteReply>>; // writes without staging (#65); the file stays conflicted in git
  resetFile(path: string, diskVersion: DiskVersion): Promise<SourceResult<WriteReply>>; // the window reloads the file
  describeFile(path: string): Promise<SourceResult<FileSides>>; // a file the editor cannot show; carries its diskVersion
  takeSide(path: string, side: Side, diskVersion: DiskVersion): Promise<SourceResult<WriteReply>>; // stage one side as the result
  continueOperation(): Promise<SourceResult<ContinueReply>>; // git's continue (#89): Finished (the app then ends), ReadyToPush { branch } (a merge yamt started is committed; the window asks to push, #141) or Stopped { message } at the next stop; fixture: ipc/fixtureOperations.ts
  abortOperation(): Promise<SourceResult<AbortReply>>; // git's abort for the operation (#88), then a merge yamt started put back (#140): no leftovers → the app ends; fixture: logs, ?leftovers answers two
  pushMergedBranch(): Promise<SourceResult<PushReply>>; // the committed merge yamt started (#141): pushed → the app ends; failed { message } → ask again; fixture: ?push=rejected fails once
  closeEndedMerge(): Promise<SourceResult<null>>; // Keep Local, or the leftovers notice's Close: the app ends
  // settings (plan §2 #57): each sends the settings in use and answers SettingsRead { path, defaultPath, stored };
  // the fixture keeps them in memory (ipc/fixtureSettings.ts, path /fixture/settings.json)
  loadSettings(current: StoredSettings): Promise<SourceResult<SettingsRead>>;
  setTheme(current: StoredSettings, theme: Theme): Promise<SourceResult<SettingsRead>>;
  setAntialiasing(
    current: StoredSettings,
    antialiasing: Antialiasing,
  ): Promise<SourceResult<SettingsRead>>; // #60: next start
  setDiscussionDetails(
    current: StoredSettings,
    details: DiscussionDetails,
  ): Promise<SourceResult<SettingsRead>>; // #163: when the merge-request page reads each row's open discussions, applied at once
  setAi(current: StoredSettings, ai: Ai): Promise<SourceResult<SettingsRead>>; // #210: the AI agent switch; windows opened afterwards read it
  setKeys(
    current: StoredSettings,
    changes: readonly KeysChange[],
  ): Promise<SourceResult<SettingsRead>>;
  moveSettings(current: StoredSettings, path: string): Promise<SourceResult<SettingsRead>>;
  // language servers (plan §2 #67/#70/#83): the answer and the switched-off found servers keyed by the host's
  // repository root (null forgets the answer; the fixture keys both by /fixture/repository) and the servers added by hand
  setServerAnswer(
    current: StoredSettings,
    answer: RepositoryAnswer | null,
  ): Promise<SourceResult<SettingsRead>>;
  setServerSwitch(
    current: StoredSettings,
    server: string,
    on: boolean,
  ): Promise<SourceResult<SettingsRead>>;
  setAddedServers(
    current: StoredSettings,
    added: readonly AddedServer[],
  ): Promise<SourceResult<SettingsRead>>;
}
```

The fixture source reads `frontend/fixtures/golden/*.json` — the engine's output for each
golden case — and `frontend/fixtures/showcase/*.json` — hand-written demo cases from
`tests/showcase/<case>/` (e.g. `word-marks.ts`, every kind of word change) — both written by
`just fixtures` and kept current by `just fixtures-check` in `check`; `finishFile` stores results
in memory and logs the text. `createTauriSource` (2.1) maps the generated `commands`. `main.ts`
picks one by `import.meta.env.VITE_CHUNK_SOURCE` (`"tauri"` from the app's dev and build
commands); a failure reaches the window's problem bar through `ui/problemText.ts`.

The compare window (plan §2 #94) talks to its own interface, `frontend/src/ipc/CompareSource.ts`:

```ts
export interface CompareSource extends SettingsSource, MergeRequestSource {
  openCompare(): Promise<SourceResult<CompareStart>>; // the tabs and the column limit (8 MiB, UTF-8 bytes)
  loadTab(tab: TabId): Promise<SourceResult<TabTexts>>; // both texts and their comparison
  setColumn(write: ColumnWrite): Promise<SourceResult<Comparison>>; // ColumnWrite { tab, column, text, version }: stores, then diffs; a stale version stores nothing
  addTab(): Promise<SourceResult<TabList>>;
  closeTab(tab: TabId): Promise<SourceResult<TabList>>;
  renameTab(tab: TabId, name: string): Promise<SourceResult<TabList>>;
  setTabLanguage(tab: TabId, language: TabLanguage): Promise<SourceResult<TabList>>;
  showTab(tab: TabId): Promise<SourceResult<TabList>>;
}
```

Domain shapes and conversions in `ipc/compareDomain.ts` (camelCase `holdsText`/`columnLimit`); the brands `TabId`,
`ColumnVersion`, `LeftLine`, `RightLine` and `nextColumnVersion` in `ipc/domain.ts` (IPC3); `Column` and `TabLanguage`
alias the generated unions. `createTauriCompareSource` (`ipc/tauriCompare.ts`) maps the eight commands;
`createFixtureCompareSource(log, search)` (`ipc/fixtureCompare.ts`, in memory) starts with one "Compare 1", `?diff=<case>`
puts `frontend/fixtures/compare/<case>.json` (written by `just fixtures` from `tests/compare/<case>/`) into tab 1, mirrors
`yamt-compare`'s tab rules, and answers a column with a case's differences only when both texts equal that case's, else
none and an `info` log `compare.fixture_miss`; both fixture sources parse through one `parsedFixture` (`ipc/fixture.ts`).

The range window's Reviewed marks (plan §2 #195) talk to `frontend/src/ipc/ReviewedSource.ts`, which `RangeSource`
extends:

```ts
export interface ReviewedSource {
  listReviewed(): Promise<SourceResult<ReviewMarks>>; // ReviewMarks = ReadonlyMap<RangeFileId, ReviewMark>, as classified at the window's open
  markReviewed(file: RangeFileId): Promise<SourceResult<null>>; // records both sides and keeps the right side's text
  unmarkReviewed(file: RangeFileId): Promise<SourceResult<null>>; // "Unmark" and "Review from start"; no mark writes nothing
  loadSinceReview(file: RangeFileId): Promise<SourceResult<SinceReview>>;
}
```

`ipc/reviewedDomain.ts` holds `ReviewMark` (the generated alias), `ReviewMarks`, `SinceReview` (readonly, its
`differences` branded through `compareDomain.ts` `toDifferences`) and the conversions `toReviewMarks` (each `file`
branded `RangeFileId`; a negative id or a file listed twice throws with its index) and `toSinceReview`.
`createTauriReviewed` (`ipc/tauriReviewed.ts`) maps the four commands, spread into `createTauriRangeSource`;
`createFixtureReviewed(log, search, shown)` (`ipc/fixtureReviewed.ts`, spread into `createFixtureRangeSource`) keeps the
marks in memory: `?reviewed=seeded` marks `docs/keys.md` reviewed and `src/board/board.ts`, `public/logo.png` changed
since review (another value logs `range.fixture_reviewed_miss`); the since reply of `board.ts` is its text without
lines 41–43 and one difference, any other text file its own text with none, a file that is not text `noText`; a file
past the list answers `UnknownRangeFile`; every call logs `range.fixture_reviewed { kind, file }` (the list no file).

The merge-request page (plan §2 #128–#143, #151–#153, #158, #162, #169, #171–#173, #212) talks to `frontend/src/ipc/MergeRequestSource.ts`, which `CompareSource` and
`RangeSource` extend:

```ts
export interface MergeRequestSource {
  findGitLabProject(): Promise<SourceResult<GitLabProject>>; // decided once at start, offline (#130)
  askGitLabAgain(): Promise<SourceResult<null>>; // an explicit refresh button: the next GitLab action asks glab for the login and the project again (#187); the fixture logs `fixture_ask_again`
  listMergeRequests(
    onPage: (page: MergeRequestPage) => void,
    onChecked: (row: CheckedRow) => void,
  ): Promise<SourceResult<ListEnd>>; // every page reaches onPage before the promise settles, and none after; onChecked gets this load's local results (#149), after it settled, never another load's
  openMergeRequest(iid: MergeRequestIid): Promise<SourceResult<OpenReply>>; // opened = a second yamt shows the changes (#132)
  openPage(page: WebPage): Promise<SourceResult<PageOpened>>; // a merge request's, a failed job's or a note's page, a description's link, or a links line's or parent's page, only one this window was sent (#133, #137, #162, #172, #176)
  resolveMergeRequest(iid: MergeRequestIid): Promise<SourceResult<ResolveReply>>; // the merge starts in this checkout, then its window (#139); started answers once the window holds its claim (≤ 5 s)
  continueMergeRequest(iid: MergeRequestIid): Promise<SourceResult<ContinueMergeReply>>; // the unfinished merge's window again (#143); nothing in git changes; opened answers once the window holds its claim (≤ 5 s)
  findLocalMerge(): Promise<SourceResult<LocalMerge>>; // a merge yamt started here, and whether its window is open (#143)
  rerequestReview(iid: MergeRequestIid, username: string): Promise<SourceResult<RerequestReply>>; // GitLab's "Re-request review" (#153); requested carries the row's reviewers now
  readJobLog(page: WebPage): Promise<SourceResult<JobLogReply>>; // a failed job's raw log (#158), read only for a job page this window's list offered; a Log kept for the run
  readDiscussions(
    iids: readonly MergeRequestIid[],
  ): Promise<SourceResult<readonly RowDiscussions[]>>; // #162: a non-empty prefix of at most DISCUSSION_BATCH 10 distinct iids, in order, for a non-empty ask; the caller asks again for the rest
  readActivity(
    username: string,
    iids: readonly MergeRequestIid[],
  ): Promise<SourceResult<readonly RowActivity[]>>; // #212: what username did on each row, a non-empty prefix of at most ACTIVITY_BATCH 10 distinct iids, in order, for a non-empty ask; the caller asks again for the rest; every entry's page offered before it answers
  searchPeople(text: string): Promise<SourceResult<PeopleSearchReply>>; // #169: the project's people whose name, username or public email matches text (GitLab's autocomplete, ≤ 20)
  changePeople(
    iid: MergeRequestIid,
    change: PeopleChange,
  ): Promise<SourceResult<PeopleChangeReply>>; // #169: one person added to or removed from one list, against GitLab's list at that moment; changed/unchanged carry both lists as GitLab answered
  readDescription(iid: MergeRequestIid): Promise<SourceResult<DescriptionReply>>; // #171: GitLab's rendering reduced by Rust, asked afresh on every call; its links and uploads offered before it answers
  uploadedImage(key: UploadKey): string; // #173: the address an uploaded description image loads from (yamt-picture://localhost/<key>), served only once a reply offered it
  readLinks(iid: MergeRequestIid): Promise<SourceResult<LinksReply>>; // #176, #177: the epics, issues and commits the description links to, with titles, states and parents; asked on a row's first hover; every line's and parent's page offered before it answers
  readDiscussionThread(
    iid: MergeRequestIid,
    discussion: DiscussionId,
  ): Promise<SourceResult<DiscussionThreadReply>>; // #180: read afresh on every call; its pages, uploads and pictures offered before it answers
  replyToDiscussion(
    iid: MergeRequestIid,
    discussion: DiscussionId,
    kind: ReplyKind,
    text: string,
  ): Promise<SourceResult<DiscussionWriteReply>>; // #181: one POST, a comment or a draft of the viewer's review
  resolveDiscussion(
    iid: MergeRequestIid,
    discussion: DiscussionId,
    resolve: boolean,
  ): Promise<SourceResult<DiscussionWriteReply>>; // #181: one PUT; false reopens
  submitReview(iid: MergeRequestIid): Promise<SourceResult<DiscussionWriteReply>>; // #181: one bulk_publish of every pending draft of the viewer; never an approval
  previewMarkdown(iid: MergeRequestIid, text: string): Promise<SourceResult<MarkdownPreviewReply>>; // #182: GitLab's Markdown API in this project; writes nothing
}
```

The brands `MergeRequestIid`, `WebPage` (an address the opener may open: `isWebPage` accepts only `https://`, a GitLab page; `isLinkedPage` also `http://`, a description's link) and `DiscussionId` (`isDiscussionId`: 40 lowercase hex digits) live in `ipc/domain.ts`; the shapes and conversions in
`ipc/mergeRequestDomain.ts` (`toWebPage`: `isWebPage` or a throw naming the field, exported for `linksDomain.ts` too; `toMergeRequestPage(raw, uploadedPicture)`: `createdAt` to ms since 1970, row and job pages branded through
`toWebPage`, each domain `Person`'s `picture` the one address its `<img>` loads — `uploaded` → `uploadedPicture(username)`,
`gravatar` → Rust's checked address as sent, `none` → `null` (initials); no other address is built; `toRerequestReply(raw,
uploadedPicture)` the same for the reviewers it carries; `toCheckedRow`: the iid branded; `toOpenReply`: `short_id` → `shortId`; `Readiness`, `Started`, `Refusal`, `ResolveRefusal`, `ResolveReply`,
`ContinueMergeReply`, `LocalMerge`, `Label`, `JobLogReply` alias the generated; `toPerson` and `toTime` (exported for
`discussionDomain.ts`); `PeopleGroup` and `PeopleChange` alias the generated, `MergeRequestPeople { assignees, reviewers }` holds domain
people, `toPeopleSearchReply(raw, uploadedPicture)` and `toPeopleChangeReply(raw, uploadedPicture)` convert each person
as `toMergeRequestPage` does, other replies as sent); the discussions' shapes in `ipc/discussionDomain.ts`
(`toRowDiscussions(raw, index, uploadedPicture)`: the iid branded, each `id` a `DiscussionId`, `earlier` and `last` with
`createdAt` in ms, authors domain `Person`s, `page` through `toWebPage`, mentions and refusals as sent;
`toDiscussionThreadReply(raw, uploadedPicture)`: the same for the thread's discussion, each comment's time and edit in
ms, its `body` through `descriptionDomain.ts` `toDescription(raw, field)`; `toMarkdownPreviewReply` the preview through
`toDescription`; `ReplyKind`, `Commenting`, `PendingDraft`, `DiscussionWriteReply` alias the generated; any bad id,
time or page throws with its field path); one person's activity in `ipc/activityDomain.ts` (`RowActivity`,
`ActivityAnswer`, `ActivityEntry` readonly, the generated `Activity` as `ActivityWhat` — `index.ts` re-exports them —;
`toRowActivity(raw, index)`: the iid branded, each entry's `at` in ms through `toTime`, a comment's or resolve's `page`
through `toWebPage`, refusals as sent; a bad field throws with its path); the description's shapes in `ipc/descriptionDomain.ts` (`toDescriptionReply`:
the generated tree, readonly, with every link's `page` at any depth branded `WebPage` by `domain.ts` `isLinkedPage`, `http://` or
`https://`, else it throws; `UploadKey` aliases the generated; `index.ts` re-exports the description types from here); the links' shapes in
`ipc/linksDomain.ts` (`LinksReply`, `DescriptionLinks`, `LinkedEpic`, `LinkedIssue`, `LinkedParent`, `LinkedCommit`, readonly;
`toLinksReply`: every line's and parent's `page` branded through `ipc/mergeRequestDomain.ts`'s exported `toWebPage`,
https only, as Rust's lookup sends them, else it throws with the field's path; refusals as sent; `index.ts` re-exports
them); the merge window's aliases `MergeView`, `ReturnTo`, `Leftover`,
`AbortReply`, `PushReply` in `ipc/localMergeDomain.ts`, which `domain.ts`'s `Listing` (`mergeRequest: MergeView | null`,
`toListing` maps `merge_request`) and `ChunkSource` import. `createTauriMergeRequests` (`ipc/tauriMergeRequests.ts`) opens one `Channel<ListMessage>` per
load; the load ends on the channel's `end` message or on the command's IPC failure, never on the command's own answer;
an unreadable page fails the load; a `checked` message goes to `onChecked` (`toCheckedRow`) whether or not the load
ended; `askGitLabAgain` passes `ask_gitlab_again`'s answer through (`projectCalls`, beside `findGitLabProject`); the three resolve methods, `rerequestReview` and `readJobLog` pass the commands' replies through, `readDiscussions` converts each row by `toRowDiscussions` and `readActivity` by `toRowActivity` (`rowReadCalls`), `searchPeople`/`changePeople` (`peopleCalls`) by `toPeopleSearchReply`/`toPeopleChangeReply`, `readDescription` and `readLinks` (`descriptionCalls`) by `toDescriptionReply` and `toLinksReply`, `readDiscussionThread` and `previewMarkdown` (`threadCalls`) by `toDiscussionThreadReply` and `toMarkdownPreviewReply`, and `replyToDiscussion`, `resolveDiscussion`, `submitReview` pass through; its `uploadedPicture` and `uploadedImage` are both `convertFileSrc(<username or key>,
PICTURE_SCHEME)` (`PICTURE_SCHEME` = `"yamt-picture"`, Rust's `merge_requests/pictures.rs` constant: `yamt-picture://localhost/<name>`;
the CSP also admits `http://yamt-picture.localhost`, the form `convertFileSrc` gives on Windows). `createFixtureMergeRequests(log, search)` (`ipc/fixtureMergeRequests.ts` over
`ipc/fixtureMergeRequestData.ts`): `?mr=<script>` (`list`, `local`, `slow`, `many`, `empty`, `noGlab`, `loggedOut`, `timeout`,
`refused`, `pageFails`) scripts GitLab's answers (`local`: `list`'s rows and end, then 1,000 ms later `LOCAL_CHECKED`:
!640 and !635 `mergesCleanly`, !638 `conflicts` counted — 4 conflict lines in `src/board/card.ts` —; the readiness cycle's conflicts carry counts: !640 `notCounted` `checking`, !639 `headMoved`, !636 `counted` 12 added, 3 deleted, 8 conflicting, five paths, 2 more, 1 not text, a draft its cycle entry's count; each row's page `<ORIGIN>/-/merge_requests/<iid>`; `openPage` logs
`mergeRequests.fixture_page`; `askGitLabAgain` logs `mergeRequests.fixture_ask_again` and answers at once; readiness by `index % 8`, size `null` when `index % 5 == 4` and +0 −0 on !635; `hasDescription` false on every 7th row from index 2 (`NO_DESCRIPTION_EVERY`, `NO_DESCRIPTION_AT`); every row an author, review
states cycling requested, reviewed, approved, changes requested, `approvedBy` the first `index % 4` people, three
reviewers on every 8th row from index 2; pictures only `data:` addresses (`fixtureUploadedPicture` stands in for the
scheme); `rerequestReview` answers after 1,000 ms and logs `mergeRequests.fixture_rerequest`: dmitri `refused`, a
non-reviewer `notReviewer`, any other reviewer `requested`; `readJobLog` logs `mergeRequests.fixture_job_log { page }`
and answers after `LOG_PAUSE_MS` 400 from `ipc/fixtureMergeRequestLogs.ts` `fixtureJobLog(page, listed)` over the
`LISTED_ROWS` 500 rows, by row and job name: every `lint:docs` a short timestamped log (`cut: false`; sections with
and without `\e[0K` before `section_start`, a `\r` progress line, `\r\n` ends, a `00O+` continuation, basic, bright,
256 and truecolor runs, an OSC title, a markup line), every `test:unit` about 9,000 lines under 512,000 bytes, built
once (`cut: true`); the `lint:docs` and `test:unit` of !632 (`NO_LOG_IID`) `noLog` and `failed` "glab timed out", of
!624 (`LOGGED_OUT_LOG_IID`) `notLoggedIn` and `glabMissing`; any other page, or a listed job of another name,
`notOffered`; `readDiscussions` (`ipc/fixtureMergeRequestDiscussions.ts` `discussionsScript(log, store)`, spread into
the source over its one `DiscussionStore` — `createDiscussionStore(LISTED_ROWS)`, each merge request's discussions
seeded at its first ask and changed by the thread script's writes, every note number from `takeNote`, above every
listed row's —) logs `mergeRequests.fixture_discussions { iids }` and answers after `DISCUSSIONS_PAUSE_MS` 400 the first
`FIXTURE_ANSWERED` 10 distinct iids by `fixtureDiscussions(iid, store)`, the unresolved ones: !637 (`THREADS_IID`) and
!636 (`LOCKED_THREADS_IID`) the turn rule's cases d01–d16 (`ipc/fixtureMergeRequestTurnCases.ts` `turnCases`, ids the
decimal serial padded to 40 digits, as `tests/glab/mr-threads`), every other row its `openDiscussions` one-comment
discussions (ids `iid × 100 + n`), the second's last comment by the row's first reviewer and newer, so turns for `sam`
and for each reviewer occur both ways, and the due rows' first one asking their reviewer (`ASKED`: !618, !633 and !623
`@sam`, !602 `@anna`, its mentions by `mentionsIn`), so it is that reviewer's turn (the review orders the WebKit steps
expect), a markup text, !638's 400-character line, pageless notes on every 6th row, !615
(`DISCUSSIONS_FAILED_IID`) `failed`, !629 (`DISCUSSIONS_LOGGED_OUT_IID`) `notLoggedIn`, an unlisted iid `failed`; the
thread's five methods (`ipc/fixtureMergeRequestThreads.ts` `threadsScript(log, store)`, the same store): a read logs
`mergeRequests.fixture_thread { iid, discussion }` and answers after 400 ms (an unknown discussion `notFound`;
`commenting` `locked` on !636; !637's d13 `failed` "glab timed out" at its first read per source, then read: the
panel's Retry), a write logs `mergeRequests.fixture_write { kind, iid, discussion }` and a preview
`mergeRequests.fixture_preview { iid }`, both after 300 ms, never a text; a blank text `refused` "There is nothing to
send.", one starting `refuse` `refused` "403 Forbidden", `fail` `failed` "glab timed out", an unknown discussion
`refused` "404 Not Found", a write on !636 `refused` "403 Forbidden", else `sent` and the store changed (a comment
appended as sam's, a draft pending, `resolved` set, submit publishing every draft as sam's comments); comments and
previews rendered by `ipc/fixtureMergeRequestRendering.ts` (`renderedText`: a paragraph per line, `**x**` strong,
`@name` a link; `textComment`); `searchPeople` and
`changePeople` (`ipc/fixtureMergeRequestPeople.ts` `peopleScript(log, listedRows)`, spread into the source): a search
logs `mergeRequests.fixture_people_search { text }` and after 300 ms finds the listed people and `SEARCH_ONLY_PEOPLE`
(erik, olga, rita) whose username or name holds the text in any case, at most 20; a change logs
`mergeRequests.fixture_people_change { iid, group, action, username }` and after 1,000 ms answers: an unlisted iid
`failed`, rita (`REFUSED_PERSON`) `refused`, a remove `changed` without them, an add of olga (`FREE_TIER_PERSON`) or of
anyone unknown `unchanged` with the lists as they are, any other add `changed` with them (a reviewer `requested`); a
`changed` reply's lists are kept per iid until the page reloads; `readDescription` and `uploadedImage`
(`ipc/fixtureMergeRequestDescriptions.ts` `descriptionScript(log, listedRows)`, spread into the source): an ask logs
`mergeRequests.fixture_description { iid }` and after `DESCRIPTION_PAUSE_MS` 400 answers `fixtureDescription(iid, firstAsk,
listed)` through `toDescriptionReply`: !640 every element of request rule 3 (pages, a refused `mailto:` and `javascript:` link, an upload that
loads, one that does not, a `data:` stand-in for another site's image, a refused image, ruby, plain and mermaid code), !639 120 paragraphs, !637
empty, !636 `failed` "glab timed out" on this window's first ask and !640's description after, !635 text that looks like
markup, a listed row without a description empty, any other "Description of !<iid>."; `uploadedImage` (`fixtureUploadedImage`)
gives a `data:` picture for `upload~0…01` and the broken picture for any other key; `readLinks`
(`ipc/fixtureMergeRequestLinks.ts` `linksScript(log)`, spread into the source): an ask logs `mergeRequests.fixture_links
{ iid }` and after `LINKS_PAUSE_MS` 400 answers through `toLinksReply`: !640 every kind of line (epics `&3`, `&4`
closed, `design&2` not shown; issues `#12` with parent `&3`, `#13` with parent `#12`, `other/lib#5` closed,
`secret/vault#9` not shown; commits `fa3335f3`, the range `a1b2c3d4…e5f6a7b8`, `secret/vault@0badc0de` untitled), !636
`failed` `TIMED_OUT` "glab timed out" on this window's first ask and !640's links after, !634 `notLoggedIn` every time,
any other three empty groups; `readActivity` (`ipc/fixtureMergeRequestActivity.ts` `activityScript(log, withEntries)`,
spread into the source): an ask logs `mergeRequests.fixture_activity { username, asked }` and after `ACTIVITY_PAUSE_MS`
400 answers the first `FIXTURE_ANSWERED` 10 distinct iids, the entries timed from the answer's `Date.now()` and only
with `?mr=list` or `?mr=local` (every other script reads each row with none): sam every kind on !640 six hours apart and
the range edges one minute inside and outside (!639/!638 a week, !637/!635 3 days, !630/!629 at 89/91 days), anna
!640 labels, !636 a comment, !633 reviewers, ben !633 commits (another author's row) and !620 a comment 400 days back,
dmitri's !640 `failed` "glab: Timeout on MergeRequest.iid", anyone else nothing; a resolve answers after a
second: !640 `started` with conflicts, !632 `started` clean, !624 `refused` `localAhead`, !616 `windowFailed`, any
other `started`; `findLocalMerge` is then `merging { iid, windowOpen: false }`, and after a `continueMergeRequest` of
that iid `windowOpen: true`); without `mr`, or with an unknown script (`mergeRequests.fixture_miss`), the project is
`none`. The merge window's fixture operation (`ipc/fixtureOperations.ts`) takes `?mergeRequest=created|moved|unchanged|detached|same`
with `?operation=merge` (Continue answers `ReadyToPush`), `?clean` (no file listed), `?push=rejected` (the first push
fails) and `?leftovers` (Abort leaves two).

---

## 5. Frontend modules and fences

### 5.1 State ownership — the table that prevents the classic mistake

| state                                                                                                                                        | owner                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | why                                                                                                                                                                                                                                                                                                      |
| -------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| left/right/center document text                                                                                                              | CodeMirror `EditorState`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | rope, transactions, undo                                                                                                                                                                                                                                                                                 |
| chunk current positions in center                                                                                                            | `editor/chunkField` (`StateField`), seeded from each chunk's `middle` range (the stages' base, or the disk text, plan §2 #53)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | mapped per CM1, or set as given by `placeSpans` (an action's chained final spans, CM7; undo's snapshot through `invertedEffects`)                                                                                                                                                                        |
| chunk apply status, per side (`{ local, remote }`, each `pending`/`applied`/`ignored`; plan §2 #33)                                          | same `StateField`: `setStatus` only in the throwaway steps of an action's chain (CM7); dispatched: wholesale by `placeSpans` (actions, undo/redo), or ignored on both sides when a user edit deletes an open block (CM8); side panes hold a read-only mirror the controller pushes after each center transaction                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | **undo must revert status together with text**                                                                                                                                                                                                                                                           |
| left/right decorations                                                                                                                       | derived from the pane's fixed ranges + the mirrored status                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | immutable docs                                                                                                                                                                                                                                                                                           |
| find space above line 1 (while any pane's find bar is open)                                                                                  | `findSpace` field in every pane (`editor/internal/find.ts`), pushed by the controller each frame from "any pane's bar open"                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | no history; same space in all three panes keeps them aligned (plan §2 #44)                                                                                                                                                                                                                               |
| drag over the icons: the press, the covered changes' highlight                                                                               | the press in `editor/internal/drag.ts` (`IconDrag`); the highlight in a side-pane field (`covered.ts`), pushed by the controller                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | no history; derived from the press and the pointer each frame                                                                                                                                                                                                                                            |
| which side pane has the keyboard                                                                                                             | the browser's focus (CodeMirror's `cm-focused` on that pane), never copied                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | an outline drawn only under it can never show where keys do not go; it hides while another app has focus (plan §2 #54)                                                                                                                                                                                   |
| each side's focused or remembered change                                                                                                     | `sideMarks[side]` field in that side pane's own state (`editor/internal/sideMark.ts`, `SideMark` = `change{id}` \| `alone{remembered}`), set by `setMark`, moved on by the controller's `showStatuses` push when its change stops waiting                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | no history; chunk ids are fixed, so middle edits never invalidate it (plan §2 #54)                                                                                                                                                                                                                       |
| scroll positions                                                                                                                             | DOM (`scrollDOM.scrollTop`), driven by `editor/scrollSync`; a far scroll that shows none of a pane's rendered lines is landed exactly by that pane's `exactScroll` (`editor/internal/exactScroll.ts`, plan §2 #82)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | not state, derived                                                                                                                                                                                                                                                                                       |
| chunk rows, wave rows and scroll anchors                                                                                                     | one cache in `editor/internal/frame.ts` (`Frame`: rows from `lineBlockAt`, each pane's wave tops from `waveStarts`, the sync's anchors), dropped by `rowsChanged`: doc change, measured heights (`geometryChanged`), statuses, either fold field; the strips move their kept nodes per frame                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | derived, cached (plan §2 #51)                                                                                                                                                                                                                                                                            |
| unchanged runs and which of their steps still hide                                                                                           | merge: the middle's `foldField` (`editor/internal/folds.ts`), value `FoldState` (= `FoldSteps<Pane>`, `foldSteps.ts`): `runs` — every level of every run for all three panes, never dropped, the middle's ranges mapped through every edit — and `hiding` — per run, how many innermost levels still hide; clicks, reveals and a delete at a wave edge only lower a count (`showFolds`), the collapse toggle sets them all to 0 or back to each run's level count (`collapseSpec`, `setHiding`); each side holds only the counts (`FoldFields.sides`, `readonly number[]`) pushed by `pushFolds` when `hiding` changes, its levels rebuilt from the fixed runs. Range: the left column's `ownerSteps` (`editor/internal/columnFolds.ts`, `FoldSteps<Column>`): runs replaced at open and at each on (`renewSpec`, from the differences and the threads then: every shown thread's unchanged lines, drafts included, are run edges — `unchangedRuns`, overlapping or touching runs joined by `joinSpans`), counts lowered by clicks and reveals; the right column's `mirrorSteps` takes the whole value from the left's update listener (`mirrorSpec`) | no history (every fold spec carries `addToHistory.of(false)`, only `placeSpans` is snapshotted); one owner per window, the others mirror it (plan §2 #63, #68, #126, #145)                                                                                                                               |
| the hovered wave run                                                                                                                         | `Folding` (`editor/internal/folding.ts`), one listener set on the wave's hosts — the merge's three panes and both strips, the range's two columns and strip (`RangeFolds`, `rangeFolds.ts`); toggles `fold-wave-hover` on every `[data-fold-run]` node of that run; nodes made later ask `hovered()`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | no history; pointer state only (plan §2 #63, #126)                                                                                                                                                                                                                                                       |
| each pane's wave phase (`--fold-wave-x`, `--fold-wave-period` on the pane hosts)                                                             | `ChainPhases` (`editor/internal/wavePhase.ts`) over a `WaveChain` (a pane, then strip–pane links): `WavePhases` for the merge's three panes, `RangeFolds` for the range's left → strip → right; written on a pane-host resize or a resolution change, only when the value changed, from the scrollers' and strips' edges rounded to device pixels; removed by `destroy()`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | derived from layout, never read per scroll frame (plan §2 #51, #64, #126)                                                                                                                                                                                                                                |
| the range's line-number drag (press, pointer, end, pending frame)                                                                            | `ThreadDrag` (`editor/internal/threadDrag.ts`): `#held` — the pressed `ThreadLine`, the left column's hidden lines at the press, the end, the last pointer position — set by `start`, the end moved only in its one `requestAnimationFrame` (asked by a pointer move or a column scroll) and at release; cleared with every listener at release, cancel (Escape, `pointercancel`, window blur) and `destroy`; the place goes to `RangeController` (`#dragged`) through `DragEvents`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | no history; never in Vue; layout read once per frame (plan §2 #145, #148)                                                                                                                                                                                                                                |
| the range thread under the pointer                                                                                                           | `RangeController.#hovered` (`editor/range.ts`): a box key written only through `ThreadHosts`' `hovered(key \| null)` from each host's `pointerenter`/`pointerleave`; dropped by `showThreads` when that key is no longer shown                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | no history; never in Vue (plan §2 #145)                                                                                                                                                                                                                                                                  |
| the range's tinted lines                                                                                                                     | each column's `threadTint` field (`editor/internal/threadTint.ts`, read by `tintOf`), set only by the `showTint` effect `RangeController.#tint` dispatches: the union of the drag's place, every draft's and the hovered thread's (`placesTint` over `diffOrder.ts` `placeSpans`, spans joined by `joinSpans`), dispatched only when a column's spans differ from its field (`sameSpans`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | no history; `theme.css` paints `cm-thread-tint` as a translucent layer over the difference colours (plan §2 #145, #148)                                                                                                                                                                                  |
| file list, opened files, active file, the shown failure, notices about disk changes                                                          | `ui/store.ts` (module singleton via `useAppStore()`, no Pinia); each opened file's `MergeView` registers `{ unsaved, markSaved }` with `store.track`; the marks are git's view, re-read on window focus (plan §2 #49); `notices` (one per path) set by `ui/diskChanges.ts` from Rust's `DiskChange`s (#52)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | chrome only; what the disk looked like lives in Rust's `MergeSession`                                                                                                                                                                                                                                    |
| saved point per opened file (the dot)                                                                                                        | `MergeController`'s `SavedPoint` (`editor/internal/savedPoint.ts`): the Result's text, every change's statuses and which text was written (`fileText` or `asShown`), set at open, by each Save and by Mark resolved; `useMergeController.unsaved` follows `onUnsavedChange`; `ui/saving.ts` holds the per-file write claims and the last format outcome per file                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | one place decides "unsaved work" (plan §2 #37, #65, #69, #71)                                                                                                                                                                                                                                            |
| language-server problems in the Result                                                                                                       | `@codemirror/lint`'s field plus `problemsField` (`editor/internal/problems.ts`: each server's answer, the versions still answerable) in the middle pane; counts out through `onProblemsChange` into `useMergeController.problems`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | the lsp client owns the order of answers; the editor only maps them (plan §2 #70)                                                                                                                                                                                                                        |
| language servers: specs, runs, states, logs                                                                                                  | the app's one `LanguageServers` (`lsp/`), built in `main.ts` and held by the store; `serverViews` mirrors `views()` on `onChange` (`ui/servers.ts`); processes are Rust's `Host` (`yamt-lsp-host`); the per-repository answer, the found servers switched off per repository (`off`, plan §2 #83) and the added servers are the settings file's `languageServers`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | one owner per fact; Vue holds a mirror only (plan §2 #67, #70, #83)                                                                                                                                                                                                                                      |
| servers found in this repository, the repository root                                                                                        | `ui/serverSetup.ts` (`found`, `root`; read as `foundServers`, `serverRoot`), written only by its detection in `startUp` (after the file list and the settings) and `refocus`; it hands `setSpecs` the found servers not switched off (`offServers`: the settings file's `off[root]`) plus the added servers and applies the answer the settings file holds; `switchServer` writes a switch and applies again                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | one sequence owner and one place off is applied; the question is asked only by `startUp` and lists only the shown servers (plan §2 #70, #71, #83)                                                                                                                                                        |
| pinned language servers                                                                                                                      | `ServerPins` (`ui/serverPins.ts`, created by `createServerSetup`, which owns the root): `pinnedServers` for this root, changed only by `togglePin`; localStorage `yamt.servers.pinned` = { root: [server keys] }                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | a window choice like #58; pins never read `off`, so a server switched on again is pinned again (plan §2 #83)                                                                                                                                                                                             |
| choice per file the editor cannot show (its sides); the side taken (choice and deleted-side text files)                                      | `choices` shallowRef in `ui/store.ts`: set by describe, dropped and described again by reset; one `taken` map (`Taken`: by a side, or by the disk) set by `takeSide` and by a disk change that staged a choice file; a deleted-side file "resolved on disk" comes from its `middle` kind; deleted by reset                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | the index decides "resolved"; `taken` only picks the view's line and the middle pane's content (plan §2 #36, #47, #52)                                                                                                                                                                                   |
| summary counts of the open file                                                                                                              | `shallowRef` in `useMergeController`, fed by `MergeController.onSummaryChange`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | per controller                                                                                                                                                                                                                                                                                           |
| what the files' grid cell shows                                                                                                              | `screen` shallowRef in `ui/store.ts` (`Screen` = files \| settings \| serverLog{name} \| mergeRequests, the last only in the compare and range windows): the gear (`openSettings`), "Back" (`closeSettings`, `closeServerLog`), Show log (`showServerLog`), a file picked in the list (`pick`); `openSettings`/`closeSettings` are `ui/screen.ts` `settingsScreen(screen)`, the one pair all three stores spread; never by the app's own `open`; a compare or range window asked for its merge-request page at start (`--mr`, a launcher start: `WindowStart.screen` `mergeRequests`) is put on it only by `ui/startScreen.ts` `openAtStart`, through the slice's `show`, once `findProject` answered `found`; `none` reports `{ action: "openMergeRequests", why }` to the problem bar instead and the files stay (plan §2 #167, #210)                                                                                                                                                                                                                                                                                                               | the files stay mounted and only hide, so their text, undo history and scroll stay (plan §2 #56, #70)                                                                                                                                                                                                     |
| the settings in use (theme, key bindings, the file's path)                                                                                   | `settings` shallowRef in `ui/store.ts`, changed only by the replies of the four settings calls (`ui/settings.ts`), re-read on window focus with the file list; `preferences` is computed from it and handed to every opened file's controller                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | the file is the truth (Rust `yamt-settings`); a failed call keeps the settings in use (plan §2 #57)                                                                                                                                                                                                      |
| the page's theme attribute (`<html data-theme>`) and `color-scheme`                                                                          | set before the first frame by the shell's start script; `main.ts` reads it as the start theme through `themeOf` (an unknown value → `dark`); afterwards written only by `useThemeAttribute()` (`ui/settingsStore.ts`, called by both roots) from the registered store's `settings.theme`, with `documentElement.style.colorScheme` from `themeKind` (plan §2 #102)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | one palette per theme: `style.css` `@theme` (yamt Dark) and `themes/<name>.css` (plan §2 #57, #102)                                                                                                                                                                                                      |
| the AI agent switch (`ai`)                                                                                                                   | the settings file (`yamt-settings` `StoredSettings.ai`), written only by `set_ai` (Settings → "AI agent", `ui/AiSetting.vue` through the settings seam's `setAi`, in the compare and range windows); each window reads it once at its start in the same read as its theme (`window.rs` `open_with_data_folder`): a range window's `Mutex<AiState>` (`ai.rs`) and its page's `data-ai` come from that read and never change; the window's `SettingsInUse.ai` only shows the file's value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | windows opened afterwards get a change, open ones keep theirs; no flag, variable or pass-on reaches the AI (plan §2 #108, #210, RK83)                                                                                                                                                                    |
| the last project (the repository root a launcher start opens)                                                                                | `<data_dir>/yamt/last-project` (`yamt-settings` `last_project.rs`: `remember_project`, `last_project`), written only through `src-tauri` `last_project::remember` by the merge window (`lib.rs` `merge`), the range window (`range.rs` `manage_range_in`) and the compare window when it found a GitLab project (`compare.rs` `manage_compare_in`); read only by `last_project::launcher_folder` for `Invocation::LastProject`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | one writer function, last write wins; never in the settings file, which users relocate and share (plan §2 #210, RK82)                                                                                                                                                                                    |
| each pane's dark flag and key bindings                                                                                                       | CodeMirror compartments in each pane, reconfigured by `MergeController.setPreferences`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | no history; the same preferences reach every opened file, shown or hidden (plan §2 #57)                                                                                                                                                                                                                  |
| toolbar buttons the user hid                                                                                                                 | `HiddenButtons` (`ui/toolbarButtons.ts`, `storedValue` from `ui/windowStorage.ts`) held by the store: read as `hiddenButtons`, changed only by `toggleButton` from the toolbar's right-click menu; Abort merge, Undo and Redo hidden at first (`HIDDEN_AT_FIRST`, one start state per id); stored in localStorage `yamt.toolbar.hidden` as an object of the buttons the user decided (id → hidden); an array stored before #74 (hidden ids) reads as decisions for the seven ids it can name                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | one choice for every file, remembered across restarts; a button added later keeps its own start state until decided (plan §2 #58, #74, #1091)                                                                                                                                                            |
| whether unchanged lines collapse                                                                                                             | `Collapsing` (`ui/collapsing.ts`, `storedValue`), one per window store (merge `store.ts`, range `rangeStore.ts`): read as `collapsing`, flipped only by `toggleCollapsing` from the merge toolbar's or the range header's "Collapse unchanged fragments" button (`COLLAPSE_LABEL`); stored in localStorage `yamt.collapse.unchanged`, the same key for both windows, anything but `"false"` is on; each `MergeView` passes it to `useMergeController`'s `collapsed` option and `useRangeController` reads the range store's, each watch calling `setCollapsed` on every live controller                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | one choice for every file of both windows, remembered across restarts; never part of `Preferences`, so re-applying preferences cannot reset shown runs (plan §2 #68, #126)                                                                                                                               |
| whether the file list shows                                                                                                                  | `fileListShown` shallowRef in `ui/store.ts`, true at every start (never stored); flipped only by the store's `fileListKey`, which `App.vue` calls from a window `keydown`: nothing off the files screen (`fileListKey.ts` `windowKey` answers false before the key match, plan §2 #199), on a press already handled, while a question waits, or for a key not bound to "Toggle file list" (`pressesKey`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | `App.vue` hides `FileList` with `v-show`, so its width and closed folders survive (plan §2 #61); `SideColumn` (`onFiles`) shows only on the files screen in every window, so the column comes back as it was (plan §2 #199)                                                                              |
| the window-wide search (query, Match Case, pane filters, results, closed groups, dismissals, the go-to request, shown, the new-search count) | one `Searching` per window store (`ui/searching.ts` `createSearching`; merge `store.ts` over `mergeSearch.ts`, range `rangeStore.ts` over `rangeSearch.ts`); the runner (`searchRun.ts`) writes only `results`/`running`; `fullRuns` counts new searches, written only by `searching.ts`'s `onFullRun` callback; results are previews and line/column numbers, never document text or a position; the merge window reads an opened file's live Result only through `LiveResults` (`track`/`untrack` by each `MergeView`, its handle's `lineUp()`) at the moment it searches that file; a go-to request is consumed once by the shown view on its path (`took`); the results list's scroll position and keyboard row: `SearchResults.vue` only (top on each new search, clamped to the end when rows shrink)                                                                                                                                                                                                                                                                                                                                           | remembered while the panel is hidden, never stored; a new stop clears it and searches the new stop's files again (`stops.ts`); a Result change or a disk change re-searches that file after 300 ms (plan §2 #127)                                                                                        |
| the file list's view (list or tree), its width and its closed folders                                                                        | the view: one `FileListView` per window store from `createFileListMode` (`ui/fileListMode.ts`, `storedValue`, localStorage `yamt.files.view`, anything but `tree` is the list), held as `listMode` by `store.ts` (merge) and `rangeStore.ts` (range), switched only by its `toggle` on `FileList.vue`'s `toggleMode` event, read by `FileList` (its `mode` prop), by the window's next-file rule (`sidebarOrder`: `opening.ts` `moveOn`, `rangeReviewed.ts` `mark`) and by the range window's copied paths (`RangeApp.vue` `unreviewedPaths`, plan §2 #204); the width from `createFileListWidth` (`ui/fileListWidth.ts`, localStorage `yamt.files.width` in px, `FILE_LIST_BOUNDS` 160 px … half the window, the CSS and the clamp from the same constants; a double-click on its handle forgets it); closed folder paths in `FileList.vue`'s session-only `shallowRef`, the shown file's folders opened whenever `active` changes                                                                                                                                                                                                                   | the view: one writer, so the next file and the copied paths follow the order the sidebar shows (plan §2 #201, #204); the width and the closed folders: one reader and one writer, both in `FileList`; the view and the width are remembered across restarts like #58, folders are not (plan §2 #61, #84) |
| the three panes' split                                                                                                                       | `PaneSplitState` (`ui/paneSplit.ts`, `storedValue`) held by the store: `paneSplit` = Local's and Remote's shares (Result the rest), written only by `setPaneSplit` from a divider drag (`usePaneDividers`: `dragged` over the widths measured at the press) and `resetPaneSplit` from a double-click; localStorage `yamt.panes.split`, anything invalid reads as thirds                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | one value for the window; every MergeView and ChoiceView derives its grid (`paneColumns`), no copy per file (plan §2 #84)                                                                                                                                                                                |
| the diff windows' column split                                                                                                               | `DiffSplitState` (`ui/paneSplit.ts` `createDiffSplit`, `storedValue`) held by `compareStore.ts` and `rangeStore.ts`: `diffSplit` = the left column's share (Right the rest), written only by `setDiffSplit` from the columns' divider drag (`useDiffDivider` in `usePaneDividers.ts`: `draggedDiff` over both column hosts' widths measured at the press, no drag without both hosts) and `resetDiffSplit` from a double-click; localStorage `yamt.panes.diff`, anything but a number from 0.01 to 0.99 reads as equal columns                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | one stored value for both diff windows; every CompareView and RangeView derives its grid (`diffColumns`), each column at least 220 px, no copy per file (plan §2 #203)                                                                                                                                   |
| what git is doing, the merge yamt started and both panes' names                                                                              | `operation`, `mergeRequest` (`MergeView \| null`, the merge of a merge request yamt started here, plan §2 #140) and `sideNames` shallowRefs in `ui/store.ts`, written only by `refreshFiles` (`ui/listing.ts`) from each `listStop` reply (at start, on every focus and after every action), the one reply that also carries the files; `nextStop` (`ui/stops.ts`) on `MovedOn`; Abort's question and leftovers notice (`ui/aborting.ts`) and the push offer (`ui/pushing.ts`) read `mergeRequest`, never write it                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | one source: git's view now, plan §2 #85, #87; the file list's tag (`OperationLabel`, #92), both headers and the buttons read the same reply; the record is Rust's (`yamt-local-merge`), read fresh on every list                                                                                         |
| the stop the window shows and its per-stop state                                                                                             | the store's `stop` token (`ui/currentStop.ts` `Stop`: `{ dropped }`), replaced only by `nextStop` (`ui/stops.ts`), which clears opened views, choices, taken sides, write claims, format notes, the stop's questions, `stopMessage` (git's message for a stop without conflicts, set only there) and lists as at start; a reply is applied only through `landed(stop, call)`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | one place a stop ends (plan §2 #89); a late reply from an old stop changes nothing; a `StopMovedOn` always goes there                                                                                                                                                                                    |
| whether git is running (Continue, Abort, Push) and the two buttons                                                                           | `running` in `createGitRun` (`ui/gitRun.ts`), the one writer: set for the call, cleared unless the reply ends the app; Continue's `ReadyToPush` and Abort's leftovers keep it set (the window is ended for every reader while the push question or the leftovers notice shows; `ui/pushing.ts` runs the push and `closeEndedMerge` through it); `AbortState` (`ui/aborting.ts`) and `ContinueState` (`ui/continuing.ts`: noOperation \| filesLeft \| writing \| ready \| running) computed from it, the operation and the files; `MergeToolbar`/`ToolbarMenu` list them by `listedButtons(operation)` (`ui/toolbarButtons.ts`); the close guard refuses while running                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | one owner for "git runs" (plan §2 #88, #89, #141); a success that ends the app keeps it `running` while Rust ends the window                                                                                                                                                                             |
| disk versions across the stops of one run                                                                                                    | Rust: `MergeSession.first_disk_version` (from `open_after(root, highest)`), `Merge::MovedOn.highest_disk_version` in `src-tauri/src/merge.rs`; a write below the session's first version answers `StopMovedOn`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | versions never repeat within a run, so an old stop's write never lands on the next stop's file (#1383)                                                                                                                                                                                                   |
| the merge this run holds, a committed merge yamt started                                                                                     | Rust `Merge` in `src-tauri/src/merge.rs` (`Mutex<Merge>`): `Committed { root, offer: PushOffer }` set only by `continue_operation` after a live record's `committed()`, left for `Finished` only by `push_merged_branch` (`Pushed`) and `end_committed` (`close_ended_merge`); a failed push keeps it                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | the push needs the root and the offer after the record is gone (plan §2 #141)                                                                                                                                                                                                                            |
| the merge of a merge request yamt started (its record)                                                                                       | Rust `yamt-local-merge`: `<git dir>/yamt-merge-request.json` (format 1), written only by `start` (sync + rename, before the first change), removed by `start` (stale, or a refused checkout), `LiveMerge::restore` and `LiveMerge::committed`; never held in memory: every list, Continue, Abort, `find_local_merge` and start-up read it fresh (`find_live`, `local_merge`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | lives exactly as long as the checkout; a restart or a plain `yamt` finds it (plan §2 #140)                                                                                                                                                                                                               |
| the start lock and the window claim                                                                                                          | Rust `yamt-local-merge` (`record.rs` `hold`): `<git dir>/yamt-merge-request.lock` held by `start` while it runs; `<git dir>/yamt-merge-window.lock` held by the merge window's `WindowClaim` (`claim_window` in `outcome.rs` `startup`, kept by `lib.rs` `merge()` until `window::run` returns), probed by `window_is_open`; the files are never removed                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | one start and one window per checkout; the OS releases a lock on any exit (plan §2 #139, #143)                                                                                                                                                                                                           |
| whether the minimap shows (Alt held)                                                                                                         | `useAltHold()` (`ui/altHold.ts`), one instance in `App.vue`: a `shallowRef` set by Alt's own key press and cleared by its release, another key, window blur, the page hidden or a key/pointer event reporting Alt up (`heldAfter`, pure, fed by `useKeyHold`'s listeners in `ui/keyHold.ts`); pointer listeners exist only while held; never stored. `App.vue` passes it to every `MergeView` as `minimap`; MergeView hands `shown && minimap` and the Result shown as text (`showsMinimap`, the rule `centerLine` also uses) to `useMergeController`'s `minimap` option → `MergeOptions.minimap` / `showMinimap` (plan §2 #80 hold, #81)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | one window-wide fact, one writer; hidden files never get it, so they compute nothing                                                                                                                                                                                                                     |
| the Result's minimap (code tiles, slider, edge marks)                                                                                        | `Minimap` (`editor/internal/minimap.ts`), owned by `Frame`: one `.minimap` box in the right pane's `view.dom`, `display: none` while not shown; code rows in `MinimapTiles` (128 rows each) dropped by `staleTiles` and outside the window, all dropped while hidden; slider and canvas window from `minimapLayout` per frame while shown; edge marks from `Frame`'s rows and the Result's diagnostics, dropped when rows move or problems arrive; theme colours read when shown or after the dark flag changed; no history (plan §2 #81)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | derived from the one geometry cache, the one tint rule (`paneTone`) and the one syntax table (`SYNTAX_COLOURS`); nothing to keep                                                                                                                                                                         |

The compare window (`yamt --diff`, plan §2 #93–#97) has its own rows:

| state                                                                           | owner                                                                                                                                                                                                                                                                                                                                 | why                                                  |
| ------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------- |
| each column's text while its tab is mounted                                     | that column's CodeMirror `EditorState` (`CompareController`); Vue never holds it: a column's text passes once, from `settled`/`settleNow` into `saveColumn` → `setColumn`                                                                                                                                                             | as the merge window's documents                      |
| the stored copy of every tab's texts, the tab list, names, languages, shown tab | Rust `yamt-compare` `TabStore` (`<data_dir>/yamt/compare/`, `CompareState = Mutex<TabStore>`); the window's `tabs`/`shown` in `ui/compareStore.ts` are written only from its replies                                                                                                                                                  | survives a restart, a crash and a kill (plan §2 #97) |
| each column's version, the columns edited since their last send                 | `Settle` (`editor/internal/compareSettle.ts`), from the versions `loadTab` returned; Rust stores a column only for a higher version, `showComparison` applies a reply only when both versions are current                                                                                                                             | a late reply never tints changed text (plan §2 #95)  |
| the differences shown                                                           | each column's `differenceField` (`editor/internal/compareFields.ts`): set by a reply, mapped through edits until the next                                                                                                                                                                                                             | built once per reply, never per key (plan §2 #96)    |
| Auto's finding per tab                                                          | the controller (`compareLanguage.ts`), reported through `detected` to `compareStore.detected` (names only)                                                                                                                                                                                                                            | the toolbar's "Auto · JSON"                          |
| the compare window's notices, problem, question, screen, tab panel shown        | `ui/compareStore.ts` + `ui/compareNotices.ts` (notices), `fileListKey` the one writer of `fileListShown`; settings through the seam `ui/settingsStore.ts`, which the merge store registers too; the screen also by the merge-request slice's `show`/`close`; `CompareApp` shows the tab panel only on the files screen (plan §2 #199) | one store per root (plan §2 #94)                     |

The range window (`yamt --diff=<a>..<b>`, plan §2 #103–#127, #195, #199) has its own rows:

| state                                                                          | owner                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | why                                                                                    |
| ------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| the Reviewed marks: the stored marks and their kept texts                      | Rust `yamt-reviewed` `ReviewedStore` (`<data_dir>/yamt/reviewed/<repo key>/<review>/`: `reviewed.json` format 1, `texts/<blob id>`, `lock`), one per range window as `RangeState.reviewed: Mutex<ReviewedStore>`; the file written only by `open` (unlisted marks dropped, unkept texts swept), `mark` and `unmark`, each under the lock after a re-read; `unreviewed_paths` (the terminal's `--unreviewed`, plan §2 #206) reads it without the lock and writes nothing                                                      | survives a restart; two windows on one review keep both clicks (plan §2 #195, RK79)    |
| each listed file's mark in the window, the count, busy                         | `ui/rangeReviewed.ts` `createRangeReviewed`, held by `rangeStore.ts` as `reviewed`: `marks` written only after Rust answered ok — `load` (`listReviewed` at start-up), `toggle` and `reviewFromStart` (`markReviewed`/`unmarkReviewed`) —; `counted` computed from it; `busy` true until the first list answers ok and while a write runs; read by `RangeApp` (the view kind), `RangeView` (the button, the count) and `RangeFileRow` (the row mark)                                                                         | Rust's classification at open, changed only by this window's own clicks (plan §2 #196) |
| the mounted views (`shown`, `visited`, `recent`) and a view's load             | `ui/rangeVisited.ts` over the range store's refs: `markShown` (at most `MOUNTED_FILES` 16, the least recently shown unmounted first) and `loadView`, the one view-load rule — a failure unmounts the file and reports, a success clears the problem about its path —, called by `rangeStore.ts` `loadFile` and `reviewed.loadSince`                                                                                                                                                                                          | one rule for the whole and the since-review view (plan §2 #195)                        |
| what the window names and the range's totals (`start.heading`, `start.totals`) | Rust: the `--review-of` and `--mr-*` arguments parsed once into `RangeOf` (`args::parse`; for `--diff=!<iid>` `range.rs` `MergeRequestWindow::of` builds it from `prepare_open`'s `RangeToOpen`), read once by `range.rs` `manage_range_in` (`heading_of`) into `RangeState.heading`, never changed; `totals` computed by `yamt-range` `entries::totals` in each `Range::start`; the window's `start` written only from `openRange`'s reply; read by `RangeHeadingLine` and `columnNames` (headers, pane titles, empty text) | one naming and one sum for the title bar and the line (plan §2 #199)                   |

The merge-request page (plan §2 #128–#143, #149, #151–#157; the compare and range windows) has its own rows:

| state                                                                                                                                                                                                                               | owner                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | why                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| the window's GitLab project or why there is none, the pairs' folder, the pages a list, a discussions reply, an activity reply, a description reply, a links reply, a thread or a preview handed out, the run's merged pairs                            | Rust `MergeRequestState` (`src-tauri/src/merge_requests.rs`), managed once per compare or range window: `gitlab` (`Result<GitLabRepository, NoProject>`) set at start only (`manage`: `gitlab_repository`, offline, or the launcher start's `NoProject`); `pages: Mutex<BTreeSet<WebPage>>` (every row's and failed job's page, every answered note's page, every first comment's link page, every activity entry's page, every description link's page, every links line's and parent's page, every thread comment's page and its links' pages, every preview link's page) written only through `offer`, from `merge_requests/list.rs` `forward_page` before each page is sent, from `discussions_reply` (`merge_requests/discussions.rs`, the read's `pages`) and `activity_reply` (`merge_requests/activity.rs`, the read's `pages`) before its rows are returned and from `links_reply` (`merge_requests/links.rs`) before its reply is returned, and through `offer_described`, from `description_reply` (`merge_requests/description.rs`) and from `thread_reply` and `preview_reply` (`merge_requests/discussion_thread.rs`) before each reply is returned; read only by `open_page` and `read_job_log` (`job_logs.rs` `job_log_reply`); `merged: Mutex<MergedPairs>` (each merged (target, source) pair's `Merged` — clean, or conflicts with their `ConflictCount` —, never cleared) written only by `yamt_merge_requests::check_conflicts`, locked by `list` for the whole check, never held with `pages`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | the window can open or read the log of only an address this window was sent (plan §2 #133, #137, #158, #162, #172, #176, #180, #182, #193, #212); no pair is merged or counted twice in a run (#149, #208)                                                                                                                                                                                                                                                                                                                                 |
| the uploaded pictures a list, a discussions reply, a people search, a people change or a thread offered, the uploads a description, discussions, thread or preview reply offered, the pictures fetched, the fetches running         | Rust `MergeRequestState.pictures: Pictures` (`src-tauri/src/merge_requests/pictures.rs`), the one gate: `Mutex<PictureShelf>` + `Condvar`; `offered` (a username or an `UploadKey` → `PictureAddress`, the latest) written only by `Pictures::offer` (usernames), called by `offer` (from `forward_page` before each page is sent, from `discussions_reply` before its rows are returned), by `merge_requests/people.rs` `search_reply`/`change_reply` (the people found, or everyone in GitLab's answered lists, before the reply is returned) and by `merge_requests/discussion_thread.rs` `thread_reply` (the comments' and editors' authors, after its pages and uploads, before the reply is returned), and by `Pictures::offer_uploads` (upload keys), called by `offer_described` (from `description_reply`, `thread_reply` and `preview_reply`, after the pages, before the reply is returned) and by `discussions_reply` (the first comments' uploads, after its pages and pictures, before its rows are returned); `fetched` (address → running \| done, failures too) and `running` (≤ `PICTURE_FETCHES` 4) only by `picture_answer` through `turn`/`done`; never locked with another `Mutex` nor across a glab run                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | the window can load only a picture or upload this window was offered, each fetched once per run, at most 4 glab runs at once (plan §2 #152, #169, #173, #180, #193, RK53)                                                                                                                                                                                                                                                                                                                                                            |
| the run's job logs                                                                                                                                                                                                                  | Rust `MergeRequestState.job_logs: JobLogs` (`src-tauri/src/merge_requests/job_logs.rs`): `Mutex<BTreeMap<WebPage, JobLog>>`, written only by `job_log_reply` after `yamt_merge_requests::read_job_log` answers `Log` (a failure is never kept); read by `job_log_reply` before any glab run; never locked while glab runs nor with `pages`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | a log is read from GitLab once per run; a failed read asks again on the next Shift (plan §2 #158, #161)                                                                                                                                                                                                                                                                                                                                                                                                                              |
| glab's login and project for the window's repository                                                                                                                                                                                | Rust `yamt-merge-requests` `project.rs` `Remembered` (`Mutex<Option<Project>>`) inside the `GitLabRepository` of `MergeRequestState.gitlab`, read and written only by `project.rs`: set by `logged_in_project` when `glab auth status` and `projects/:fullpath` found the project (the lock held while asking, a refusal never kept), cleared by `forget_project` (the `ask_gitlab_again` command) and by `logged_out_after` when an action's failure words say the login or the project is gone (`lost`); never locked with another `Mutex`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | asked once per run until GitLab says it is gone or a refresh button is pressed; a 403 keeps it (plan §2 #187, RK75)                                                                                                                                                                                                                                                                                                                                                                                                                  |
| the project, the rows, `me`, the load, the openings, the row actions, the local merge, the page problem                                                                                                                             | one `MergeRequests` slice per window (`ui/mergeRequests.ts` `createMergeRequests`), built by `compareStore.ts` / `rangeStore.ts` through `ui/mergeRequestsStore.ts` `windowMergeRequests` and read only through `useMergeRequests()`: `project` (`ProjectState` = `looking` until the first answer \| `GitLabProject`) written only by `findProject` (at start-up; `repository` computed from it, shared by the filters and the due dates); `rows`/`me` only by a load's pages (`ui/mergeRequestsList.ts` `loadList`: a load with no rows shown streams them; a refresh over shown rows buffers them and swaps at its end) and `rows`' readiness also by its `checked` results (`rechecked`), only for the load whose rows are shown (`shown`: set at a first load's start and at a refresh's swap, cleared when a first load fails; a buffering refresh writes its buffer; other results are dropped; `close()` changes nothing); a row's `assignees`/`reviewers`/`openDiscussions` also by `withRow`, the one row patcher after the list (a `requested` re-request reply's reviewers, a `changed` or `unchanged` people reply's two lists, and the discussion queue's `counted` — a reload's answered count or the rest when a box closes over resolved marks: `rows` and, while a refresh buffers, the buffer of `running` — the load in flight, written only by `loadList`); `listing` (`ListLoad` = notLoaded \| loading{first} \| done{end, at}) only by `loadList(state, askAgain?)` (first opening, an opening 30 s after the last load, and Refresh and its Retry through `ui/mergeRequestsRefresh.ts`: `listing` turns `loading` at the press, then GitLab is asked for the login and the project again through `askGitLabAgain` — a failed ask logged, the list loaded anyway — then the list; a press while loading asks nothing); `listedAt` (when the list now on screen finished loading: the header's age) only by `mergeRequestsList.ts` `ended`, on an end without a failure text (the end that swaps the rows in), null until then; a refresh in flight, a thrown call and a failure end keep it (plan §2 #167); `failure` derived from the last end through `listFailureText`; `openings` (`Opening` = fetching, per iid) only by `openChanges` (`ui/mergeRequestsPages.ts` `pagesOf`; a refusal goes to the toasts); `actions` (`RowActing` = running, per iid) only by `resolve`/`continueMerge`, which hand each reply to `replied` (the toasts), and `localMerge` (`LocalMerge`, `free` at first) only by `checkLocalMerge` (at `show()`, on the window's focus while the page shows, after every resolve or continue reply; a failed read keeps the last value), all three in `ui/mergeRequestActions.ts` `createRowActions`, built with the toasts by `mergeRequests.ts` `repliesOf` and held by the slice, whose `setRow`/`claimRow` are the one per-row write and busy guard of `actions`, `openings`, the re-request asks and the people asks; `pageProblem` only by `openPage` and `dismissPageProblem`; `screen` `mergeRequests` only by `show` (also at start through `openAtStart`), `files` by `close`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | one list and one filter state for every mounted header button and the page (#128); whether a merge is in progress is Rust's record (`yamt-local-merge`), the slice holds only the last answer (#143); a row shows only the people GitLab answered (#169, RK64); a row's count is GitLab's from the list until a reload or a box close sets it (#183, RK72); a refresh shows loading at the press; a load no button started reuses the remembered project (#187, RK75)                                                                |
| the remembered filters, review mode included                                                                                                                                                                                        | `ui/mergeRequestFilters.ts` `createRememberedFilters(repository, reviewable)`, created by `ui/mergeRequestsShown.ts` `shownOf` (`reviewable`: the slice's `discussionDetails()` is `"full"`) and held by the slice: `filters` read per repository, written only by its `set` (`filterActions`' `click(filter, value, shift)`, `setDraft`, `clear`, `clearAll`, `review(who)` = core `withReview(filters, who)`: only `review` changes, every other filter kept, and the gate's watch); `filters.review` (`ReviewFor` me \| user, or null) reads null while `!reviewable()`, and `reviewable` turning false with a stored review writes the entry once without it, every other filter kept (RK62); localStorage `yamt.mergeRequests.filters` = `{ [repository]: StoredFilters }` (an excluded value's word prefixed `not:`; a fifth key `review`, `"me"` or `"user:<username>"`, present only while review mode is on), an entry back at no filter removed, other repositories' kept                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | survives a restart per repository; two windows: the last write wins; an older yamt reads the four other keys and drops `review` at its next write (#134, #155, #165, #209)                                                                                                                                                                                                                                                                                                                                                           |
| the search text                                                                                                                                                                                                                     | the slice's `search` (`ui/mergeRequests.ts`, exposed through `ui/mergeRequestsSearch.ts` `searchOf`), written only by `setSearch` (`MergeRequestSearch.vue`'s input, Escape and ×, through the View), `clearAll` (Clear filters, after the filters' own `clearAll`, given as `clearFilters`) and `show` (empties it); kept across Refresh; never stored                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | empty on each visit and after Clear filters (#2150, #207)                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| the merge-request window's toasts (a row's Resolve/Continue reply, a refused open)                                                                                                                                                  | `ui/mergeRequestToasts.ts` `createToasts(rows)`, created by `mergeRequests.ts` `repliesOf` and held by the slice: `toasts` (`Toast { id, iid, title, text, refused }[]`, newest last, a `shallowRef`) written only by `show` — called by the row actions' `replied` (`rowReplyText`) and by `openChanges` on a refusal (`openReplyText`); that merge request's earlier toast dropped, at most `MOST_TOASTS` 4, a success closed after `SUCCESS_SHOWN_MS` 2 s, a refusal after `REFUSAL_SHOWN_MS` 5 s — and `dismiss` (× in `MergeRequestToasts.vue` through the slice's `dismissToast`, or its timer); the private `timers` cleared on dismiss, replace and drop                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | one toast per merge request; a refusal stays until closed; never stored (#207)                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| the due dates                                                                                                                                                                                                                       | `ui/mergeRequestDueDates.ts` `createDueDates(repository)`, held by the slice: `dates` read per repository, written only by `set` (the slice's `setDueDate`) and `keepOnly` (a load that ended `loaded`, not `cut`, drops the dates of merge requests it no longer lists); localStorage `yamt.mergeRequests.dueDates` = `{ [repository]: { [iid]: "YYYY-MM-DD" } }` through `storedRecord`, an empty entry removed                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | local to this machine, per repository and merge request (#156)                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| the due-date box: open, the typed draft, the refused text, the calendar's focused day                                                                                                                                               | `MergeRequestDueDate.vue`'s own `open` (toggled by the opener, closed by Escape, a save, a click or a scroll outside), `draft` (the text field's `v-model`, set to the shown date at each opening, so a refused Enter keeps what was typed) and `refused` (Enter on a draft `typedDay` refuses; cleared by typing or opening); `MergeRequestCalendar.vue`'s `focused` day (the chosen day, else today, at mount), written only by its keys (core `movedDay`) and chevrons; the shown month is `monthOf(focused)`, never stored apart                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | the open box only                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| whether Shift is held, and the count of Shift taps (a filter list's `circle-minus` icons; the range boxes' Queue button; the range tree's folder sums; the CI box's log; the discussions box's thread; the person view's expansion) | `useShiftHeld.ts`'s one `ShiftState` per window (`up \| held { alone }`, both with `taps`) and one focus source (vueuse `useActiveElement`, the focused element), each through `createSharedComposable`, shared by every `MergeRequestFilter` (`useShiftHeld(root)`), `RangeThreadBox` (`useShiftHeld(field)`, its textarea), `RangeMessage` (`useShiftHeld(root)`, its row; `queueButton`, #198) and `RangeApp` (`useShiftHeld()`: the folder slot's `RangeCounts`, `invisible` while up, #200) and every `CiStatusBox`, every `MergeRequestDiscussions` and `MergeRequestPersonView` through `useShiftTaps()`: a `shallowRef` written only by `useKeyHold`'s listeners in `ui/keyHold.ts` through the pure `shiftAfter` — held at Shift's keydown, up at Shift's keyup (by key name), counting a tap only when no other key and no pointer press came between; up without a tap on window blur, the page hidden or a pointer event without `shiftKey`; pointer listeners exist only while held; each `useShiftHeld(within?)` is its user's own `computed`: held and either no text field (`isTextField`) focused, the focused one out of the page, or it inside `within` (#202); never stored                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | the WebKitGTK/X11 release reports Shift still set, so only the key name tells; Shift+Tab, Shift+click or a capital is no tap (RK59)                                                                                                                                                                                                                                                                                                                                                                                                  |
| the re-request asks                                                                                                                                                                                                                 | `ui/mergeRequestRerequests.ts` `createRerequests`, held by the slice: `rerequests` (`RerequestAsk` running \| refused, per iid and username) written only by `rerequestReview` through `setRow` (a press while that ask runs sends nothing; `requested` clears it and hands the reviewers to the slice's `replaced`, `withRow`) and `dismissRerequestRefusals` (the people box closed: refusals dropped, running asks kept)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | a refusal stays under its reviewer until the box closes (#153, #157)                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| the people box's search and the mention list's search                                                                                                                                                                               | `ui/mergeRequestPeople.ts` `createPeopleSearch(source)` → `PeopleSearcher { state, search, end }`, two instances per slice: `peopleSearch` (spread in through `createPeopleChanges`) and `mentionSearch` (`createMergeRequests`); each `state` (`PeopleSearch` empty \| searching { text, people } \| found \| refused \| failed, a `shallowRef`) written only by its own `search` ("" after core `searchedText` → empty at once; the same text while `searching` or `found` → nothing; else `searching` with the last answer's people, asked `SEARCH_PAUSE_MS` 250 after the last call; an answer written only when no later call came) and `end` (empty, an answer in flight dropped); `peopleSearch` is called by `MergeRequestPeopleSearch.vue` and `MergeRequestPeople.vue`, `mentionSearch` only by `useMentions`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | GitLab's own pause; a slow answer never replaces a newer search; neither instance writes the other's state (#169, #191, RK65)                                                                                                                                                                                                                                                                                                                                                                                                        |
| the people changes per merge request                                                                                                                                                                                                | `ui/mergeRequestPeople.ts` `createPeopleChanges`: `peopleAsks` (`RowPeopleAsks { queue, notDone }` per iid, a `shallowRef`, an empty entry removed) written only through `setRow` by `changePeople` (an equal change queued sends nothing; else appended, that person's `notDone` dropped), the private `answer` (the answered change leaves `queue`; `unchanged`, `refused` or a failure joins `notDone`; a `changed` or `unchanged` reply's lists go to `withRow`) and `peopleBoxClosed` (`notDone` dropped, the queue kept); the private `lastTurns` chains each iid's changes so one runs at a time                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | one write per change against GitLab's list at that moment, in the order made; a change not made says so until the box closes (#169, RK64)                                                                                                                                                                                                                                                                                                                                                                                            |
| the rows whose people box is open                                                                                                                                                                                                   | `ui/mergeRequestPeople.ts` `createPeopleChanges`: `openPeopleBoxes` (`ReadonlySet<MergeRequestIid>`) written only by `peopleBoxOpened`/`peopleBoxClosed`, which `MergeRequestPeople.vue` calls when its hover box opens and when it closes or unmounts open; read by `shownOf`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | a row stays shown while its box is open, even when a change takes it out of the filters or the search (request rule 9, #170)                                                                                                                                                                                                                                                                                                                                                                                                         |
| the rows whose discussions box is open                                                                                                                                                                                              | `ui/mergeRequestsShown.ts` `shownOf`: `discussionBoxes` (`ReadonlySet<MergeRequestIid>`, a `shallowRef`) written only by `boxesOf`'s `discussionsBoxOpened`/`discussionsBoxClosed` on `Shown`, which `MergeRequestDiscussions.vue` calls when its hover box opens and when it closes or unmounts open; read by `heldOf`; a box whose row can no longer render (`boxed` turns false) closes, so `discussionsBoxClosed` releases the row                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | a row stays shown and keeps its place while its discussions box is open (request rule 9, #189); one row may have its people and its discussions box open at once, so each box kind has its own set                                                                                                                                                                                                                                                                                                                                   |
| the people box's add field: which group, the text, the highlight                                                                                                                                                                    | `MergeRequestPeople.vue`'s own `adding` (`PeopleGroup \| null`, one field per box: toggled by the add buttons, cleared by the field's Escape and the box's close); `MergeRequestPeopleSearch.vue`'s own `text` (cleared after an answered add only when unchanged since the pick) and `highlight` (`steppedHighlight` on arrows, `keptHighlight` when the lines change)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | the open box only (#170)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| a field's mention list: the open `@` word, its dismissal, the composing flag, the highlight, the anchor                                                                                                                             | each `useMentions(field, known)` call (`ui/mergeRequestMentions.ts`, one per field: `MergeRequestReplyField.vue` and the Post box of `RangeMessageEditor.vue`) owns its own: `mention` (`MentionState { word, dismissed, composing }`) written only by `dispatch` through the pure `mergeRequestMentionLines.ts` `mentionStep` (a field read on `input`, `click`, `keyup`, `focus` a task later and `compositionstart`/`compositionend`; Escape; `blur`; `close()`); `highlight` by the arrow keys (`wrappedIndex`) and the list's watch (`highlightAfter`, 0 when the list opens or closes); `anchor` (`MentionAnchor { caret, field, room }`) by `measure` after `nextTick` and on the field's `scroll`; `list` a `computed` over the word, `known` and `mentionSearch.state`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | one per field, never stored; Escape's dismissal holds until the caret leaves the word, a close's only while the field shows the text it closed on; one search per open word (#191, #192, RK73, RK76)                                                                                                                                                                                                                                                                                                                                 |
| the shown job log (the window's one log box)                                                                                                                                                                                        | `ui/mergeRequestJobLogs.ts` `createJobLogs`, spread into the slice: `jobLog` (`ShownJobLog { job: { name, page }, load: loading \| shown { view, cut } \| refused { reply } \| failed { cause } } \| null`, a `shallowRef`) written only by `showJobLog` (the same page while loading or shown changes nothing; else a new `loading` entry, and the reply written only into the entry it was asked for, the view parsed once by `mergeRequests/` `jobLogView`) and `closeJobLog` (null); `CiStatusBox.vue` calls both                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | one log box per window; a late reply for another job is dropped (plan §2 #160)                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| the shown description (the window's one description panel)                                                                                                                                                                          | `ui/mergeRequestDescriptions.ts` `createDescriptions`, spread into the slice: `description` (`ShownDescription { row: { iid, title }, load: loading \| shown { description } \| refused { reply } \| failed { cause } } \| null`, a `shallowRef`) written only by `toggleDescription` (the open row's button closes it; any other row a new `loading` entry, asked afresh), `retryDescription` (a new `loading` entry for the open row; nothing when none is open) and `closeDescription` (null); a reply written only into the entry it was asked for; a list load or refresh never writes it; `MergeRequestRow.vue` (the info button), `MergeRequestDescription.vue` (close, Retry) and `MergeRequestsView.vue` (close at unmount) call them                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | one panel per window; a late reply for a closed or replaced panel is dropped; a refresh leaves an open panel as loaded, its title as opened (plan §2 #171, #174, RK67)                                                                                                                                                                                                                                                                                                                                                               |
| the remembered job-log search texts                                                                                                                                                                                                 | `ui/mergeRequestJobLogs.ts` `createJobLogs` through `storedRecord`: localStorage `yamt.mergeRequests.jobSearches` = `{ [jobName]: text }`, no repository key, read by `jobSearch`, written only by `setJobSearch` (`CiStatusJobLog.vue`'s field; "" removes the name)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | a job's text per name, in every repository (plan §2 #160, request rule 7)                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| each row's open discussions, their resolved marks and reloads, the queue of rows to ask, the call in flight                                                                                                                         | `ui/mergeRequestDiscussions.ts` `createDiscussions`, held by the slice as `discussionQueue` and exposed to the window only through `discussionsOf` (`discussions`, `discussionDetails`, `reloads`, `askDiscussions`, `threadRead`, `boxClosed`) and to the person view through `createPersonView`'s deps (`wantRows`, `retryRows`, `reloadRows`, `viewLeft`, `boxClosed`); the queue's `reloadDiscussions(iid, askFirst?)` is called only by the slice's `refreshDiscussions` (`ui/mergeRequestsRefresh.ts`, the box's reload button with discussions not "off": `askFirst` asks GitLab for the login and the project again, then re-reads the shown thread of that iid; with "off" the queue is not called: that iid's shown thread turns refreshing at the press, GitLab is asked again, then the thread is read once, and a press while it `isBeingRead` asks nothing) and by a successful submit (no `askFirst`): `discussions` (`ReadonlyMap<MergeRequestIid, DiscussionLoad>`, `DiscussionLoad` = loading \| read { discussions, resolved: `ReadonlySet<DiscussionId>` — the marks — } \| refused { answer } \| failed { cause }, a `shallowRef`), `reloads` (`ReadonlyMap<MergeRequestIid, Reload>`, `Reload` = running \| a `DiscussionFailure`, a `shallowRef`) and the private `Queue`'s `queued`, `unhovered`, `running` and `generation` (`ui/mergeRequestDiscussionQueue.ts`, imported only by `mergeRequestDiscussions.ts`) written only by that file's functions: `listed` (from the slice's `received`: with "full", each row with `openDiscussions > 0` and no entry queued), `replaced` (through the slice's one `ListState.rowsReplaced(rows)`, which `ui/mergeRequestsList.ts` calls at a refresh's swap with the new rows, and with none when a first load fails: generation raised, every entry, reload, the queue and `unhovered` dropped, then `listed`; the same reset re-reads every shown thread, re-holds the person view and reads the activity again), `askDiscussions` (with "lazy", the row first unless it has an entry; a row in `unhovered` taken out of it instead), `reloadDiscussions` (not while that row's reload runs, and for a press not while its entry is `loading`; with "off" only a row with an entry: a row without an entry gets `loading`, a loaded entry stays as it is and its reload is `running`, both at once; the row first in the queue — after a press's `askFirst` answered, and only while the generation is the one it started in), the person view's `wantRows(iids)` (whatever the setting, each iid without an entry `loading` and queued last), `retryRows(iids)` (a refused or failed entry or reload marked and sent first), `reloadRows(iids, askFirst)` (every iid not reloading marked at once — a read entry's reload `running`, no entry or a failed one `loading` —, then all first in the given order once `askFirst` is answered, only in the generation it started in) and `viewLeft()` (not under "full": every queued `loading` entry not in the running call and not reloading, and every `loading` entry a pending ask holds, dropped; the running call's other iids into `unhovered`; read entries stay), the mode's watch (`full` lists the missing rows; `lazy` drops the unsent asks but running reloads and keeps the running call's other iids in `unhovered`, each dropped at settle unless hovered or wanted since or answered; `off` drops everything and raises the generation) and `settle` (a call's answer, only for the current generation: each answered row's entry, every asked row `failed` on a source failure; a row with a running reload takes only a `read` answer — its `reloads` entry dropped and its count handed to `counted` — and otherwise keeps its entry with the failure in `reloads`; answered rows leave the queue); `mergeRequestDiscussionRows.ts` `threadRead(iid, discussion, resolved)` (a thread's answer: a `read` entry holding that id gets the thread's discussion in its place and its mark added or removed) and `boxClosed(iid)` (the box closed or the person view left: the marked discussions leave the entry, the marks are emptied and `counted` gets the rest). One call at a time with every queued iid; the next sent until the queue is empty. The box asks through `useRowDiscussions(discussions, iid, open)`, which returns `ui/mergeRequestActions.ts` `useAskedRow` (asks whenever the box opens or loses its entry while open); the mode comes from the window's `settings.discussionDetails` (`mergeRequestsStore.ts`) | one load path for every setting and for the box and the person view; never an ask with "off" but the open person view's, nor an answer kept across a swap or "off"; nothing asked after Back from the view under "lazy" or "off"; a reload keeps the rows until its answer; a resolved row stays marked until its box closes or the view is left; the reload button shows its row (with "off" its shown thread) reloading at the press and asks GitLab again once per press (plan §2 #162, #164, #183, #187, #193, RK61, RK72, RK75) |
| the shown threads (the box's panel's and each expanded person-view entry's), their sends and previews, the expanded entries, the write under way, the reply texts                                                                   | `ui/mergeRequestThread.ts` `createThreads` over `ui/mergeRequestThreadRecords.ts` `State`, spread into the slice (`discussingOf`): `threads` (`ReadonlyMap<DiscussionId, Thread>`, `Thread { shown: { iid, discussion }, load: ThreadLoad loading \| read { thread, refreshing } \| refused { reply } \| failed { cause }, sending: Sending idle \| sending { what } \| failed { what, failure }, preview: Preview }`, a `shallowRef`; a record exists exactly while `panel` or `expanded` names it), `panel` (the box's panel's `DiscussionId` or null; the slice's `thread` is a `computed` of `threads` at it) and `expanded` (`ReadonlySet<DiscussionId>`, the person view's expanded entries in expanding order) written only by `showThread(iid, discussion)` (the panel's one already: nothing; a record an expanded entry holds is shared; else `loading` and read afresh; the panel's previous record dropped unless an entry shows it), `closeThread`, `expandThread(iid, discussion)`/`collapseThread(discussion)` (the same for an entry, through the person view's `expandEntry`/`collapseEntry`/`leavePersonView`), `retryThread(discussion)`, the private `read`/`reread` (a read's answer reaches its record only while its token is that discussion's latest; a `read` answer always goes to the queue's `threadRead`), the writes `sendReply(discussion, kind)`, `setResolved(discussion, resolve)`, `submitReview(discussion)` (one at a time in the window — `writing`, the `WriteKind` under way or null, set and cleared only by the private `write`; `isWritable(thread, writing)` the one rule both hosts read —, never while the thread is not `read` or is refreshing; after any answer but GitLab's refusal the thread is read again; a successful submit also the queue's `reloadDiscussions`, which does not ask GitLab again), `showPreview`/`showWrite` and the slice's `refreshed(iid, asked?)` (every shown thread of `iid`, or of all for null: the discussions box's reload button, after its ask — with discussions "off" refreshing at the press and the given `asked` awaited before the read —, the person view's reload, or a list swap); `replyTexts` (`ReadonlyMap<DiscussionId, string>`, an absent key the empty text) written only by `setReplyText` (the field, in either host; "" deletes the key, and that thread's preview returns to `writing`) and a `sent` reply or draft whose text is still the one sent (cleared); the preview: `ui/mergeRequestPreview.ts` `previewHere` (a blank text `empty`, else `localPreview`'s blocks as a `read` at once, no call, no `loading`; one `mergeRequests.preview_local { iid, blocks }` line), else `readPreview`, the preview's one GitLab call (`loading`, then its answer only while that text is still shown)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | one record per shown discussion, shared by the panel and an entry; an answer lands only in its own discussion's record, a collapsed entry's late answer is dropped, an expansion never changes the panel; one write at a time in the window; a text kept per discussion for the window's life and sent at most once per press; a write retried only after the thread was read again; a text yamt draws as GitLab would never waits for GitLab (plan §2 #183, #186, #193, RK33, RK72, RK74, RK78)                                     |
| the person view: the shown person, the held entries, the order                                                                                                                                                                      | `ui/mergeRequestPersonView.ts` `createPersonView`, spread into the slice through `viewsOf` (its `rowsReplaced` and the activity's combined into the slice's `viewReplaced`, set once by `createMergeRequests`): the private `Open { person: Viewer, held: ReadonlySet<DiscussionId>, order } \| null` (a `shallowRef`) written only by `openPersonView` (the slice's `viewer`, nothing held, a new `order`), `pickPerson` (the picked person, `held` = the expanded entries, a new `order`), `expandEntry` (the discussion joins `held`), `refreshPersonView` and `rowsReplaced` (`held` = the expanded entries, `order` kept) and `leavePersonView` (null, after every expanded entry collapses, `boxClosed` for each row and the queue's `viewLeft`; the slice's `close` calls it first); `personView` (`PersonViewShown { person, entries, loading, failures, people, counts, reloading }`) a `computed` over it, the shown rows and the queue's `discussions`/`reloads`: core `personEntries` sorted afresh when `order` changed, else core `keptInPlace` over its own previous value keeps every held entry at its index; a watch asks the queue's `wantRows` for every shown row with open discussions and no entry while it is open; `MergeRequestPersonView.vue`'s `pointed`/`focused` entry and `MergeRequestsView.vue`'s kept list `scrollTop` are those components' own                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | the person's turn first and newest first, by the core's one group rule; an entry being read never moves under the pointer: an expanded one keeps its place through a reload or a list refresh, only a person pick re-sorts everything; every row asked whatever the setting while the view is open (request C1–C4, F1; plan §2 #193, #194, RK61, RK77)                                                                                                                                                                               |
| each row's links, the asks not sent yet, the call in flight                                                                                                                                                                         | `ui/mergeRequestLinks.ts` `createLinks`, held by the slice as `linkQueue` and exposed only through `linksOf` (`links`, `askLinks`): `links` (`ReadonlyMap<MergeRequestIid, LinksLoad>`, `LinksLoad` = loading \| read { links } \| refused { reply } \| failed { cause }, a `shallowRef`) and the private `queued` (newest first), `running` and `generation` written only by the queue's own functions: `askLinks` (nothing while the entry is loading or read; else `loading`, the iid put first), `send` (one `readLinks` at a time, the newest ask first; its answer written only for the generation it was sent in; one `mergeRequests.links_read` line: iid, kind, counts, hidden, ms, never text or an address) and `dropped` (through the slice's `ListState.rowsReplaced`, at a refresh's swap and when a first load fails: generation raised, every entry and queued ask dropped; a call in flight runs out and the next waits for it). The box asks through `useRowLinks(links, iid, open)`, which returns `useAskedRow`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | a row is asked only when its box opens (never with the list), one glab ask at a time, no answer kept across a swap, a failure asked again at the next open or Retry (plan §2 #177, RK70)                                                                                                                                                                                                                                                                                                                                             |
| what the shown list is (filtered and searched rows, dated first or in the review order, choices, summary, viewer, sort state)                                                                                                       | `computed` in `ui/mergeRequestsShown.ts` `shownOf` (spread into the slice) from `rows`, `filters`, `me`, `search`, the held rows (`heldOf`: `openPeopleBoxes`, `discussionBoxes`, `panelRow`), the due dates and, in review mode, `discussions`, through `frontend/src/mergeRequests/` (`filtered`, `searched`, plus every held row, in list order; with no `filters.review` `datedFirst` — `byDueDate` by `dueOf` —, else `reviewOrdered(rows, viewer.username, dueOf, details)` over each row's `unmarkedOf` discussions; then `keptInPlace(previous, next, held, row => row.iid)`: a held row keeps its index in the computed's previous value; `choicesOf` — `personChoices`/`labelChoices`, by count, over every loaded row, never the search, and `reviewChoices`, the picker's —, `summaryText`); `viewer` = `viewerOf(filters.review, me, rows)`; `reviewSort` (`ReviewSort` sorted { loading } \| failed { iid, failure }, null without review mode); never stored                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | derived, nothing to keep; rows move at each discussions answer (#165, #189); an open people box, discussions box or thread panel keeps its row shown and in place (#170, #189)                                                                                                                                                                                                                                                                                                                                                       |
| the page's tooltip                                                                                                                                                                                                                  | `ui/tooltip.ts`, one singleton per window: the tip element, its `phase` (waiting \| shown) and `closedAt`, written only by the `vTooltip` directive's own handlers; each bound element's text in a `WeakMap`; never in Vue                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | one tip at a time, the warm 300 ms across elements (#154)                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| one person's activity: the chosen person and range                                                                                                                                                                                  | `ui/mergeRequestActivity.ts` `createActivity` (created by `activityOf` in `mergeRequests.ts` `viewsOf`, spread into the slice) through `storedRecord`: localStorage `yamt.mergeRequests.activity` = `{ [repository]: { person: "me" \| "user:<username>", name?, range: "1w"…"4w" \| "1m"…"3m" \| "<n>d" } }` (core `storedActivity`/`activityFrom`: an unreadable entry reads as Off; absent while Off), written only by `pickActivityPerson` (Off → on with `FIRST_RANGE` 1 week; on → the person changes, the range stays; `name` kept so the tooltip names the person before a row lists them), `pickActivityRange` (nothing while Off) and `turnActivityOff` (the entry removed); `choice` a `computed` of the record at `repository`, `viewer` core `activityViewer(choice, me)`; Clear filters never touches it; `MergeRequestActivityMenu.vue`'s days field text (`typed`, 10 or the chosen days at each opening) is that component's own | one choice per repository, remembered across reloads and never ended by Clear filters (plan §2 #212, RK85)                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| one person's activity: each shown row's entries for that person, the call in flight, the generation                                                                                                                                | the private `ActivityQueue` of `ui/mergeRequestActivityQueue.ts` (`createActivityQueue`, held by `createActivity` only): `cache` (`Cache { generation, username, loads: ReadonlyMap<MergeRequestIid, ActivityLoad> }`, `ActivityLoad` read { entries } \| refused { answer } \| failed { cause }, a row in flight has none; a `shallowRef` replaced whole) written only by `emptied(queue, username)` (generation + 1, no loads: `turnActivityOff`, `send` at a person change, `refreshed` — the slice's `viewReplaced`, a list refresh) and `send` (its watch on the username, the shown rows and the cache: one `readActivity` at a time with up to 10 shown rows without a load, in shown order, until none is left; an answer written only for the generation it was sent in; a row the answer left out stays without a load and is asked next; a failed call fails each sent row until a refresh, a person change or Off; one `mergeRequests.activity_read { asked, answered, failed, ms }` line); `running` only by `send`; `loadsOf` hides another person's loads at once; `activity` (`ActivityShown { person, range, line, status }` or null while Off), `activityPeople` (core `personLines` over the shown rows and the discussions' writers, `discussionWriters`) and `activityEntries` (each read shown row's entries, "opened" from the row when its author is the person) are `computed`s over it; the window filters them with core `timeline(entries, now, range)`; never stored | only shown rows asked, each once per person and list; a filter or search change asks only rows never read, a range change nothing; a late answer for another person, an older list or an Off never shown (plan §2 #212, RK85)                                                                                                                                                                                                                                                                                                                                                          |
| which filter list, the review-mode picker, the activity picker or the person picker is open, and whether focus moved into it                                                                                                       | the View's one `useHoverMenu<ListFilter \| "review" \| "activity">` and `MergeRequestPersonPicker.vue`'s own `useHoverMenu<"person">` (`ui/useHoverMenu.ts` over `useDropdownMenu`'s `opened` = `{ which, focus: kept \| moved }`): hovering opens with focus kept, a click on the opener pins it (moved), leaving closes after 300 ms through `dismiss`, a pick closes the picker (the activity picker stays open); each menu's narrowing text is `MergeRequestMenu.vue`'s own `typed`, emptied at each opening                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | one filter-row list open by construction (#155, #165, #194, #212)                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |

The window's storage is read and written in one way, `storedValue(key, fallback, { read, write }, warnEvent)`
(`ui/windowStorage.ts`): synchronous writes, defaults never written, failures logged under the caller's event. A
per-key record (pins per repository root, merge-request filters, due dates and the activity choice per repository) goes through `storedRecord(key,
warnEvent)` on top of it: `entryAt(at)`, `set(at, entry)`, `remove(at)`, an unreadable record read as empty.

Rule: **Vue state never holds an `EditorView`, a position, or document text.** The text to write passes through
once, from `snapshot().fileText()` or `asShown()` to `source.saveFile`/`finishFile` (`ui/saving.ts`), and the written
snapshot then marks its own saved point (`markSaved`).

### 5.2 `editor/` — public surface is one class

```ts
export class MergeController {
  constructor(data: FileMergeData, hosts: MergeHosts, options: MergeOptions); // left, center, right + strips: [SVGSVGElement, SVGSVGElement]; MergeOptions = { readOnly (plan §2 #47), preferences, collapsed (plan §2 #68), minimap (the Result's minimap shown at build, plan §2 #81), servers: LanguageServers | null (plan §2 #70) }
  setPreferences(preferences: Preferences): void; // Preferences = { theme, keys: KeyBindings }: reconfigures the theme compartment (dark flag from `themeKind`, the `themeName` facet the minimap redraws on) and the side, find and middle keymaps in all three panes (plan §2 #57, #102)
  setCollapsed(on: boolean): void; // the collapse toggle: off shows every hidden line, on hides every run back to its start; keeps the middle's top line, re-aligns the sides at once; not in history (plan §2 #68)
  goTo(target: MergeGoTo): void; // { pane, match: { line, from, to } | null }: find's selectMatch (a centred scrollIntoView, #82) then focus; a stale match is clamped; the selection's own fold reveal shows a collapsed stretch; with a match, the go-to's pane then leads the scroll sync (`Frame.realign(pane)`), so the other panes' height-keeping scrolls after a reveal never pull it back (#1745); `match: null` only focuses (plan §2 #127)
  lineUp(): ResultLineUp; // the Result's text and each change's live Result lines with the sides' fixed lines, sorted and disjoint (internal/lineUp.ts)
  onResultChange(listener: (() => void) | null): void; // after each Result transaction that changed its text (own update listener)
  showMinimap(shown: boolean): void; // the Result's minimap while Alt is held: shown paints in the next frame, hidden takes it out of layout and drops its tiles (plan §2 #81)
  applyAllNonConflicting(side: Side): void; // one undo step
  undo(): boolean;
  redo(): boolean;
  historyKey(event: KeyboardEvent): boolean; // the bound Undo/Redo keys (default Ctrl/Cmd+Z, Ctrl/Cmd+Shift+Z, Ctrl/Cmd+Y) from anywhere in the shown file's window, unless already handled (the middle's own keymap) or typed in a text field (plan §2 #54, #57)
  moveToChange(direction: Direction): void; // the toolbar arrows: Up/Down on the side that has the keyboard, else the left side takes it first (plan §2 #56)
  snapshot(): ResultSnapshot; // { asShown(), fileText() (what Save writes: git's markers for waiting conflicts, #69), unsaved, markSaved("asShown" | "fileText") } — state.sliceDoc()/state.lineBreak, NEVER doc.toString()
  onUnsavedChange(listener: (unsaved: boolean) => void): void; // the dot (#65)
  format(): Promise<FormatOutcome>; // the formatter's answer as paired line edits, one `yamt.format` undo step; never touches a change that still waits or its edge lines (#70/#71); never rejects
  problems(): ProblemCounts; // { errors, warnings, other } in the Result
  onProblemsChange(listener: (counts: ProblemCounts) => void): void;
  summary(): MergeSummary; // { changes, conflicts, remembered }: still to decide; a remembered conflict (rerere, plan §2 #90) counted apart
  onSummaryChange(listener: (s: MergeSummary) => void): void;
  destroy(): void;
}
```

The compare window's class (plan §2 #96), `editor/compare.ts`, beside it:

```ts
export class CompareController {
  constructor(texts: TabTexts, hosts: CompareHosts, options: CompareOptions, events: CompareEvents); // hosts { left, right, strip }; options { preferences, language: TabLanguage, columnLimit }; events { settled(columns), detected(language | null), refused(column) }
  showComparison(comparison: Comparison): boolean; // false = versions not current, dropped
  setLanguage(language: TabLanguage): void; // both columns
  setPreferences(preferences: Preferences): void;
  formatLanguage(): "JSON" | "XML" | null; // the pick, else Auto's finding; null = Format disabled
  format(): FormatReport; // per column formatted | unchanged | failed { message, line }; one `yamt.format` whole-document replace each
  moveToChange(direction: Direction): void; // the toolbar arrows, no wrap
  historyKey(event: KeyboardEvent): boolean; // undo/redo in the column that has the keyboard
  holdsText(): boolean;
  settleNow(): readonly ColumnText[]; // the unsent columns (close, tab close)
  destroy(): void;
}
```

Two `"center"` panes (own history, keymap, find, theme and language compartments), one strip of bands (`CompareStrip`,
the same `placedBand` rule as the merge strips), the locked scroll through the generalised `ScrollSync<P>`, the colours
from `changeTone` (WebStorm's 2-way rule). Format and Auto are the pure scanners of plan §2 #98.

Per-change apply/ignore is internal: its callers are the icons in the strips (a click or a drag over
several, plan §2 #45; with Ctrl/Cmd both sides of a conflict, #55), Ctrl/Cmd+click and
Ctrl/Cmd+right-click on a side change (#46, #55) and the side-pane keys (#54).

Internals (`editor/internal/`, not importable from `ui/`):

- `pane.ts` — shared extensions (bundled font theme, line numbers, Lezer highlight from `syntax.ts` with the
  language compartment, the theme compartment — CodeMirror's dark flag from `themeKind` and the `themeName` facet,
  plan §2 #102 —, `EditorState.lineSeparator` for CRLF, a highest-precedence selection mark
  so selected text shows over block tints and word marks), `readOnly` + `editable(false)` for
  sides (focusable through `tabindex` so find works), `history()` and Tab / Shift+Tab
  (`indentWithTab`) for center only, with the indent unit guessed from the starting text by
  `indent.ts` (plan §2 #35); the center also gets `readOnly` in the controller's read-only mode
  (plan §2 #47); the find bar in every pane.
- `language.ts` — the file's language from its base name via `@codemirror/language-data` (plan §2 #29).
- `chunkField.ts` — the center `StateField` + effects described above (CM1, CM2, CM8).
- `status.ts`, `apply.ts` — every status rule (a side still open, resolved, append or replace,
  status after apply / ignore, whether a Ctrl/Cmd click also decides the other side:
  `decidesOtherSide`; plan §2 #33, #55) and the steps for apply, ignore and bulk apply, sent one
  dispatch each through `dispatchSteps`: (1) a cursor move to the block (bulk: to the first visible
  line, only if the cursor is off screen), outside history, no scroll — undo returns there; (2) the
  action: each side decision built on the document the previous one produced (`chainedChanges`,
  CM7; a Ctrl/Cmd decision on a conflict adds the opposite decision on the other side while it
  waits, `Reach`), composed into one ChangeSet with the chain's final spans as `placeSpans`; (3) the
  same cursor again as a selection step history records — redo returns there, and typing right
  after an apply starts its own undo step. After a strip action or a Ctrl/Cmd click the middle pane
  takes focus only when no pane has it (a side holding the keyboard keeps it, plan §2 #54), without
  scrolling.
- `decorations.ts`, `side.ts`, `tone.ts`, `sideStatus.ts` — line colours per tone and status; one
  rule per side pane (that side still open) decides which blocks are tinted and feeds the line
  bands, the word marks and the removal bars; the middle pane draws bands only, until both sides
  are handled (plan §2 #31, #33). `tone.ts` `paneTone(chunk, status, pane)` is that one tint rule for
  bands, strips and the minimap's right edge. `sideStatus.ts` `pushStatuses` sends the middle's statuses
  to both sides (`showStatuses`) when one changed.
- `minimap.ts` + `minimapLayout.ts`, `minimapGlyphs.ts`, `minimapPixels.ts`, `minimapRows.ts`, `minimapTiles.ts`,
  `minimapMarks.ts`, `minimapPointer.ts` — the Result's minimap while Alt is held (plan §2 #81). `Minimap`, owned
  by `Frame`, keeps one `.minimap` box (a `<canvas>` and a `.minimap-slider`) in the right pane's `view.dom`
  (outside `scrollDOM`/`contentDOM`, so no pane handler sees its presses), `display: none` while not shown, and
  then does nothing. While shown it paints in `Frame`'s frame after `ScrollSync.sync`: `minimapLayout` (pure,
  VS Code's proportional `MinimapLayout.create`, the find space as top padding; `rowOfTop`/`topOfRow` the one
  row rule, `canvasHeight` the one canvas size) places the slider every frame; the canvas is redrawn only when
  its window, padding rows, size, tiles or edges changed. Code rows come from `MinimapTiles` (128 Result rows
  per detached canvas, dropped by `staleTiles` — document, folds, theme, language, parse growth — and when
  outside the window), each row painted by `minimapPixels.ts` (VS Code's prebaked glyphs from `minimapGlyphs.ts`,
  copied with its MIT notice) in the colours `minimapRows.ts` reads from the syntax tree through `syntax.ts`
  `syntaxColourClasses` (the one code-colour table the pane's highlights are built from: Lezer tags → 39
  `--color-syntax-*` tokens and their font-style variables; `paletteHighlight` sets colours with containers before
  inner tokens, `fontHighlight` font styles with link and url before the containers, so nested Markdown takes the inner
  colour and the container's style; the minimap takes the token latest in the table as the text's CSS does, plan §2
  #102) and from the theme (`readLook`, only when shown or
  after the `themeName` facet changed, two dark themes included); a collapsed run is one row in the wave colour.
  `minimapMarks.ts` gives the edges: the Result's errors over warnings on the left, every change `paneTone(…,
  "center")` still tints on the right, 4 CSS px wide, never under 4 tall; dropped when the rows move or problems
  arrive. `MinimapPointer` takes the presses: `mousedown` prevented and stopped (focus and selection stay), a
  press on a row puts its line in the middle (`centredScrollTop`, VS Code's `'mouse'` reveal), a slider drag
  scrolls by `draggedScrollTop`, a wheel scrolls the Result; each then `ScrollSync.follow("center")`; hiding ends
  a drag.
- `words.ts` — side-pane word marks and removal bars (`RemovalPoint` widgets: zero width, a bright
  bar where the side removed text, carrying that text; `removalAt` reads it back) from `chunk.words`
  (plan §2 #30, #31). `removalTooltip.ts` shows a bar's text on hover (`hoverTooltip`, only while the
  bar itself is hovered, closed when the bar goes; tooltips in `document.body` on every pane), what it
  shows decided by the pure `removalText.ts` (plan §2 #73).
- `geometry.ts` (where each chunk sits in each pane, each run's wave top per pane — `waveRows` — and
  `STRIP_PANES`, the two panes each strip sits between), `gap.ts` (what a strip shows: the bands that
  cross it, the wave joins of runs both its panes fold — `wavePaints` —, each open change's icon row in
  document space, its hover titles — with the Ctrl/⌘+click line while the click also decides the other
  side, plan §2 #55 — and whether a drawn row can be kept, `keepsArrowRow`), `strips.ts` (keeps the
  nodes of what is in the strip — bands, wave joins with a wide transparent hit path, icon rows, one
  keyed scheme `dropMissing` — and moves them per frame), `stripIcons.ts` (builds an icon row) — bands,
  wave joins and the apply/ignore buttons in the two `<svg>` strips (SVG groups at the side pane's
  edge; a CodeMirror gutter on the inner edge missed clicks in WebKit). Icons are Lucide SVG markup
  imported as strings (`~icons/lucide/<name>?raw`), parsed once and cloned per button (plan §2 #34);
  the apply button turns into "add below" while the other side is applied. A button press only starts
  a press; none are drawn in read-only mode (the wave joins are).
- `drag.ts`, `covered.ts` — the press and drag over the icons (plan §2 #45): pointer capture on the
  persistent `<svg>` strips (a button row exists only while it is in the strip and its side is open;
  its position is updated per frame), the changes covered between the press
  and the pointer, highlighted through a side-pane effect outside history; release sends one
  `ChunkAction` with every covered chunk, and Ctrl/Cmd held at release decides both sides of each
  covered conflict (#55), one undo step (CM7).
- `modClick.ts` — what Ctrl/Cmd means with the mouse (`isModHeld`, the key's name for hints) and
  Ctrl/Cmd+click / Ctrl/Cmd+right-click on a waiting change in a side pane, found by the same hit
  test as a plain press (`changeAt`): apply / ignore that side (plan §2 #46, #55); the right-click
  opens no menu.
- `find.ts` — the find bar of each pane on `@codemirror/search` (plan §2 #44): our panel floating over
  the pane's top right (it never resizes the scroller, so scroll sync is untouched), the count
  ("k of N" / "N results" / "No results"), next/previous with wrap; while any pane's bar is open all
  three panes get the bar's height as space above line 1 (`findSpace`), so a match on line 1 shows
  below the bar and the panes stay aligned. Its keys are the bound Find / Find next / Find previous /
  Close find (the Close button's title names the bound key); the box's own Enter / Shift+Enter stay.
  `findMatch.ts` holds the match helpers (count, label, step, select).
- `keys.ts` (`cmKey`: a `Key` from `ipc/keys.ts` → CodeMirror's key string; Shift+letter alone is
  the upper-case name; a macOS-only ⌃ key is not bound on Linux) and `sideKeys.ts` (the side
  keymap from the bound Apply / Ignore / Next / Previous / Left / Right keys): every keymap of the
  three panes sits in a compartment, with the dark flag, and `setPreferences` reconfigures them
  (plan §2 #57). The middle's yamt keymap (Undo, Redo, Indent, Outdent) is `Prec.high` over
  `defaultKeymap`; of `historyKeymap` only the selection undo/redo stays.
- `navigation.ts`, `sideMark.ts`, `sideFocus.ts`, `viewport.ts`, `wheel.ts`, `historyKey.ts` — keyboard
  focus in the side panes (plan §2 #54). `navigation.ts` holds the rules as pure functions over the
  chunk states and rows (step to the next/previous change still waiting on a side, cross to the other
  side, the pick after a decision, the first change on screen, the click hit test, and what follows a
  decision: hand over when it emptied the focused side, otherwise reveal a newly focused change, otherwise
  stay). `sideMark.ts` is each side's `SideMark` field. `sideFocus.ts`
  binds the side keymap (`sideKeys.ts`; defaults Enter/Space apply, Backspace/Delete/x ignore, arrows), the press that
  sets a mark (scrollbar presses excluded; a press `modClick.ts` acts on is skipped by asking its
  `modClickAction`), the focus WebKit gives a side's scroller on a scrollbar press handed back to its
  content, Ctrl/Cmd+wheel over a side and the toolbar arrows (`moveToChange`: both take the keyboard
  for the side first when it lacks it, the arrows choosing the left when no side has it, plan §2 #56),
  and the reveal: only the
  focused side's `scrollTop` is written, with WebStorm's placement from `viewport.ts`
  (`SyncScrollSupport.getTargetOffsets`), nothing when the change is fully visible; the other panes
  follow through the sync. `wheel.ts` turns wheel bursts into steps (the first event of a burst steps
  at once, then one per 90 px — under one 96 px X11 notch). `historyKey.ts` asks `pressesKey`
  (`ipc/keys.ts`, the one "is this press one of these keys" match, shared with the store's file-list
  key, #61) for the bound Undo/Redo keys; `keyOfEvent` falls back to the physical key only when
  the layout gives a single non-Latin letter or combining mark; `ui/MergeView.vue` calls `historyKey`
  from a window `keydown` only while its file is shown and no question is open.
- `scrollSync.ts` — one pure function `targets(anchors, source, y)` using piecewise-linear
  interpolation between chunk anchor pixel positions (`lineBlockAt`), reference point the middle
  of the viewport. Swapping to chunk-anchored hold later = replacing this one function (plan
  decision #12). Re-entrancy: the follower panes written by a sync ignore their echo for one
  frame; a source whose `scrollTop` did not change does not re-sync, unless `follow(pane)` asked the
  next sync to write the others anyway; a followed pane stays the source until that sync, so another pane's scroll
  event in between (a column the toggle shrank fires a clamped one) never leads (`Frame.realign`,
  `CompareFrame.realign`, after the collapse toggle, plan §2 #68, #126; `Frame.realign(pane)` also after a merge
  go-to that selected a match, #1745).
- `foldRuns.ts`, `foldSteps.ts`, `folds.ts`, `foldSelection.ts`, `foldView.ts`, `folding.ts`, `wavePhase.ts`,
  `columnFolds.ts`, `rangeFolds.ts` — collapsed unchanged lines (plan §2 #63, #64, #68), one core for the merge
  window's three panes and the range window's two columns (#126). `foldRuns.ts` is WebStorm's
  `FoldingBuilderBase`: every run outside the changes, per pane, with up to three nested levels keeping 4, 8, 16
  lines next to each change (`Fold<P>`, `FoldLevel<P>` = one range or none per pane key, `displayed`, `waveStartsIn`
  — where a pane draws each run's wave, for both windows), one private
  `runLevels` behind `foldRuns` (`Chunk`s) and `columnRuns` (`ColumnChange`s, branded line spaces kept).
  `foldSteps.ts` is the pure step state generic over the pane key (`FoldSteps` {runs, hiding}: `shown` only ever
  shows, `revealed` applies a selection's reveals in the same transaction, `leaveCollapsed`/`leaveCollapsedAfter`
  the cursor rule of a toggle and of a mirror copy). `folds.ts` holds the merge's middle `foldField` (`FoldState` =
  `FoldSteps<Pane>`, every level mapped; `collapseSpec` turns collapsing off or back on to every run's start), the
  sides' count mirror (`FoldFields`, `pushFolds`, `sideFoldPush`), `revealOnOwner` (a selection on hidden lines in a
  non-owner pane revealed through the owner — the merge's sides through `sideReveals`, the range's right column),
  the delete filter (`waveDeletes`: a delete from a cursor that would remove a hidden character shows the next step
  instead) and `waveStarts` (each pane's displayed wave starts, the one reader the frame uses). `foldSelection.ts` is
  pure: `revealKeep` (which levels a selection strictly inside hidden lines opens) and `leaveHidden`/`leaveAllHidden`
  (IntelliJ's `onFoldProcessingEnd`: a cursor inside lines that get hidden moves to the wave line's start, a
  selection with an end inside is dropped). `foldView.ts` `paneFoldView` draws a run as one inline
  `Decoration.replace` over whole lines — not `block: true`, whose widgets the arrow keys skip — that is also the
  atomic range, and the wave as a line-number gutter marker spanning the visible pane (a CSS mask of one 64-wave
  `waveTile(64)`, positioned and sized by the pane's phase properties); `Folds` wires the merge's fields, views,
  `Folding` and `WavePhases` and runs its toggle (`setCollapsed`: one transaction with a `scrollSnapshot` of the
  middle). `columnFolds.ts` is the range's state: the left column's `ownerSteps` owns runs and counts (no column
  is the "middle"; the left is the base), the right's `mirrorSteps` copies the whole value through the left's
  update listener; `rangeRuns` makes every shown thread's unchanged lines (`diffOrder.ts` `unchangedRuns`, one change
  per stretch between differences, drafts included; overlapping or touching runs joined by `foldRuns.ts` `joinSpans`) a
  change in both columns, so no line of a thread's range that is unchanged is hidden; `hiddenIn` gives a column's
  shown folds, `hiddenLeft` the left column's hidden lines as spans. `rangeFolds.ts` `RangeFolds`
  wires one `Folding` over both columns and the strip, the left → strip → right `ChainPhases`, and `renew` (open,
  on, off: one transaction on the left with its `scrollSnapshot`); `columnWaves` gives the strip's joins through
  `waveStartsIn` and `geometry.ts` `waveTops` (the merge's `waveRows` uses the same). `folding.ts` is the one pointer
  owner over a window's wave hosts (hover, a click shows the next step, presses on a wave keep the keyboard where it
  was; a press on a range wave's gutter cell starts no thread). `wavePhase.ts` pins each pane's wave at the strips'
  `<svg>` edges (WebStorm's start phase: out of a pane on the centre line heading down, into one heading up; the
  merge's middle stretched to k+½ waves): `layoutOf` reads the scrollers' and strips' edges rounded to device
  pixels, `chainEnds` turns a `WaveChain` (a pane, then strip–pane links) into each pane's ends, the private
  `chainPhases` turns ends and scroller edges into phases (`paneEnds`/`panePhases` the merge's `STRIP_PANES` case),
  `ChainPhases` is one `ResizeObserver` on the pane hosts plus a `matchMedia` resolution listener writing two custom
  properties, `WavePhases` its three-pane case. The strips' wave joins are one `WaveLayer` (`strips.ts`, from
  `gap.ts` `joinPaints`) in the merge's `GapStrip` and, given `hovered`, in `CompareStrip`; `CompareFrame` takes an
  optional `waves` part and `realign(source)`; the compare window passes neither.
- `diffOrder.ts`, `threadAnchor.ts`, `threadDrag.ts`, `threadTint.ts`, `threadNumbers.ts`, `threadRows.ts`,
  `threadHosts.ts` — the range window's threads on line ranges (plan §2 #116, #145, #148). `diffOrder.ts` is pure:
  GitLab's one-column order over the differences (an unchanged line once, a change's removed lines, then its added
  ones), one walk whose segments carry their difference; `segmentAt` is the one rule for whether a column line is
  inside a difference and for an unchanged line's partner, which `threadAnchor.ts` (`linePlace`, `anchorAt`) builds
  on; `orderIndex`/`lineAtIndex`, `placeBetween` (the earlier of press and pointer is `start`, the later `end`, which
  keeps the column it was picked in; the same index is the press's one-line place), `shownEnd` (the pointer clamped
  to the shown lines around the press, so a drag stops before a wave), `placeSpans` (each column's lines of a place)
  and `unchangedRuns`. `threadNumbers.ts`: a press on a line number returns `true` from the gutter's `mousedown` (no
  text selection starts) and starts a drag; the count badge toggles that line's threads (`lineCounts` by
  `place.end`). `threadDrag.ts` `ThreadDrag` holds capture-phase listeners on `document` (`pointermove`,
  `pointerup`, `pointercancel`, `keydown` — Escape cancels and is taken by the drag alone), `scroll` on both
  scrollers and window `blur`, all removed at release, cancel and `destroy`; a move or a scroll asks for one
  `requestAnimationFrame`, which reads the line under the last pointer position after each column's own measure;
  release reads it once more and hands `placeBetween(press, shownEnd(…))` to `RangeEvents.startThread`. The pointer's
  column is the one on its side of the strip's middle; over a thread row, below the last line or in an empty column
  it is the other column's line at that height; no automatic scroll. `threadTint.ts` is a per-column field of tinted
  spans (`showTint`, `tintOf`; `cm-thread-tint` on lines and gutter cells, `theme.css` mixing `--color-selection` at
  45 % with transparent so a difference keeps its colour in every theme); `RangeController` sets it to the drag's,
  every draft's and the hovered thread's place. `threadRows.ts` places a row by `place.end`, so threads ending on one
  line share a row; `threadHosts.ts` reports `hovered(key | null)` from each host's `pointerenter`/`pointerleave`, so
  the hover never crosses into Vue.
- `frame.ts` — the once-per-frame paint (`Frame`): find space, the layout cache, scroll sync, the
  covered highlight, the strips and the minimap (`Minimap`, `showMinimap`); moved out of
  `index.ts`. `paneDocs.ts` builds the three `Text`s once with the file's line separator (the views,
  the runs and the tests use them); `docPos.ts` is the `DocPos` brand (chunk spans and hidden ranges).
- `cutOnce.ts` — every pane takes one `cut` event per task: WebKitGTK 2.54 runs its Cut command twice
  for one Ctrl+X on an empty selection (two `cut` events inside the keydown's task), which cut two
  lines and defeated the wave line's delete filter (#849). The gate reopens on a 0 ms timer, so it
  needs no `keydown` and separate presses cut again.
- `exactScroll.ts` — every pane lands a far scroll where it was sent (plan §2 #82): WebKitGTK 2.54 pulls back a
  `scrollTop` that shows none of the rendered lines while CodeMirror swaps its viewport in its scroll handler
  (#1240). The pure `farTop` decides from the visible span and the rendered lines' span, and `movedFarTop` only for a
  `scrollTop` that moved since the pane's last scroll event (a viewport CodeMirror already moved to a scroll target
  is not a far scroll, #1693); then a CodeMirror scroll request with a `scrollHandler` writes that exact `scrollTop`
  after CodeMirror has rendered the target. Callers keep writing `scrollTop`. The wave's width is a CodeMirror
  measure (`--fold-wave-width`), never a CSS size container: WebKitGTK pulls a far `scrollTop` back to the top of a
  scroller holding `cqi` units (#1693).

### 5.3 `connectors/` — pure geometry

```ts
export type Span = { readonly top: number; readonly bottom: number }; // px from the strip's top; top === bottom is an insertion point
export type Band = { readonly left: Span; readonly right: Span };
export function bandPath(band: Band, width: number): string; // closed path, cubic top/bottom edges, control points at width / 2
export function waveTile(periods: number): string; // `periods` 20×8 periods of the unchanged-lines wave as one stroke (plan §2 #63): four quadratic quarter-curves each, step 5, half-height 3
export function waveCenterY(lineHeight: number): number; // the wave's centre in a line: 10 for 20 px
export function waveJoinPath(join: { left: number; right: number }, width: number): string; // WebStorm's drawConnectorLine: a wave when level (slope < 0.2), an S-curve otherwise
export type WaveEnds =
  | { kind: "leaves"; at }
  | { kind: "enters"; at }
  | { kind: "through"; enters; leaves }; // where a pane meets its strips
export function wavePhase(waveLeft: number, ends: WaveEnds): WavePhase; // { offset, period } of a pane's mask (plan §2 #64): on the centre line heading down at a strip it leaves into (WAVE_DOWN_X = 5), heading up where it enters (WAVE_UP_X = 15); "through" stretches to k+½ waves, the period rounded so MASK_PERIODS (64) waves are whole CSS px, pinned at the middle of the span
// WAVE_STROKE_PX = 1, WAVE_HOVER_STROKE_PX = 2: the wave's strokes in the panes and the strips
```

`editor/internal/geometry.ts` turns chunk ranges into `Span`s and each run's displayed wave into a top
(via `lineBlockAt`); `Frame` caches these rows with the scroll sync's anchors until the document, the
measured heights, the statuses or the fold steps change (plan §2 #51). `editor/internal/gap.ts` picks
the bands and wave joins that cross each strip and the open changes' icon rows; `editor/internal/strips.ts`
places them, keeps the nodes of what is in the strip and moves them once per animation frame, after any
pane scroll, center edit or geometry change. Each strip is its own compositing layer (plan §2 #51).
`connectors/` is unit-tested on numbers, no DOM.

### 5.3b `lsp/` — yamt's own language-server client

Framework-free like `editor/` (PM3); imports only `ipc/` (the `ServerHost` interface and its generated types); the
editor and the chrome reach it only through `lsp/index.ts` (plan §2 #70, #71).

```ts
export class LanguageServers {
  constructor(host: ServerHost | null, timers?: Timers); // null in fixture mode: every server "Runs only in the app"
  setSpecs(specs: readonly ServerSpec[], options: { startOnOpen: boolean }): void; // reconciles: an unchanged spec keeps its run
  start(name) / stop(name) / restart(name); haltAll(): void; // halts every run, none counts as stopped by the user
  views(): readonly ServerView[]; log(name): readonly LogLine[]; // last 2,000 lines
  onChange(listener): () => void; serving(path): boolean; open(doc: ResultDocument): OpenDocument; destroy(): Promise<void>;
}
export function detect(paths, lookups, root): Promise<readonly ServerSpec[]>; // lookups: the host's findProgram/projectFiles; every preset per project of its ecosystem; install hints
export function addedSpecs(added, taken, root): readonly ServerSpec[]; // a hand-added server matching a preset's command gets its rules
export function presetChoices(): readonly PresetChoice[]; // Settings' "From the list": each preset's server command and file types
```

- **One server** (`internal/server.ts`): its run is one sum type (`run.ts`: idle, launching, starting, running,
  halting) — the only answer to "is it running"; one process run (`attempt.ts`) routes its messages; `handshake.ts`
  sends `initialize` (processId, rootUri and one workspace folder = the project, `positionEncodings: utf-16`) and keeps
  the `Capabilities`; `connection.ts` owns request ids and time-outs; server requests are answered from one table
  (`answers.ts`: configuration from the spec, file watching accepted and ignored).
- **Documents** (`documents.ts`, `serverDocs.ts`): every opened editable Result is open on every server that serves
  it (extension and project folder, `spec.ts`), synced as full text 300 ms after typing stops; `problems.ts`
  (`DocProblems`) puts pushed and pulled problems into one slot per server and never shows an answer older than the
  last one shown.
- **Formatting** (`formatting.ts`): the first running spec that may format and offers it; 5 s in total; the edits are
  applied to the text sent (`edits.ts`) and handed back as `{ sent, result }` — the editor turns them into its own line
  diff (`editor/internal/format.ts`).
- **Detection** (plan §2 #72; pure over the host's `findProgram` and `projectFiles`): `ecosystems.ts` is the one table of
  ecosystems (node, python, rust, go, php, clang) — each one's project rule (the nearest manifest; a Cargo workspace, a
  `go.work`, `build/compile_commands.json`) and its `ProgramFolders` (`node_modules/.bin`; `.venv`/`venv`; `vendor/bin`;
  home `go/bin`, `.cargo/bin`, `.local/bin`, Composer's) — and the only folder walking; a path joins only the
  ecosystems with a preset serving its file type. `presets.ts` is the one tool table (formatters first; Deno and
  bash-language-server list-only) in the vocabulary of `tool.ts`; `candidates.ts` names every file detection reads;
  `project.ts` answers per project (files, program lookups, nearest file); `install.ts` builds the `InstallHint` sum
  (node with its package manager, python with uv/Poetry/PDM from the lock file, rustup, go, download, system);
  `integrations.ts` turns Phpactor's PHPStan, Psalm, PHP-CS-Fixer and phpcs on from the project's own tool and config;
  `vue.ts` adds `@vue/typescript-plugin` to a TypeScript 5/6 server, or a "Vue" spec to install it, or a note for
  TypeScript 7; `choices.ts` lists each preset's server for Settings; `added.ts` matches hand-added servers to presets
  and looks for their programs in every ecosystem's folders. A found preset server carries `help`, its install hint,
  for when it exits while starting.
- **Rust side**: `yamt-lsp-host` (§3.5) starts the programs, frames `Content-Length` messages and stops them; it never
  parses a message and never learns a server's or an ecosystem's name: the window passes the folders to search.

### 5.4 `ui/` — Vue 3

Components: `App.vue`, `SideColumn.vue` (the left column: the file list's width and handle below, plan §2 #84, and the
window-wide search's `SearchPanel.vue` — box, Match Case, pane toggles, summary — with `SearchResults.vue`, its virtual
list of groups and places, on top, plan §2 #127; shown only on the files screen, `onFiles` with `v-show`, so it comes
back as it was, and `fileListKey.ts` `windowKey` answers false off that screen, so its two toggle keys act only there,
plan §2 #199), `FileList.vue` (the file list panel: its width — dragged on its handle, remembered through
`fileListWidth.ts`, a double-click back to 240 px, plan §2 #84 — the "View as tree/list" button, which emits
`toggleMode` for the window store's `listMode`, given back as the `mode` prop, an optional `total` slot before it
(the range window's "left to review", plan §2 #201) and an optional `menu` slot after it (the range window's ⋮
menu, plan §2 #204),
the flat list — paths, `FileMark.vue`'s mark (resolved, or "remembered", plan §2 #90), vscode-icons — or `FileTree.vue`'s rows built by the pure
`fileTree.ts` (`treeRows`: folders first, natural order, compact folder chains; `revealed`: the closed
set without the shown file's folders, the same set when nothing opens; `sidebarOrder(files, mode)`: the order the
sidebar shows its files — the list as given, or the tree's file rows with every folder open — the one order of
both windows' next file, `opening.ts` `moveOn` and `rangeReviewed.ts` `mark`, plan §2 #201), folder icons from
`folderIcon.ts` (`folderIcon(path, open)`), both icon tables over `iconTable.ts` (rows of an icon and
its space-separated names; `nameKey`: a path's last segment in lower case), plan §2 #61), `MergeView.vue`
(toolbar + three `<div>` hosts + two `<svg>`, each in a bordered wrapper on its own compositing layer;
its grid from the window's one split (`paneColumns`), the header cell above each strip a `PaneDivider.vue` and the strip
wrapper the same divider (`usePaneDividers`), plan §2 #84;
one per opened file, inactive ones `invisible` plus `content-visibility: hidden` — no layout or
paint, editors, scroll positions and work kept, plan §2 #51;
creates its `MergeController` through `useMergeController`, which recreates it when the file's
data object changes and destroys it with the component), `PaneDivider.vue` (one pane divider: separator role, its name
per boundary — `local`, `remote`, `columns` —, `ResizeDots.vue`'s three dots; MergeView's header cells, ChoiceView's gutters and the
diff windows' column header cell, plan §2 #203), `MergeToolbar.vue` (Continue right after "Mark
resolved" — shown at first, labelled per operation, ready once every file is resolved, #89 —, then Abort — hidden at first,
shown from the right-click menu, both listed only while git records an operation, disabled while git runs; Abort asks once,
naming what is lost, #74/#88 —, previous/next change
arrows that keep the side's keyboard on a pointer press, the "Collapse unchanged fragments" toggle —
`aria-pressed` while on, keeps the keyboard too, #68 —, bulk apply left/right, undo/redo — hidden
at first, shown from the right-click menu, #58 —, counts, finish, reset — `MergeView` calls the store's
`finish`/`reset`), `OperationLabel.vue` (the gray tag at the bottom of `FileList.vue`: `MERGE`, `REBASE`, `CHERRY-PICK`, …; its own tooltip, open the moment the pointer is on it, no `title`: what git applies onto what, how far, the commit message, plan §2 #92, #100),
`OperationButtons.vue` (Continue and Abort where no toolbar is: choice, deleted-side and empty-stop header rows),
`StopView.vue` (the merge area for a stop without conflicts, with git's message, #89), `SettingsButton.vue` (the gear at the
right end of every file's header row: toolbar, read-only header, choice header), `SettingsView.vue`
(the settings screen in the files' grid cell: a centred column with "Back", then Theme (five labelled groups from
`themeRows()` — yamt, WebStorm, VS Code, Zed, Atom — each its Dark and Light, one pressed across all, plan §2 #102),
Antialiasing (Subpixel/Greyscale, Linux only by `showsAntialiasing`, applied at the next start, #60),
Keymap and the settings file field with Use/Default; keyboard to "Back" on open and back to its
opener on "Back", plan §2 #56, #57), `ChoiceButtons.vue` (one pressed-choice button group: Theme and
Antialiasing), `KeymapList.vue` (the actions' rows by group with their key
labels, WebStorm's Keymap edit menu per row), `PresetPicker.vue` (Settings → Language servers → "From the list":
`presetChoices()` fills Command and File types through `addedServerFields`, plan §2 #72; its drop-down, the key
list's row menus and the "Servers" drop-down share `useDropdownMenu.ts`, which also closes on window blur),
`LanguageServerSettings.vue` (this repository's answer; a `role="switch"` button per found server, its state only from
the settings file's `off`, plan §2 #83; the servers added by hand), `ServerStatus.vue` and `ServerGroup.vue` (left of
the gear in all three header rows: the counts, the format note, the pinned servers' own buttons, then one "Servers"
button with the most urgent dot whose drop-down holds a row and a pin per shown server; a row opens that server's
`ServerMenu.vue` in the list's place, plan §2 #71, #83) and `KeyRecorder.vue` (WebStorm's Keyboard Shortcut
dialog: records a key, a "+" menu for Enter/Escape/Tab/Shift+Tab, a live "Already used by" line),
`ToolbarMenu.vue` (the toolbar's right-click menu: one check per icon button of `listedButtons` — `TOOLBAR_BUTTONS`
order, Abort merge only while git has a merge to abort —, toggles through the store, teleported to the body and placed by
`menuPosition.ts`; closes on Escape, another key, a press elsewhere, a choice or window blur, never moving the keyboard,
plan §2 #58); `keyHold.ts` (`useKeyHold(hold: KeyHold<S>, pointerEvents)`, generic over its state: a held key's window
listeners — keys in capture, window blur and a hidden page as leaving, the pointer events only while `hold.holding(state)`,
passive — feeding the pure `hold.after`, whose answer is the state, from `hold.start`); `altHold.ts` (`useAltHold`, called
once by `App.vue`: whether Alt is held for the minimap, the pure `heldAfter` as a `KeyHold<boolean>` on `useKeyHold`,
pointer events and wheel, plan §2 #80, #81),
`ProblemBar.vue` (failures, words from `problemText.ts`; the `Problem` vocabulary, `attempt` and
`report` — log it and show it — in `problem.ts`), `QuestionDialog.vue` ("Unprocessed Changes" / "Cancel File Merge";
what is asked in `question.ts`, its words in `questionText.ts`; `cancel: null` draws one button), `ChoiceView.vue` (two-button choice for a file the editor cannot show,
one sentence per side from `choiceText.ts`, plan §2 #36; its three columns on the same split, its 1 px gutters the
dividers, #84). Names are multi-word (the Vue linter's
`multi-word-component-names`; `App` exempt).

`store.ts` — one module-level singleton, reached through a composable, never provide/inject:
`createAppStore(source, startTheme, servers, host)` once in `main.ts` (then `startUp`), `useAppStore()` in components; state: the file list,
the opened files (each loaded once per session; reset replaces it in place), the choices (one per
opened file the editor cannot show), the active path, the problem, the open question, whether
settings show, and the settings in use (`settings`, `preferences`); actions: load the list, open (a later open wins; re-clicking the shown file does
nothing; a file the editor cannot show is described instead of loaded), pick (a file chosen in the
list: closes settings, then opens), finish (asks when work is left), take a side, reset, open/close
settings, toggle a toolbar button (the hidden set lives in `toolbarButtons.ts`, persisted), toggle
collapsing (`collapsing.ts`, persisted), the
window-close check, and the settings actions in `settings.ts` (load on mount and on window focus,
set the theme, add/change/remove/remove all/reset an action's keys, move the file; each sends the
settings in use and adopts the reply; a failure keeps them). `keymapEdit.ts` holds the pure key-edit
rules (a key another action holds → the "Key Already in Use" question, Move/Cancel; a list equal to
the defaults is sent as `null`); `keyText.ts` the actions' names, places and groups, and the words
built from data: the Keymap edit menu (`keymapMenu`), the "+" menu (`setKeyMenu`) and the conflict
line (`usedByText`). `keymapEdit.ts` also owns `keyOwners` (which other actions hold a key), used by
the clash question and the dialog's live warning; `menuKeys.ts` (`stepMenuItem`) is the one keyboard
rule of both menus; `keyField.ts` (`fieldKey`) decides what a key does in the dialog's field, after
WebStorm's `ShortcutTextField`.

**The merge window of a merge request yamt started** (plan §2 #139–#143): the listed `mergeRequest` (`MergeView`,
written only by `listing.ts`) changes Abort and Continue. `aborting.ts` asks `{ kind: "abort", operation, mergeRequest }`
(the words by `returnTo`/`branchBefore`: "… and return to develop?", "yamt deletes feature/x, which it created for
this merge."); an `AbortReply` with leftovers asks the one-button `abortLeftovers` notice (each line from
`leftoverText.ts`, which the page's `gitRefused` reply line uses too), then `closeEndedMerge`. `continuing.ts` hands
`ReadyToPush` to `pushing.ts` (`createPushing`, built by `store.ts` into `createContinuing(state, pushing)`): the
`push` question (Push / Keep Local; Escape keeps it local, RK45), a `failed` push asks `pushFailed` with git's words
(Push Again / Keep Local), Keep Local closes once through `closeEnded` (`pushing.ts`: the one close of an ended
recorded merge, `closeEndedMerge` through `gitRun`, which `aborting.ts` uses after the leftovers too). Problems: a failed push IPC call is `{
action: "push", branch }` ("Could not push <branch>"), a failed `closeEndedMerge` after the push offer or Abort's
leftovers `{ action: "closeMerge", merge }` ("Could not close the merge of <target> into <branch>"); `mergeOfText`
(`operationText.ts`) is the one "merge of <target> into <branch>".

The Vue↔editor seam is one adaptable composable:

```ts
export function useMergeController(
  data: MaybeRefOrGetter<FileMergeData | null>,
  hosts: MergeHosts,
  options: {
    readOnly: MaybeRefOrGetter<boolean>; // MergeView's one rule: deleted side or a middle that is not text on disk
    preferences: MaybeRefOrGetter<Preferences>; // the store's; a change reaches the controller through setPreferences, no rebuild (plan §2 #57)
    collapsed: MaybeRefOrGetter<boolean>; // the store's collapse toggle; read when a controller is built, a change reaches every live one through setCollapsed (never through Preferences, plan §2 #68)
    minimap: MaybeRefOrGetter<boolean>; // MergeView's `shown && minimap` and the Result shown as text (Alt held, `ui/altHold.ts`); read when a controller is built, a change reaches it through showMinimap, no rebuild (plan §2 #81)
  },
): {
  summary: Readonly<ShallowRef<MergeSummary | null>>;
  applyAllNonConflicting;
  undo;
  redo;
  historyKey; // MergeView's window keydown, only while its file is shown and no question is open (plan §2 #54)
  moveToChange; // the toolbar arrows (plan §2 #56)
  resultText;
};
```

It creates/destroys the non-reactive `MergeController` in a `watch(toRef(data), readOnly)`, pipes
`onSummaryChange` into a `shallowRef`, and is the merge root's only place `editor/` is imported from `ui/` (the compare
root's is `useCompareController.ts`).

**The compare window's root** (`yamt --diff`, plan §2 #94; fence PM7: these files never import `store.ts`, `App.vue` or
`lsp/`): `main.ts` mounts `CompareApp.vue` instead of `App.vue` when `<html data-window="compare">` (app) or `?diff`
(fixture), with `ui/compareStore.ts` (`createCompareStore(source, start)`, `useCompareStore()`; tabs and the shown
tab mirrored from Rust's replies, column sends with `track`/`flushAll`, the close question, `fileListKey`, notices
through `ui/compareNotices.ts`, words in `ui/compareText.ts`, the visited tabs in `visited`) and no `LanguageServers`.
`CompareApp.vue`: `CompareTabList.vue` in the file list's place ("+", rows with the name and `languageLabel`, × with
the close question, rename by double-click; its width, drag and dots through `usePanelWidth.ts` and `PanelWidthHandle.vue`,
shared with `FileList.vue` and its stored width), one `CompareView.vue` per visited tab (inside `PaneFrame.vue`, the view
shell `MergeView.vue` uses too; unmounted on close: Format, `CompareLanguagePicker.vue`, the change arrows and the gear;
"Left"/"Right"; two hosts and the strip from `diffColumns(diffSplit)`, the header cell between them and the strip the
columns' `PaneDivider.vue` through `useDiffDivider`, plan §2 #203), `NoticeBar`, `ProblemBar`, `QuestionDialog`, and `SettingsView` without the language-server
section, `MergeRequestDiscussionSetting.vue` and `AiSetting.vue` in its slot (the settings seam `ui/settingsStore.ts`, which both stores register); `onWindowClose` sends every unsent
column first. `ui/useCompareController.ts` is the compare root's only `editor/` importer (settle → `saveColumn` →
`showComparison`, Format failures → `reportFormat`, `track`).

**The merge-request page** (plan §2 #128–#143, #149, #151–#157, #162–#174, #176–#178, #193, #212; the compare and range windows; fence PM10 in `scripts/windowFence.ts`:
`ui/MergeRequest*`, `ui/mergeRequest*`, `ui/CiStatus*` import no window root and no `lsp/`): `compareStore.ts` and
`rangeStore.ts` each build one slice through `ui/mergeRequestsStore.ts` `windowMergeRequests(source, { screen, problem,
settings })` (`createMergeRequests` + `registerMergeRequests`; the slice reads the discussion mode as
`settings.discussionDetails`; failures reach the window's problem bar as `{ action:
"mergeRequests", step: "find" | "list" | "open" | "job" | "mergeRequest" | "resolve" | "continue" | "localMerge" | "rerequestReview" | "jobLog" | "discussion" }`;
the steps `discussions`, `searchPeople`, `changePeople`, `description` and `links` name a failure in its box or panel only; `link`, a
description link's or a links line's open, words the page problem line as the other `openPage` kinds, `PageKind` `job` | `mergeRequest` |
`discussion` | `link`) and run `ui/startScreen.ts`
`windowStartSteps(state, settings, mergeRequests, screen)` at start-up — `loadSettings()` beside `openAtStart(mergeRequests,
screen, report)`, whose `report` puts a problem on the window's bar —; every page file reads it through
`useMergeRequests()`, as Settings reads `useSettingsStore()`. **The start screen** (plan §2 #167, #210): both stores take one
`WindowStart { theme, screen }` (`StartScreen` = `Extract<Screen["kind"], "files" | "mergeRequests">`), which `main.ts`
builds per compare or range window from the shell's `<html data-open>` (app) or the fixture's `?open=mergeRequests`
through `startScreenOf` (only the word `mergeRequests` means the page; anything else, absent included, the files).
`openAtStart` awaits `findProject()` (the slice's `project` reads `looking` until then) and, only when started on the
page, opens it through the slice's `show` for `found`, or reports `{ action: "openMergeRequests", why: NoProject }` for
`none`: the window stays on its files and its problem bar says "Could not open the merge requests: " and
`ui/noProjectText.ts` `noProjectText(why)` (nothing remembered yet: start yamt once in a repository; the remembered
folder gone; the folder not in a git repository with a remote on a GitLab server); `logProblem` logs it at `info` as
`store.mergeRequests_without_project`. A window started on its files says nothing; a failed lookup is the lookup's
problem as before.
**Asking GitLab again** (plan §2 #187, owner #2423): every explicit refresh button — the header's Refresh, the failed
list's Retry and the discussions box's reload — shows its loading at the press, then asks the source's `askGitLabAgain`
(Rust forgets the remembered login and project), then loads; a failed ask is logged
(`mergeRequests.ask_again_failed { kind }`) and the load runs anyway; a press while that load runs asks nothing. The
page's first show, its 30 s stale reload, a submit's row reload and the lazy asks reuse the remembered project
(`ui/mergeRequestsRefresh.ts` `createRefreshes`, spread into the slice).
**The list's age** (plan §2 #167): left of Refresh, in one `ml-auto` group with it, the header shows
`agoText(listedAt, now)` in `text-fg-muted` (nothing while `listedAt` is null) on its own clock, `ui/useListAge.ts`: `now`
is read at each `listedAt` change and each whole minute after it, so "just now" lasts under a minute (the rows keep the
page's minute `useNow`); with
core `timeTitle(at, now)` as its `v-tooltip`: `HH:MM` on now's local day, else `dateTimeText`. `listedAt`'s writers are
§5.1's row.
`MergeRequestsButton.vue` (Lucide `git-pull-request`, only while `project.kind === "found"`) sits directly before
the gear in `CompareView`, `RangeView` and the range window's empty-range header (kept mounted with `v-show`, so the
keyboard can return to it). `MergeRequestsView.vue` is a screen like Settings (`screen.kind === "mergeRequests"`,
where each root mounts `SettingsView`): Back (focused at mount; a click, or Enter/Space on it) closes it and returns
the keyboard to the element focused before; Escape never leaves the page (plan §2 #189): the page's window `keydown`
listener `escapePressed` only closes an open filter menu, and every other Escape is a box's, a field's or a panel's
own; the filter bar holds, first, `MergeRequestSearch.vue` (the search
field, below) then three `MergeRequestFilter.vue` checklists, with "Load fully" the review-mode button and, in review
mode, its sort icon (below), the activity button (below), and the Draft
`ChoiceButtons`; the list scrolls inside, one `MergeRequestRow.vue` per shown row (a row's replies are toasts, below). A
row with a page opens it on a click anywhere but its controls (the activity dot, CI, people, labels, due date, the branch copy, the
action and open-changes buttons), which stop the click; its
title is a button (`openPageTitle`: "Open !N on GitLab: <title>") for the keyboard; a page-less row is plain. Both a
row's, a failed job's and a comment's click go through the slice's `openPage(kind, page)` (`PageKind` `job` | `mergeRequest` | `discussion`):
an IPC failure reaches the problem bar at that step; an answer sets `pageProblem` to `pageProblemText` (`null` when
opened, a sentence for `notOffered`/`failed`), one line above the list with Dismiss.

A row, left to right (plan §2 #151, #157): while activity is on, its `w-4` activity slot (below); `MergeRequestPicture.vue` of the author (24 px: `initials` on `bg-primary`
turned by `hue-rotate(pictureHue)`, the domain `picture` as an `img` over them shown only once loaded and removed on
error, `referrerpolicy="no-referrer"` set before `src`; nobody is the muted `user-round`; tooltip `authorText`); the
text column — the title, then the muted `!iid · created …` (its tooltip `dateTimeText` of the creation, "05.10.2026, 11:00":
the local day first, a 24-hour time) with the size (`sizeParts`: `+X` green, `−Y` red, `N files`
in the text colour; tooltip `sizeTitle`), after it `MergeRequestBranchCopy.vue` (plan §2 #211: a `data-row-control`
Lucide `copy` icon button, `@click.stop`, tooltip and accessible name "Copy source branch name: <branch>"; a click
copies `row.sourceBranch` through `useBranchCopy` in `mergeRequestBranchCopy.ts` — `copyOrSelect`, no IPC — and shows,
for `SUCCESS_SHOWN_MS` 2 s restarted by each click, Lucide `check` with "Copied <branch>", or on a failure the error
colour with `COPY_FAILED_WORD` "Copy failed" and a `mergeRequests.copy_branch_failed` warning; the outcome is the
component's own) and at its end `MergeRequestLabels.vue` (the first chip in GitLab's colours, a
plain chip without them, and "+N" with a hover box of the rest, `labelsShown`); `MergeRequestPeople.vue` (`peopleStack`:
3 overlapping pictures and "+N"; its hover box lists Assignees, then Reviewers each with the state icon and, when
`mayRerequest` and `reviewDone`, GitLab's re-request button `rotate-ccw` — a spinner while the ask runs, `aria-disabled`
so focus stays on it; when a reply removes the focused button, focus moves to the box itself —; a refusal stays under
its reviewer until the box closes, which calls `dismissRerequestRefusals`; adding and removing people below); `MergeRequestDueDate.vue` (a muted
calendar, or the date `dueDateText` "03.11.2026" (DD.MM.YYYY) over the days left — `daysLeftText`, the error colour when
overdue; the opener, `aria-haspopup="dialog"`, opens a `role="dialog"` box "Choose a due date", shadcn-style, with no
native date field: a DD.MM.YYYY text field (its own `draft`, set to the shown date at each opening) read by `typedDay` on
Enter (day first only, one separator throughout or eight digits, a four-digit year; a refused text is marked
`aria-invalid` with the error border, kept as typed, and nothing is saved), `MergeRequestCalendar.vue` and the footer's
Today (`PICK_TODAY`, `localDay` of now) and Clear. The calendar shows `monthCaption`
(`aria-live`) between the Previous/Next month chevrons and a Monday-first `role="grid"` of `monthGrid`, labelled by the
caption: `aria-selected` on the chosen day's gridcell, `aria-current="date"` on today, each day button named by
`dayName`, one roving tab stop on the focused day, moved by the WAI-ARIA date-picker keys (core `movedDay`: arrows,
Home/End, PageUp/PageDown, Shift+PageUp/PageDown a year; `addDays`, `addMonths` clamped; other keys move nothing) and
focused on mount. The box saves only
on Enter, a day click or a footer button, never on blur, and closes on a save, Escape, a click or a scroll outside,
focus back on the opener); the open discussions (`MergeRequestDiscussions.vue`, below); the approvals (`approversText` as the tooltip, one name per line); the CI box;
`MergeRequestReadiness.vue` (the Lucide icon of `readinessIcon`, `circle-dashed-check` for `mergesCleanly`; tooltip and
accessible name `readinessText`, one fact per line: a conflict's line 1 "Has conflicts", with ". Also blocked: …" when
GitLab names more, then its count — "To resolve: N lines added, N removed, N conflict lines", "N conflicting files:",
each path, "and N more" and "N files not counted: not text" (these two only above 0; singulars through `size.ts`
`counted`), or "git names no conflicting file" when it names none — or one `NOT_COUNTED_TEXTS` line ("yamt is still
merging it to count its lines" while `checking`, else "yamt could not count its lines: " and the reason); the line
counts arrive summed from Rust; the window adds only `paths.length + morePaths` for the files' total (`readiness.ts`
`countedLines`), plan §2 #208); the row's one action (`rowAction`: Resolve on a conflicts row, Continue on the merging row
whatever its readiness, disabled while its window is open, a fork or another unfinished merge disabling Resolve; its
reply a toast, below); the open-changes button (a refusal a toast too).
`MergeRequestsView.vue` passes `localMerge`, each row's `actions` entry, due date and re-request asks, and re-reads
the local merge on the window's `focus` (plan §2 #138, #143). Shown rows (`ui/mergeRequestsShown.ts` `shownOf`, spread
into the slice: the remembered filters, `shownRows` = `datedFirst(searched(filtered(…)))` or, in review mode,
`reviewOrdered` over the same rows, `choices` over every loaded row, `summary` "N of M", `viewer`, `reviewSort`): dated
first by day, equal days newest first, then the rest newest first (`datedFirst` by `DueDates.dueOf`, the one due-day
lookup, #156). A held row — its people box, its discussions box or the thread panel of one of its discussions open
(`heldOf`: `openPeopleBoxes`, `discussionBoxes` written by `discussionsBoxOpened`/`discussionsBoxClosed`, and
`panelRow`, a `computed` of only the shown thread's row, so typing a reply or loading the thread re-runs no filter,
search or order) — stays shown when a filter or the search would drop it, and keeps its index in the order shown
before (`keptInPlace`, over the `shown` computed's previous value); the other rows fill the rest in the new order
(request rule 9, plan §2 #189). A discussions box whose row can no longer render (`MergeRequestDiscussions.vue`
`boxed` turns false) closes, so its hold ends.

**Toasts** (plan §2 #207; request `docs/slices/request-mr-list-fixes.md` B): a Resolve/Continue reply (`rowReplyText`
in `ui/mergeRequestRowReplyText.ts`) and a refused open (`openReplyText`) are toasts of the window, never lines under
the row. `ui/mergeRequestToasts.ts` `createToasts(rows)` holds them (§5.1): `show({ iid, text, refused })` titles the
toast from the loaded row with that iid (empty when it is no longer listed), drops that merge request's earlier toast
and appends the new one (newest last), keeps the last `MOST_TOASTS` 4 and closes a success after `SUCCESS_SHOWN_MS`
2 s, a refusal after `REFUSAL_SHOWN_MS` 5 s; `dismiss(id)` closes one. The row actions reach it through their `replied(iid, reply)` dep (`mergeRequests.ts`
`repliesOf`; `mergeRequestActions.ts` imports no words), `openChanges` (`ui/mergeRequestsPages.ts`) through
`toasts.show`. `MergeRequestToasts.vue`, after the list in the View, is a `fixed` bottom-right `<ol>` over the list:
per toast `!iid` (`mergeRequestReference`) and the truncated title, the window's dismiss × (`DISMISS_LABEL`), then the
words; a refusal `role="alert"` with the error border and colour, a success `role="status"`.

**People** (plan §2 #169, #170, RK64, RK65; request `docs/slices/request-mr-people.md`): on a row with `mayRerequest`
`MergeRequestPeople.vue`'s box always shows both groups ("None" when one is empty; a row with nobody opens the box from
its dimmed icon), each header with a Lucide `user-plus` add button ("Add assignee"/"Add reviewer") that toggles
`MergeRequestPeopleSearch.vue` under it (one field per box, the box's own `adding`). The field is a focused
`role="combobox"` over a `role="listbox"` of `mergeRequestPeopleLines.ts` `pickList`: while empty the core's
`peopleSuggestions` (Me, the row's own people, then everyone on the loaded rows by count, at most 20), else the slice's
`peopleSearch.state` people with "Searching…" over the last results, "No one found", or a refused or failed search in
the error colour; people already in the group are `aria-disabled` "Already an assignee/reviewer", a queued add spins.
Typing calls `peopleSearch.search` (core `searchedText`, `SEARCH_PAUSE_MS` 250 after the last key, an older answer
dropped, the same text again asks nothing; the mention list's `mentionSearch` is a second instance, never this one, #191);
arrows move over the addable lines (`steppedHighlight`), the highlight back on the first addable line whenever the lines
change (`keptHighlight`); Enter or a click (its `mousedown` prevented) calls `changePeople`, the line spinning until the
add is answered; then the field clears if its text is unchanged since the pick and takes focus back only from the
page body, never from another control. Escape closes the field (focus to its add button, `peopleSearch.end()`), a second
Escape the box. Each person ends
with `MergeRequestPersonMenu.vue`: Lucide `ellipsis-vertical` "More" and one `useDropdownMenu<true>` menu, `position:
fixed` inside the box so the hover box holds it, with "Remove assignee"/"Remove reviewer"; while that remove is queued or
running the spinner, `aria-disabled` and no menu. The slice (`ui/mergeRequestPeople.ts`) runs one change per merge
request at a time, in order, an equal one queued once; a `changed` or `unchanged` reply writes both answered lists into
the row through `withRow`; a change GitLab did not make is one `peopleChangeText` sentence until the box closes
(under the person for a remove still listed, else under the group: "GitLab did not add @olga as assignee (GitLab Free
allows one assignee per merge request).", "GitLab still lists Anna Berg as reviewer.", GitLab's refusal, or the failure
through `problemText` at step `changePeople`). The box calls `peopleBoxOpened` when it opens and `peopleBoxClosed` when
it closes or unmounts open, so `shownRows` holds its row (above) until then (request rule 9). Every control of a line carries
`data-control`; when a reply removes the focused one, focus moves to the box.

**Review mode** (plan §2 #165, #166, #189, #209, RK62, RK63): `filters.review` (`ReviewFor`: Me or a person, never "None") is a
field of the remembered filters, so it is stored with them and read as null unless "Discussion details" is "Load
fully" (§5.1). `MergeRequestReviewMode.vue` (shown only with "Load fully"; props `choices`, `sort: ReviewSort | null`,
`viewer`, `open`, `above`) is the button, Lucide `user-round-search`, `border-primary` while on (`sort` not null); while
`sort` is sorted with `loading > 0` the icon is the page's spinner instead (`LoaderCircle`, `animate-spin`) and the
button is `aria-busy`; its tooltip and accessible name say the order: `REVIEW_MODE` while off,
`reviewSortedText(viewer, loading)` while sorted ("Sorted for your review: soonest due date first, then most
discussions waiting for you, then fewest discussions you wrote in", for a person "Anna Berg's review … waiting for
Anna Berg … Anna Berg wrote in", through `viewerAddressed`, plus the count still loading),
`reviewFailedText(viewer, iid, discussionsFailedText(failure))` when failed, the icon then in the error colour
(`text-problem-error`). It is a second opener of the bar's one `useHoverMenu`
(`"review"`), and its menu (`MergeRequestMenu.vue`, the filters' box) lists `choices.review` (core `reviewChoices`: the
Reviewer filter's choices without "None", in their order, narrowed above `NARROW_FROM`) as `menuitemradio` items, the
chosen one checked. A pick calls `review(who)` (core `withReview(filters, who)`: only `review` changes; every other
filter and the search kept) and closes the menu; every other filter edit keeps the order; only Clear filters (`NO_FILTERS`)
ends it. The shown rows are then core `reviewOrdered(rows, viewer.username, dueOf, detailsOf)`: the normal order
(`byDueDate`), then one stable sort (`reviewFirst`, plan §2 #189) — the due day as the normal order (`order.ts`
`dueFirst`: dated before undated, the soonest first, the one rule `byDueDate` uses too), then most discussions that are
the reviewer's turn (`TurnCounts.viewersTurn`), then fewest discussions the reviewer wrote in (`viewerWrote`: core
`wroteIn`, a comment of theirs, started or answered); ties keep the normal order. The counts are over each row's
unmarked discussions (`ui/mergeRequestDiscussionRows.ts` `unmarkedOf`, the box header's and the button mark's count
too); details not arrived count 0 and 0, so rows move at each answer, except a held row (above). A
refused or failed shown row keeps the whole list in the normal order and names the first such row.
`viewer` (core `viewerOf`: Me, or a person named by the first row reviewer's
display name, else the username; a person who is `me` is Me) is the one viewer of the order and the discussions box.

**Open discussions** (plan §2 #162–#164, #179, #183, #189, RK59, RK60, RK61, RK73): `MergeRequestDiscussions.vue` is the
row's count. With "Off" or a count of 0 it is the plain count (`vTooltip` `discussionsText`, muted at 0), no box and
no ask — but a box whose panel shows stays a box even at 0 —; else the people box's shape (`useHoverBox`, an opener
button named by `discussionsText`, no tooltip, #154), its entry from `ui/mergeRequestDiscussions.ts`
`useRowDiscussions`, which calls `askDiscussions` when the box opens and again when an open box loses its entry at a
swap. Its `role="status"` header: `DISCUSSIONS_LOADING` with no entry or while loading, `turnSummaryText(turnCounts(…,
viewer.username, author), viewer)` over the unmarked discussions (`unmarkedOf`) once read ("1 of 2 waits for you" /
"… for Anna Berg", `viewerAddressed`); the same count marks the opener (`TURN_MARK`, the turn words' `font-semibold
text-primary`) while `viewersTurn` ≥ 1, so a row is marked only once its discussions are read, a resolve in the box
unmarks it at once and review mode's reviewer moves the marks (plan §2 #189). The box records its opening and closing
through `discussionsBoxOpened`/`discussionsBoxClosed` (the held rows above). The header otherwise reads
`discussionsFailedText` (`ui/mergeRequestsText.ts`: a refusal's `glabRefusalText` — the one home of the
glab words of the list, the box and a re-request reply — or `problemText` at step `discussions`; the review-mode button's failed reason
too), in the error colour, never the problem bar; a failed reload puts its `discussionsFailedText` there and keeps the
lines; at its right `RELOAD_DISCUSSIONS` "Reload discussions" (Lucide `refresh-cw`, spinning from the press while the
row's reload runs; with "Off" while the shown thread `isBeingRead`, `ui/mergeRequestsRefresh.ts`) calls
`refreshDiscussions`: at the press GitLab is asked for the login and the project again (plan §2 #187), then the shown
thread and the row are read again; with "Off" only the shown thread, refreshing from the press, read once after the ask,
and a press while it `isBeingRead` asks nothing. Its lines are `discussionTurns(…, viewer.username, author)` (core `mergeRequests/`
`turnOf`, the row's author as `row.author?.username`: the viewer's turn first, newest last comment first within each,
ties in GitLab's order); each is a button keyed by the discussion id (`data-discussion-id`, `aria-keyshortcuts="Shift"`,
tip `SHOW_THREAD_KEY` "Shift: show the thread") calling `openPage("discussion", page)` when the last note has a page
(`aria-disabled` without one): the author's `MergeRequestPicture` and `noteAuthorName`, `agoText`, `turnText(turn,
viewer, row.author)` ("Your turn", "Anna Berg's turn", "Dmitri Volkov's turn" — the merge request author's
`displayName`, "Author's turn" when GitLab gives no author —, "Ben Okafor's turn", "Waiting for an answer", "Open") — a
line marked resolved since its answer reads Lucide `check` and `RESOLVED` "Resolved" muted instead —, `placeText`, and
`noteExcerpt` (three lines, 280 code points, then "…") clamped to three lines; the shown line has `aria-current` and
`bg-row-selected`; every text interpolated, never `v-html`. A Shift tap (`useShiftTaps`, as the CI box's) with the box
open and no text field focused (`isTypingTarget`) shows the pointed line's thread, else the focused line's
(`showThread`; the one shown already: nothing). When the box closes, and when the row unmounts with its box open:
`closeThread` if its thread was shown, then `boxClosed(iid)`; when another row's thread is shown, an open box closes
itself (`useHoverBox`'s `close`). The queue that fills the entries is §5.1's row. `MergeRequestDiscussionSetting.vue` is Settings →
"Discussion details" (`DISCUSSION_DETAILS_OPTIONS` "Load fully" / "Load lazily" / "Off" through `ChoiceButtons`,
`setDiscussionDetails` on the settings seam); the compare and range roots put it into `SettingsView`'s slot; the merge
window has no such section. `AiSetting.vue` beside it is Settings → "AI agent" (`AI_SWITCH_TEXT` in `ui/aiText.ts`:
"Off" / "On" through `ChoiceButtons`, `setAi` on the settings seam, the hint "Takes effect in windows opened from now
on: …"; plan §2 #210): the file's switch, read by each window at its start (§3.5), so the window's own AI never changes
while it is open; `AgentSettings` stays the range window's, shown while that window's AI is on (#113).

**The thread panel** (plan §2 #180–#183, #185, #193, RK33, RK72, RK73, RK78; request `docs/slices/request-mr-threads.md` C1–C11):
`MergeRequestThread.vue` (props `iid`, `author`, the box's `place` and `turn` words, `anchor` — the box's left and top
—, `now`, `asking` — a question is open, passed View → Row → Discussions → Thread as the description gets it) is a DOM
child of the discussions box's hover area, so `useHoverBox`'s one inside rule holds both, rendered
while that row's thread is shown and keyed by the discussion id; it shows the slice's `thread` (the panel's record) when
that is its row's. `useMenuPlacement.ts` `useBesidePlacement` puts its
right edge on the box's left, tops aligned, clamped to the window (`besideLeft`, shared with `CiStatusJobLog`). A
non-modal `role="dialog"` of `min(40rem, 100vw − 2rem)` × `min(48rem, 100vh − 2rem)` that takes focus on mount; its
header the place, the turn words (or Lucide `check` and "Resolved"), `MergeRequestThreadButtons.vue` — "Open on GitLab"
(Lucide `external-link`, the first comment's page through `openPage("discussion", page)`), "Submit review" with
`pendingText` and `submitTip` while drafts are pending —, "Close" (Lucide `x`); then `MergeRequestThreadBody.vue` with
`placement` `beside` (the comments scroll, the field at the bottom; an expanded person-view entry hosts the same body
`inline`, below): each comment through `MergeRequestThreadComment.vue`
(picture, name, `@username`, a Lucide `crown` for the merge request's author, `agoText` with `dateTimeText` as tip,
`editedText`, the body through `MergeRequestDescriptionBlocks`), then each of the viewer's drafts here as plain text
under "Pending"; "Loading…", or a refusal or failure (`threadRefusalText`, `problemText` at step `thread`) with Retry;
then `MergeRequestReplyField.vue`: Write / Preview (`showPreview`/`showWrite`; the preview's blocks
through `MergeRequestDescriptionBlocks`, "Nothing to preview." for none), a field (`REPLY_PLACEHOLDER`, the text
`replyTexts.get(id) ?? ""` through `setReplyText`, 3 to 12 lines high), "Add review" (a draft), "Add comment",
"Resolve thread" / "Unresolve thread"; each off while the thread is not `isWritable` (not read, refreshing or a write
under way anywhere in the window), the add buttons also for a blank text and with `commentingReason`'s sentence (locked,
not allowed) as tip, resolve with "You may not resolve this thread."; a failed send's `writeFailureText` under the row.
Every action names the thread's discussion. Focus stays in its host across a send and
Retry (WebKit drops the focus of a pressed button that turns disabled or is removed to the body, with no `focusout` —
the HTML focus fixup rule —, and the next Escape would land on the body): the add and resolve buttons focus the field
first, or in Preview (the field hidden) emit `focusHost` (the panel, or the entry); "Submit review" (`publish`) and Retry
(`retry`) emit `focusHost` before they call. Keys: an open mention list takes its keys first (below); then `boxKeys.ts`
`boxKeydown` (Mod-Enter adds the comment, Escape emits `cancel` — the panel closes, an entry focuses its chevron; Enter
types a line). While a thread is shown, Escape is the
panel's: `MergeRequestsView.vue`'s `escapePressed` only closes an
open filter menu; the panel's element `keydown`
takes an Escape inside it, so `useHoverBox`'s area keydown never sees it; a window `keydown` listener, for the
component's life, closes it on any Escape nothing took (`defaultPrevented`) while its thread is shown, focus on the body
included, and does nothing while `asking` or while `description` is set (that Escape is the question's or the
description's own; window listeners run in mount order, so the panel's would run before a later description's); the
next Escape closes the panel. A close focuses the row's line; the next Escape closes the box; the page stays (plan §2
#189). Every word is `ui/mergeRequestThreadText.ts`;
failure sentences go through `problemText` at the steps `thread`, `reply`, `draft`, `resolveThread`,
`unresolveThread`, `submitReview`, `preview`. The state is §5.1's threads row.

**One person's activity** (plan §2 #212, RK53, RK60, RK85, RK86; request `docs/slices/request-mr-activity.md`, design
`docs/slices/briefs/mr-activity-design.md` option A): `MergeRequestActivityMenu.vue` (props `lines`, `shown:
ActivityShown | null`, `open`, `above`; only while `project.kind === "found"`) is the filter bar's button after review
mode and before Clear filters, Lucide `activity` with no text, `border-primary` while on; while `status` is loading
the icon is the page's spinner (`LoaderCircle`, `animate-spin`) and the button `aria-busy`; failed, the icon in
`text-problem-error`. Its tooltip and accessible name: `ACTIVITY_OFF` "Show one person's activity" while off,
`activityTitle` "Activity of Anna Berg, last 2 weeks" / "Your activity, last 2 weeks" while on,
`activityLoadingText` "…: 3 of 12 merge requests read" while loading, `activityFailedText` "… !640 was not read: <why>."
(`activityFailureText`: a refusal in `glabRefusalText`'s words, a failure `problemText` at step `activity`) when the
status names a failed row. It is a third opener kind of the bar's one `useHoverMenu` (`MenuFor` `"activity"`), its menu
a `MergeRequestMenu.vue` narrowing the people: a "Person" group of `menuitemradio` lines (`activityPeople`: core
`personLines`, "Me" first, then the Discussions view's people by name, the chosen one checked; `pickActivityPerson`),
a "Range" group (`ACTIVITY_RANGES` 1–4 weeks, 1–3 months as `rangeLabel`; `pickActivityRange`; `aria-disabled` while
Off), "Last [N] days" holding a number field (its own `typed`, 10 or the chosen count at each opening; `daysRange`
1–`MAX_DAYS` 365, `aria-invalid` outside; a digit or Arrow Right on the item focuses the field with its text
selected, Enter applies, Arrow Up/Down, Home and End stay in the field, a click in the field does not apply), and
"Off" (`turnActivityOff`). A pick keeps the menu open. While on, each row's first flex child is a `w-4` slot, there on
every row so the columns stay aligned and absent while Off; it holds `MergeRequestActivityDot.vue` when core
`timeline(activityEntries[iid], now, range)` — inside when `now − rangeMs(range) ≤ at`, weeks 7 × 24 h, months
30 × 24 h, days 24 h, newest first — is not empty. The dot is a `data-row-control` button (`@click.stop`,
`aria-haspopup="dialog"`, `aria-label` `activityDotLabel` "Anna Berg's activity on this merge request" through core
`viewerPossessive`): a `size-2` `bg-activity` circle over a `size-4` `bg-activity/30` one, static. Its `useHoverBox`
box (a `role="dialog"` with the same name, at most 60vh, scrolling) shows a header — `MergeRequestPicture` of the
chosen line's person, `activityName`, `rangeText` "last 2 weeks" — then one `MergeRequestActivityEntry.vue` per
entry: the kind's Lucide icon (`message-square-reply` for a reply), `activityWords` ("Added 3 commits", "Commented on
src/board/card.ts:12", "Replied on Overview", "Resolved a thread on …", "Approved", "Revoked approval", "Requested
changes", "Marked as ready", "Marked as draft", "Edited the title", "Edited the description", GitLab's reviewers and
assignees sentence capitalised, "Labels: added ui; removed bug", "Opened the merge request"), `agoText` with
`dateTimeText` as its tooltip, a comment's `noteExcerpt` as plain text (RK60), a push's commit titles and
`moreCommitsText` "and N more" when `count` exceeds them; a comment or a resolve with a page is a button to
`openPage("discussion", page)`. `--color-activity` is each theme's yellow (`style.css` and the nine theme files:
dark themes the ANSI yellow's source value, light ones lowered to just over 3:1), checked ≥ 3:1 over `--color-panel`
by `scripts/contrast.ts` `activity-contrast` (RK86). The state is §5.1's two activity rows.

**One person's discussions** (plan §2 #193, #194, RK61, RK77, RK78; request `docs/slices/request-mr-person-discussions.md`
A1–F2): the page header's "Discussions" button, right of the title (Lucide `messages-square`, `aria-pressed`, tooltip `PERSON_VIEW_TIP`, #209)
calls `openPersonView` — keeping the list's `scrollTop` — or, pressed again, `leavePersonView`; while `personView` is
set `MergeRequestsView.vue` renders `MergeRequestPersonView.vue` in the list's place, the page header and the filter row
staying (filters and search narrow the view live), and restores the list's scroll and focuses the button once the list
shows again. The view's header: "Back to list" (focused at mount), `MergeRequestPersonPicker.vue` (its own
`useHoverMenu<"person">` over `MergeRequestMenu.vue`, generic over `{ label }` lines: core `personLines` — "Me" first,
then every person on the shown rows and every writer, by name, keyed by `viewerKey`; a pick re-sorts everything), a
`role="status"` line (`personLoadingText` "Loading discussions — n of m merge requests" while rows load, then
`turnSummaryText` for the person), "Reload discussions" (Lucide `refresh-cw`, spinning while a shown row reloads:
`refreshPersonView` asks GitLab again once, reloads every shown row with a count or an entry and re-reads every
expanded thread; entries stay meanwhile); under it one `role="alert"` line per failed row (`personFailureText` "!615
<title> — <reason>") with its Retry (`retryRow`); then the entries (core `personEntries`: turn, started, wrote,
reviewer, other; newest last comment first; ties in list order), each `MergeRequestPersonEntry.vue` keyed by the
discussion id: a chevron (`aria-expanded`, `EXPAND_THREAD`/`COLLAPSE_THREAD`, the only collapse), the starter's picture
and name, the first comment's age (`first.createdAt`, `dateTimeText` as tip), `!iid` and title, the place. Collapsed,
the first comment's blocks (`first.body` through `MergeRequestDescriptionBlocks`) cut at four line heights, then
`MergeRequestWriters.vue` — core `laterWriters` oldest first, folded by core `foldedWriters` over the slots the row's
measured width (`useElementSize`, infinite until measured) holds: the newest kept, a one-slot "+N" chip (at most "99+")
first with `foldedWritersText` naming the folded —, and the turn words (`TURN_MARK` in the person's "turn" group) or
Lucide `check` "Resolved". Expanded (`expandEntry` → the threads' `expandThread`, the record shared with the panel when
it shows the same discussion), the head wraps and holds the turn words or "Resolved" and
`MergeRequestThreadButtons.vue`, and `MergeRequestThreadBody.vue` `inline` follows, whose `cancel` focuses the chevron.
A Shift tap (`useShiftTaps`) over the pointed, else the focused, entry and not while typing expands it, never
collapses. An entry expanded since the view opened, the last reload or the last pick keeps its place (C3: core
`keptInPlace`) even once collapsed; at a reload or a list refresh only the entries still expanded keep theirs and the
collapsed ones re-sort; a pick re-sorts everything. A resolved entry shows "Resolved" until Back or a reload of its row.
While the view is open every shown row with open discussions and no entry is asked whatever "Discussion details"
says (`wantRows`); Back collapses every entry (their texts stay), drops the resolved marks (`boxClosed`) and, under
"lazy" or "off", every ask not sent (`viewLeft`), so nothing more is asked; what was read stays until a refresh or a
switch to "off". The pictures' sizes are `ui/mergeRequestPeopleLook.ts` `PICTURE_PX`/`pictureBox`, which
`MergeRequestPicture.vue` and the writers' slots share. The state is §5.1's person-view and threads rows.

**Mentions** (plan §2 #191, #192, RK35, RK65, RK73, RK76; request `docs/slices/request-mr-mentions.md`): `@` completion
in `MergeRequestReplyField.vue` (both windows) and in the range window's Post box (`RangeMessageEditor.vue`, `box ===
"post"` only; the Edit box has none). Each field calls `ui/mergeRequestMentions.ts` `useMentions(field, known)` once and
sits in a `relative` wrapper with `MergeRequestMentionList.vue` as its absolute child (nothing teleported, so the list
stays inside the panel's and the box's hover areas and scrolls with the CodeMirror pane). `known`: the reply field's
core `knownMentions(row, writers)` — the row's author, assignees, reviewers, approvers (`peopleOnRow`), then the
thread's comment authors, each username once —; the Post box's `knownMentions(linedUpRow(check, rows), [])`
(`rangeGitLab.ts` `linedUpRow`: the loaded row whose `page` equals the lined-up `webUrl`, else none, so before the
merge-request page has loaded in that window only search results show). The word: core `mentionWordAt(text, caret)` —
an `@` at the text start or after white space or `( [ {`, then letters of any script, digits, `_ . -`; `typed` is the
text from the `@` to the caret, `end` where the word's characters stop —, read through `mergeRequestMentionLines.ts`
`mentionRead` (none while composing, with a selection, or in a dismissed word). Every field event (`input`, `click`,
`keyup`; `focus` a task later, as WebKitGTK 2.54 reports the caret at 0 during the focus event; `compositionstart`/
`compositionend` with the composing flag; `blur` closes), Escape and `close()` (a send, Preview, the Post box's
submit) go through the pure `mentionStep(state, event)` → `{ state, call }`: Escape's dismissal holds until the caret
leaves the word, `close()`'s only while the field still shows the text it closed on (a send that clears the field
leaves none); `call` is `search(typed)` only when the open word's start or typed text changed, `end` once when the word
closes. The lines: `mentionList({ known, typed, search, platform })` over core `mentionLines(known, found, typed)` —
known before found, starts-with before contains over `"<NameWithoutSpaces> <username>"`, each username once, ≤
`MENTION_LINES` 10; `found` the `mentionSearch` people while searching or found; a refused or failed search adds the
people box's `peopleSearchText` as a muted `role="status"` note —, null (closed) with no line and no note.
Placement: after `nextTick` (the reply field's `fit` has run) and on the field's `scroll`, `measure` reads
`textareaCaret.ts` `caretBox(field, word.start)` (a hidden mirror div copying the field's font, padding, line-height
and wrapping, the line box from the line-height's half-leading, CSS 2.1 §10.8.1, after the field's scroll), the
field's rect and `visibleRoom(field)` (the viewport cut by every ancestor whose overflow is not `visible`: the panel,
the CodeMirror scroller); `mentionPlace` puts the list under the `@`'s line, above it when the room below is short and
smaller than above, capped at that side's room, shifted left to stay inside. The list is a `role="listbox"`
(`MENTION_PEOPLE`) of `role="option"` lines (`mentionOptionId(listId, index)`; picture, name, muted `@username`; a
line's `mousedown` prevented, a click picks); the field carries `aria-autocomplete="list"` and, while open,
`aria-controls` and `aria-activedescendant`. Keys: the field's `keydown` calls `mentions.keydown(event)` before
`boxKeydown`; `mentionKey` takes, while the list is open and no modifier is held nor a composition runs, Escape
(close) and, with lines, Up/Down (`menuKeys.ts` `wrappedIndex`) and Enter/Tab (a pick), each prevented and stopped, so
neither `boxKeydown`, the panel's listeners, RangeApp's window keys nor CodeMirror see it; the next Escape is the
field's as before. The highlight stays while the usernames stay (`highlightAfter`), else 0. A pick: the field focused,
the word selected (`setSelectionRange(from, to)` of `mentionPick` → core `mentionEdit`), then
`document.execCommand("insertText", false, "@username ")`, so the field's own `input` handler stays its one writer
and one undo restores the typed word, selected (`setRangeText`'s undo corrupted the text on WebKitGTK 2.54). The
state is §5.1's mention row; the search is `mentionSearch`, the people search row's second instance.

**Description** (plan §2 #171–#174, RK66, RK67; request `docs/slices/request-mr-description.md`): the row's info column
(`w-7`, between the approvals and the links column, always rendered so the icons stay aligned) holds Lucide `info` (tooltip and
name `SHOW_DESCRIPTION` "Show description", `data-description-opener="<iid>"`) only when `row.hasDescription`; it calls
`toggleDescription({ iid, title })` (§5.1). `MergeRequestsView.vue` renders the one `MergeRequestDescription.vue` after
the list while `description` is set, keyed by the iid (a replace mounts a new panel: focus, scroll top), passes it
`asking` (a question is open), and calls `closeDescription` when it unmounts. The panel is a non-modal `role="dialog"`,
about `min(64rem, 100vw − 4rem)` wide and up to `85vh`, centred, its content scrolling inside; it takes focus on mount;
Escape (a window `keydown` listener in the bubble phase, only for an Escape nothing took (`defaultPrevented`), skipped
while `asking`; MergeRequestsView's own window listener runs first and only closes an open filter menu) and its close
button call
`closeDescription` and return focus to the row's opener when still listed; a press outside it closes it
(`onClickOutside`, ignoring `[data-description-opener]` and `[data-refreshes-list]` — Refresh and the list failure's
Retry, the attribute `useHoverBox`'s pinned rule reads too —, so a refresh leaves it as loaded); a page scroll leaves it. Its header is the title as opened; its body
"Loading…", `NO_DESCRIPTION` "No description." for no blocks, `descriptionRefusalText` or `problemText` at step
`description` with Retry (`retryDescription`), or the blocks. Renderers use text interpolation only, never `href`,
`v-html` (`vue/no-v-html` an ESLint error), `innerHTML` or `title`: `MergeRequestDescriptionBlocks.vue` and
`MergeRequestDescriptionInlines.vue` each render nested content through themselves with `editor/theme.css`'s
`markdown-*` classes (table alignment `markdown-align-center`/`-right`); a link is an `a` with `role="link"`,
`tabindex="0"` and no `href` whose click or Enter calls `openPage("link", page)` for a `page` link and nothing for a
`refused` one, each link's tooltip its address; task boxes are Lucide icons with `role="img"` and their word (`TASK_DONE`,
`TASK_OPEN`, `TASK_INAPPLICABLE`); `MergeRequestDescriptionImage.vue` loads the slice's `imageAddress(image)` (the
source's `uploadedImage(key)` for an upload, the address for another site's, null when refused) with
`referrerpolicy="no-referrer"`, styled by `ui/mergeRequestImageSize.ts` `imageStyle(size, natural)` (#184: no size
`max-width: 100%`, `height: auto`; a width as given, never wider than the column, its proportions kept; a pixel height
scaled from the natural ratio once loaded; both by their ratio; a height in % ignored, as on GitLab, CSS 2.1 §10.5),
and shows the caption (else the `web` address, else `IMAGE_STAND_IN` "picture") when it
is null or fails; `MergeRequestDescriptionCode.vue` hosts one `MarkdownView` through `useMarkdownCode` (`showCode`, the
panes' colours, plan #112's one colour table). The words are `ui/mergeRequestDescriptionText.ts`.

**Links** (plan §2 #176–#178, RK41, RK68–RK70; request `docs/slices/request-mr-links.md`): the row's links column
(`w-7`, after the info column and before the CI box, always rendered) holds `MergeRequestLinks.vue` only when
`row.hasDescription`: Lucide `link` (name `SHOW_LINKS` "Linked epics, issues and commits", no tooltip,
`data-row-control`, `@click.stop` so the row never opens) opening the discussions box's shape (`useHoverBox`; its
Escape is prevented, so an open description panel stays). Its entry comes from `ui/mergeRequestLinks.ts`
`useRowLinks` (§5.1), which asks when the box opens and again when an open box loses its entry at a swap; Retry first
moves focus to the box (the removed Retry button sends no `focusout`), then calls `askLinks(iid)`. Every word and line is
`ui/mergeRequestLinkLines.ts` `linkBox(load, platform)`: `LINKS_LOADING` "Loading…" with no entry or while loading,
`NO_LINKS` "No linked epics, issues or commits." for three empty groups, `linksFailedText` (glab missing and not logged
in in the description's words, `failed` "Could not read the links: <message>", a thrown call `problemText` at step
`links`) with Retry in the error colour, never the problem bar; else the non-empty groups in the order Epics, Issues,
Commits (`GROUP_HEADINGS`, icons Lucide `layers`, `circle-dot`, `git-commit-horizontal`). A line is a button: the
reference (mono), then the title and `CLOSED` "Closed", or `NOT_SHOWN` "Not found or no access"; its press calls
`openPage("link", page)` and the box stays open. An issue GitLab shows with a parent ends in a second button (Lucide
`arrow-up-to-line`, tooltip and name `parentTooltip` "Open parent: <reference> <title>") opening the parent's page.
Every text interpolated, never `v-html`.

Search (#2150): `MergeRequestSearch.vue` (Lucide `search` inside on the left, `aria-label` "Search merge requests",
placeholder "Search title or !number", `type="text"`) shows the slice's `search` and sends each input to `setSearch`.
A row is shown when it passes the filters AND matches the search (core `searched`): its title, "Draft: " included,
contains the trimmed text in any case, or any number in the text equals its iid — a number is a run of ASCII digits
with no letter or digit beside it, so `!630`, `#630`, `MR 630 fix` and a pasted `…/merge_requests/630` name 630,
`v2`/`abc123` name nothing, `0042` names 42 —; blank text matches every row. The checklists' counts ignore the search;
Clear filters (the slice's one `clearAll`, `ui/mergeRequestsSearch.ts` `searchOf`) empties it with the filters, focus not moved, and shows while a filter is set or the search has text (`clearable`, plan §2 #207). Escape in the field with text empties it (and calls `preventDefault`); in an empty field it
does nothing (Escape never leaves the page); the × (`Clear search`, shown only with text) empties it and keeps the focus in
the field. The text is kept across Refresh, emptied by `show`, never stored.

Hover (plan §2 #154, #155): every hover text on the page is `v-tooltip` (`ui/tooltip.ts`): one tip element per window,
400 ms, at once within 300 ms of the last, above at the anchor's left or below when it does not fit
(`operationTooltip.ts` `tooltipPlacement`), gone on leave, scroll, Escape or a press; the text mirrored to
`aria-description` unless it equals the `aria-label`; no page component has a `title` (`mergeRequestTitles.test.ts`).
WebKit sends no pointer events to a disabled button, so a control that can be disabled carries its tip on a wrapper.
Rich content is a box the pointer enters, `useHoverBox` (`ui/useHoverBox.ts`: open at once on hover or focus,
`position: fixed`, not teleported, so Tab reaches it, held while pointer or focus is in opener or box, closed by
leaving both, by Escape or by a scroll outside, `useScrollOutside`; with `pinned()` true — a side panel open — leaving,
a window blur and a scroll outside never close it, and a `pointerdown` outside the area closes it unless it lands on or
inside a `[data-refreshes-list]` element — Refresh, the failed list's Retry —, RK73):
`CiStatusBox.vue`'s failed jobs, the people, the labels, the links, the activity and the discussions boxes. The filter bar holds one `useHoverMenu<ListFilter | "review" | "activity">` (`ui/useHoverMenu.ts` over
`useDropdownMenu`): hovering an opener opens its list with focus kept, leaving closes it after 300 ms (`dismiss`: focus
returns to the opener only from inside), a click pins it and moves focus in (the narrowing box when there is one),
Escape with a list open closes the list. Every menu is `MergeRequestMenu.vue` (the box, its narrowing
input above `NARROW_FROM` values and the typed text, emptied at each opening; the items through a scoped slot); arrows
step `menuKeys.ts` `MENU_ITEMS` (`menuitem`, `menuitemcheckbox`, `menuitemradio`). Each checklist (`menuitemcheckbox`
items keep it open, × clears) lists "Me", "None", then the values by count, then by name; a click includes or
clears a value, Shift+click excludes it (`filterActions` `click(filter, value, shift)`, core `clicked`); while Shift
is held every value shows `circle-minus`, and an excluded one keeps it in the error colour with its label struck, named
`not <label>`. "Held" is `useShiftHeld(root)` (`ui/useShiftHeld.ts`: one `ShiftState` per window, `up` or `held { alone }`,
both with a `taps` count, and one focus source, vueuse `useActiveElement`, each shared by every user through
`createSharedComposable`; the pure rule `shiftAfter` on `useKeyHold`, `ui/keyHold.ts`): held at Shift's keydown, up at
Shift's keyup, both told by the key name, never by `shiftKey`/`getModifierState`, because WebKitGTK on X11 reports Shift
still set on Shift's own release; up too on window blur, the page hidden, or a pointer event without `shiftKey` (a
release the page never saw; pointer listeners exist only while held), none of which counts a tap. Other keys keep it
held, so capitals can be typed in the narrowing box. `useShiftHeld(within?)` is each user's own `computed` (plan §2
#202): true while Shift is held and either no text field has focus (`isTextField`: `isTypingTarget`'s text-like
`input`s and `textarea` that are not `readOnly`, or an editable element not marked `aria-readonly="true"`, so the
range diff's read-only CodeMirror content is none, #2608), the focused field has left the page (`isConnected` false), or it is
inside `within`. The filter passes its root, which holds its menus and their narrowing box, so typing in the page's
search field turns the icons off and typing in the narrowing box keeps them.

The job log (plan §2 #158–#161, RK57, RK59): a Shift tap (`useShiftTaps()`: Shift down then up with no other key and
no pointer press between, so Shift+Tab, Shift+click and a typed capital never count) over a failed job's row, or on
its focused button, opens that job's log while the CI box is open, the job has a page and focus is in no text field
(`ui/typingTarget.ts` `isTypingTarget`; the log's own field included, so Shift there types a capital). `CiStatusBox.vue`
watches the tap count, tracks the pointed job (its `<li>`, since a disabled button gets no pointer events) and the
focused one, forgets both when the box closes, and calls the slice's `showJobLog` (`ui/mergeRequestJobLogs.ts`: Shift
over the job already loading or shown does nothing; a refused or failed one asks again). `CiStatusJobLog.vue` is a DOM
child of the CI box's hover area, so `useHoverBox`'s one inside rule holds both and a scroll inside the log closes
nothing; it sits left of the CI box, tops level, clamped (`useMenuPlacement`), 56rem × 36rem at most the window less
2rem, and closes with the CI box. Escape inside the log is the log's: it prevents the default and closes, and the CI
box puts focus on the job's button (found by `data-job-page`); `useHoverBox` ignores an Escape already
`defaultPrevented`, so a second Escape closes the CI box. A refused or failed load moves focus from the field to the
log body. Lines are static: one `div` per line, one `span` per run with `ui/mergeRequestLogLook.ts` `runClasses` and the
run's text as text, never markup (no `v-html`); a run with an ANSI background takes `text-panel` as its text colour
(every `--color-ansi-*` is ≥ 4.5:1 against `--color-panel`); a cut log starts with "Earlier lines are on GitLab." and
"Open the whole log on GitLab"; the log opens at its end (`useFollowEnd`). The search field (its text per job name,
`setJobSearch`, filled, selected and searched on open) runs `search/` `matcherOf` (case-insensitive) over the view's
`text`; `hitPlaces` maps the hits onto runs, painted as CSS Custom Highlights `job-log-match` and `job-log-current` with
no DOM change. Every hit counts and is stepped (Enter / Shift+Enter, the first current the last), but `job-log-match`
holds only the hits on lines in view ± one screen (`firstLineBelow` on the lines' `offsetTop`, `placesOnLines`),
rebuilt at once on a search and once per animation frame on a scroll or a step, since tens of thousands of live
ranges cost seconds per paint in WebKitGTK; the current hit is centred by `scrollTop` only; both highlights are
deleted on unmount. Words: `ui/mergeRequestLogText.ts`; a job's hover in the CI box names Shift.

The pure core is `frontend/src/mergeRequests/` (`index.ts` the only surface; framework-free and self-contained like
`search/`): `filters` (`Held { value, mode }`, `passes`, `filtered`, `stateOf`, `clicked` and the other edits, `withReview`, `ReviewFor`, `filterLabel`), `choices` (`personChoices`, `labelChoices`,
`reviewChoices`, `narrowed`), `order` (`merged`: one row per iid, newest first; `dueFirst`, the one dated-before-undated, soonest-first rule; `byDueDate`), `reviewOrder` (`reviewOrdered`, `reviewSortedText`, `reviewFailedText`; RK63), `discussions` (`discussionTurns`, `turnCounts` — `viewersTurn`, `viewerWrote`, `total` —, `viewerNamed` — the one viewer rule: null, Me or `me`'s own username → Me, else the person named by the given lookup —, `viewerOf` over it, `viewerPossessive` — the one spelling of "Your"/"Anna Berg's" —, `viewerAddressed` — the one spelling of "you"/"Anna Berg" —, `turnText`, `turnSummaryText`), `dueDate` (`CalendarDay`, `daysLeft` from
`localDay`, `compareDays` in whole days pinned to UTC, RK56; `typedDay`, `dueDateText` DD.MM.YYYY, `dateTimeText`
"DD.MM.YYYY, HH:MM" local, `timeTitle` the list age's tooltip, `HH:MM` alone on now's local day), `calendar` (`monthGrid`, `addDays`, `addMonths`, `movedDay`, `monthCaption`, `dayName`),
`people` (`peopleStack`, `initials`, `pictureHue`,
`reviewDone`, `reviewStateText`, `authorText`, `approversText`), `labels` (`labelsShown`, `moreText`), `summary`, `search` (`searched`), `relativeTime` (`createdAgo`), `ciBox`, `stored`
(`filtersFrom`/`storedFilters`, the remembered form, `not:` for an excluded value, `review` a fifth key only while on; RK55, RK62; `storedPerson`/`reviewFrom`, the person words, exported for `activity`), `activity` (#212, RK85: `ActivityRange` weeks 1–4 | months 1–3 | days, `ActivityChoice { person, name, range }`, `ACTIVITY_RANGES`, `FIRST_RANGE` 1 week, `MAX_DAYS` 365, `daysRange` — whole days 1–365, else null —, `rangeMs` — 7, 30 or 1 × 24 h per count —, `sameRange`, `timeline(entries, now, range)` — `now − rangeMs ≤ at`, a future entry inside, newest first, stable —, `activityFrom`/`storedActivity` — the stored form `{ person, name?, range: "1w"… | "1m"… | "<n>d" }`, anything unreadable Off —, `activityViewer(choice, me)` through `viewerNamed`, Off read as Me, a person named by the stored name, else the username), `size` (`sizeParts`, `sizeTitle`, `counted`), `readiness` (`readinessText`,
`readinessIcon`, `rechecked`: a checked row's readiness put into the rows), `rowAction`, and the job log (`jobLog`:
`jobLogView(raw)` → styled `LogLine`s by GitLab's job-page rules and the shown `text`, `hitPlaces`; `sgr`: `penAfter`,
GitLab's SGR code table; `ansiColours`: `AnsiColour`, `basicColour` 256 → nearest of 16 on xterm's palette;
`jobLogSearch`: `firstHit`, `steppedHit`, `hitCountText`, `NO_RESULTS`, `firstLineBelow`, `placesOnLines`). Words:
`ui/mergeRequestsText.ts` (the page's, `REVIEW_MODE` and `discussionsFailedText` too), `ui/mergeRequestRowReplyText.ts` (`rowReplyText`) and `ui/glab.ts`
(`GLAB_MISSING_TEXT`, `glabNotLoggedInText`, `glabFailedText` and `RECHECK_PAUSE_MS`, shared with the range window's
GitLab check).

**Pasting on Linux** (plan §2 #99; both windows): `main.ts` calls `takeLinuxPastes(window, readClipboard)`
(`ui/linuxPaste.ts`) when the Tauri source runs and `isLinux(navigator.platform)` (`ipc/keys.ts`, beside `isMac`; also
behind `showsAntialiasing`). A capture-phase `paste` listener cancels and stops every trusted paste without touching
its `clipboardData` (WebKitGTK 2.54 crashes reading a pasteboard whose formats GTK cannot list, and every WebKit paste
fires this event before that read), reads `"primary"` when the paste follows a middle-button `mouseup` in the same task
and `"clipboard"` otherwise, and — once the text arrives, only if the element focused at the paste still has the focus
and is not `<body>` — dispatches a new bubbling `ClipboardEvent("paste")` with the text in memory on the paste's target
(or, when CodeMirror has rebuilt that node meanwhile, on the focused element), so CodeMirror's own paste (undo, `transactionFilter`s
such as the 8 MiB column limit) runs unchanged; an `<input>`/`<textarea>` nobody handled gets `insertText`. `null`,
`""` or a failed read (logged `paste.read_failed`) pastes nothing. Fence PM8 (`scripts/clipboardFence.ts`): no other file
reads `clipboardData` or `navigator.clipboard.read*`.

### 5.5 Frontend file and component conventions (house rules)

File structure is Rust-typical: `editor/index.ts` is the `lib.rs` (sole public surface),
submodules are `editor/<name>.ts`, tests sit next to the code as `<name>.test.ts`, types live
with the module that owns them. No `types/`, `utils/`, `helpers/`, `common/` directories.

Every `.vue` file: `<script setup lang="ts">` → `<template>` → `<style>` (Tailwind v4
classes in templates; a `<style>` block only for things Tailwind cannot express). Script
section order, enforced by `scripts/check-sfc-order.ts` in `just check`:

```
imports → types → macros (defineProps / defineEmits<…>() / defineModel) → ref/reactive/useTemplateRef
→ computed → watch → lifecycle hooks → function declarations
```

- Top-level functions are `function` declarations (hoisted); no `const f = () =>` at top level
  (oxlint `func-style: declaration` in the `*.vue` override).
- `useTemplateRef<HTMLDivElement>("left")` for DOM hosts, never `ref<HTMLElement | null>()`.
- `defineEmits<{ select: [path: string] }>()` and `defineProps<…>()` type-based only
  (`vue/define-emits-declaration`, `vue/define-props-declaration`).
- `@vueuse/core` before any hand-rolled listener/observer/debounce — in `ui/` only.
  `editor/` stays framework-free (plain `addEventListener` + explicit `destroy()`).
- No provide/inject anywhere in v0 (there is no layout component that needs it).
- Split components by responsibility, not by section count: `FileList`, `MergeToolbar`, `MergeView`,
  `WarningBanner`, `App` is the expected set for v0; a sixth needs a one-line justification in the PR.
- CodeMirror decorations use semantic classes (`.chunk-local`, `.chunk-conflict`, …) whose
  colours are `var(--color-…)` from the palettes: yamt Dark in the `@theme` block of `frontend/src/style.css`
  (plan §2 #24), every other theme in one `:root[data-theme="<name>"]` block in `frontend/src/themes/<name>.css`
  defining the same variables (#57, #102; checked by `frontend/scripts/themes.ts`); the editor's highlight in
  `editor/internal/syntax.ts` reads the same variables.

---

## 6. Core algorithm details not in the plan

**Applying a chunk** when the user already edited inside it: the mapped range may have
grown/shrunk; replacement still targets the current mapped range (IntelliJ behaviour). If the
range collapsed to empty because the user deleted it, every side becomes `ignored` and the
buttons disappear.

**Conflicts, side by side** (plan §2 #33, IntelliJ `MergeConflictModel`): each side is applied or
ignored on its own. Applying a side replaces the block's current range, or appends after it when
the other side was applied before ("apply both": local text followed by remote text, the
IntelliJ default; the user edits from there). Applying a side while the other side's lines are
empty resolves the whole conflict.

**Bulk apply**: one transaction containing all `LocalOnly` (or `RemoteOnly`) + `BothSame`
`Pending` chunks, built back-to-front so earlier ranges are not invalidated — or simpler and
correct: build with `state.changes([...])` which takes original-space ranges and composes
them. One undo step.

**Scroll anchors**: for pane pair (A, B) the anchor list is
`[(0,0)] + for each chunk: (A.start, B.start), (A.end, B.end) + (A.lines, B.lines)` in
_pixel_ coordinates via `lineBlockAt(line).top/bottom`; interpolate linearly inside each
segment. Center-pane anchors use the current mapped chunk ranges, so they stay correct after
edits. Collapsed unchanged runs (plan §2 #63) need no extra anchors: `lineBlockAt` sees each run's
inline replace as one 20 px line, and a run hidden at the same step shows the same height in every
pane that hides it (kept lines on both ends plus the wave line), so the segment between two chunk
anchors stays a pure offset; a pane whose run hides nothing at that step stretches linearly, as
unequal runs always did.

**Language detection** (plan §2 #29): in `editor/`, from the file name of `FileMergeData.path`
(basename) through `@codemirror/language-data`'s own table; the grammar loads on demand the first time
a file of that language opens, and the three panes are recoloured when it arrives. No language in the
IPC; Rust does not know languages. Unknown → no highlighting.

---

## 7. Toolchain

### Rust

- edition 2024, pinned stable via `rust-toolchain.toml`.
- Workspace `[lints]`: `clippy::pedantic = warn`, `clippy::unwrap_used/expect_used/panic = deny`,
  `clippy::wildcard_enum_match_arm = deny`, `clippy::disallowed_methods` (per crate in
  `clippy.toml`), `missing_docs = warn` on `merge-core` public items only, `unsafe_code = deny`
  (libraries `forbid`; the one exception is `src-tauri/src/start_environment.rs` `set_before_any_thread`, called only
  by the NVIDIA start-up guard and the macOS login-shell `PATH`, plan §2 #43, #210, checked by `arch-check`).
- `cargo nextest`, `insta` (goldens), `proptest` (invariants), `cargo-deny`, `tracing` for logs.
- deps: `imara-diff`, `thiserror`, `serde`, `specta` + `tauri-specta`, `tauri 2`, `tracing`;
  `serde_json` at run time only in `cli`, `settings` (plan §2 #57), `compare` (plan §2 #97), `review` (#117),
  `merge-requests` (glab's GraphQL answers, #131), `local-merge` (its record, #140) and `gitio` (GitLab's `message` in
  an HTTP answer, `glab/http.rs`, #181). Crates: merge-core, gitio,
  session, cli, conflict-repo (dev-only), settings, lsp-host, compare, range, review, pipe, agent, merge-requests,
  local-merge, src-tauri. `merge-requests` also takes `dom_query` 0.28 (parsing GitLab's description HTML) and `url`
  2.5 (resolving and serialising its addresses), both already in the app's build through tauri (#171).
- **Readable-by-a-Rust-beginner rules** (the product owner reads this code; cleverness is a
  defect): owned types at crate boundaries (`String`, `Vec<T>`, `PathBuf`); no lifetimes in
  public signatures beyond `&str`/`&[T]`/`&Path` parameters; a generic needs two concrete
  uses, a trait needs two implementations, else write the concrete thing; derive macros only
  (`serde`, `thiserror`, `specta`), no `macro_rules!`; iterator chains of at most three
  adapters, otherwise a `for` loop; no `Rc`/`RefCell`/`Arc` outside `src-tauri`'s `Mutex`es
  (`Merge` = the held `MergeSession` or none after an abort, #74; the language-server `Host`, plan §2 #70; the compare
  window's `TabStore`, #97; the range window's `ThreadStore` and send guard, #117; `AiState`, #110; the merge-request
  job pages a list handed out, #133; its run's merged pairs, #149; its picture shelf with the `Condvar` its askers wait on, #152; never held together; plus `yamt-merge-requests`' own `project.rs` `Remembered`, glab's login and project, #187) and `yamt-compare`'s `Arc<str>` columns (a reply's diff runs outside the
  store's lock without a copy, plan §2 #97); no async (git subprocesses and
  diffs are synchronous and fast; the language-server host uses std threads and channels).
  Per milestone the orchestrator writes `docs/walkthroughs/M<n>.md`: what was built and the
  handful of non-obvious Rust constructs, with the reason each was chosen.

### Frontend

- pnpm, Vite, Vue 3.5+, TypeScript strict + `noUncheckedIndexedAccess`,
  `exactOptionalPropertyTypes`, `verbatimModuleSyntax`; `vue-tsc --noEmit` for SFC types.
- **oxlint** with `oxlint-tsgolint` (`typeAware: true`): `no-restricted-imports` overrides (fences),
  `import/no-cycle`, `no-magic-numbers`, `no-console`, `func-style`, `no-explicit-any`,
  `no-non-null-assertion`, `consistent-type-assertions`, type-aware `switch-exhaustiveness-check`,
  `no-unnecessary-condition`, `strict-boolean-expressions`, `no-floating-promises`.
- **oxfmt** for all formatting incl. `.vue` (native script-block formatting), `sortImports` and
  `sortTailwindcss` enabled — import order and class order are formatter output, never a review topic.
- **ESLint** only with `eslint-plugin-vue`, only on `*.vue`, only `vue/*` rules (template safety,
  `define-macros-order`, `block-order`, type-based props/emits declarations, `require-typed-ref`; `vue/no-v-html` an
  error, pinned by `frontend/scripts/eslintRules.test.ts`, RK66). No typescript-eslint, no Prettier.
- `scripts/check-sfc-order.ts` (`@vue/compiler-sfc` + TS AST, ~60 lines) enforces §5.5 order.
- Vitest: node environment for `model/` and `connectors/`; **browser mode on WebKit**
  (`@vitest/browser` + Playwright `webkit`) for `editor/` tests that need layout
  (`lineBlockAt`, scroll sync). Fallback if Playwright WebKit won't run on Arch: jsdom for
  transaction-level tests, layout tests marked `@browser` and run manually in Epiphany.
- Bundled JetBrains Mono via `@fontsource`.

### `justfile` (the gate)

The file itself is the reference; this is its shape (verified at commit `588abc9`+):

```
check:          fmt-check clippy test deny bindings-check web-lint web-typecheck web-test web-unused arch-check golden sfc-order hooks-test
fmt-check:      pnpm -C frontend fmt:check && cargo fmt --all --check
clippy:         cargo clippy --workspace --all-targets -- -D warnings
test:           {{ hermetic_git }} cargo nextest run --workspace   (no user/system git config, RK19)
deny:           cargo deny check --warn unmaintained
bindings:       cargo run -p yamt-app --features bindings --bin export-bindings
bindings-check: export to target/ and `diff -u` against the committed frontend/src/ipc/bindings.ts
web-*:          delegate to the package scripts in frontend/package.json (lint, typecheck, test, unused, sfc-order); `unused` = exports nobody imports
arch-check:     scripts/arch-check.sh — gitio ↛ merge-core; merge-core ↛ serde_json/tokio/tauri; no std::{fs,process} in merge-core
golden:         yamt-cli golden run — every tests/golden case still produces its committed expected.json
hooks-test:     node:test over .omp/hooks/test/*.test.ts (the agent safety hooks are code)
golden-update:  rewrites expected.json (orchestrator only, PM4); golden-show <case>, golden-repo <case> <dir> for the PhpStorm comparison
dev-web / dev-app / smoke-cli (classify on the window's sample) as before
```

Implementers run their own layer's commands while working; the integrated `just check` runs
once per feature, by the verifier, alone, on the merged tree. Nothing in `check` may pass by skipping.

---

## 8. Testing strategy per layer

| layer                   | kind                                                                                                                                                                                                                                                            | oracle                                                                                                                               |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| `merge-core`            | proptest invariants (§3.1), insta goldens                                                                                                                                                                                                                       | `git merge-file -p` for conflict-free triples (run from the `cli` test crate so core stays pure); PhpStorm by human, once per golden |
| `gitio`                 | integration, real git in tempdir                                                                                                                                                                                                                                | git's own index after each operation (`ls-files -u`, `cat-file`)                                                                     |
| `session`               | integration with a scripted conflict repo                                                                                                                                                                                                                       | reset ⇒ `ls-files -u` identical to before `finish`; finish ⇒ stage 0 only, worktree bytes == result (CRLF preserved)                 |
| `model/`, `connectors/` | Vitest unit, numbers only                                                                                                                                                                                                                                       | hand-computed expectations                                                                                                           |
| `editor/`               | Vitest `node` on `EditorState` (mapping, undo of ranges, decorations per pane; later apply → undo restores text **and** status, bulk apply is one undo step, CRLF `resultText()`); layout only in WebKit smoke (`*.browser.test.ts` project cannot launch here) | assertions on `EditorState`; hand failing-path proofs (not mutated)                                                                  |
| `ui/`                   | Vitest `node`: store actions against a fake `ChunkSource` (later open wins, failed load keeps the file)                                                                                                                                                         | hand-written expectations; manual smoke in Epiphany with the fixture source                                                          |
| end-to-end              | manual: M2 on a 16-file real merge, M3 on macOS                                                                                                                                                                                                                 | human                                                                                                                                |

Explicitly not tested: wiring, Vue templates, Tauri command plumbing (covered by M2 smoke).

Test strength: `just mutants <base>` mutates the lines changed since `<base>` (cargo-mutants for
Rust, StrykerJS with `--ignoreStatic` for the `node` Vitest project) and lists surviving mutants;
the orchestrator runs it after each slice, beside the reviews, and the verifier once per feature
as confirmation, outside `check` (`skill://verification` VF7). `editor/` (WebKit project) is not
mutated and keeps hand failing-path proofs.

---

## 9. Milestones → slices

A _slice_ is one agent task: single owner, disjoint files, fixed contract, observable
acceptance. Ordering within a milestone = dependency order; slices on the same row run in
parallel.

**M0 — Rust, headless**

| #    | slice                                                                                                     | owner     | files                                                             | acceptance                                                                                                                                             |
| ---- | --------------------------------------------------------------------------------------------------------- | --------- | ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 0.0  | walking skeleton: workspace, crates (empty), justfile, lints, deny, CI, pnpm scaffold, `just check` green | 1 agent   | everything (only time one agent owns the whole tree)              | `just check` passes on empty crates                                                                                                                    |
| 0.1  | `merge-core` types + `compute_chunks` + proptests                                                         | rust-impl | `crates/merge-core/**`                                            | invariants §3.1 green; 5 synthetic triples match hand-written expected chunks (Rust literals; the `expected.json` form arrives with `classify` in 0.3) |
| 0.1' | `gitio`                                                                                                   | rust-impl | `crates/gitio/**`                                                 | integration tests incl. add/add, CRLF                                                                                                                  |
| 0.2  | `session`                                                                                                 | rust-impl | `crates/session/**`                                               | finish/reset round-trip test                                                                                                                           |
| 0.3  | `cli` classify/scan/golden/fixture + `git merge-file` cross-check; `session::merge_data`                  | rust-impl | `crates/cli/**`, `crates/session/src/**`                          | golden tooling tested on synthetic cases; RK13 cross-check proptest green                                                                              |
| 0.3' | 10 real goldens from public TS/TSX/Vue projects + `scripts/golden-repo.sh`                                | rust-impl | `tests/golden/**` (not `expected.json`), `scripts/golden-repo.sh` | cases committed with attribution; `just golden` green; owner's PhpStorm comparison deferred to the window (M1, after strips)                           |

**M1 — frontend in a browser, fixture JSON**

| #   | slice                                                                            | files                                                                      | acceptance                                                                                                   |
| --- | -------------------------------------------------------------------------------- | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| 1.0 | `ipc/` interface + fixture source + bindings pipeline; store + file list         | `frontend/src/ipc/**`, `src-tauri/src/**`, `frontend/src/ui/**`, `main.ts` | `just bindings-check` + `fixtures-check` green; the 10 fixtures listed and opened in WebKit                  |
| 1.1 | `editor/internal/chunkField.ts` + chunk colours; `FileMergeData` seam            | `frontend/src/editor/**`, `ui/MergeView.vue`, `ui/useMergeController.ts`   | mapping tests; chunk colours visible in all three panes                                                      |
| 1.2 | `connectors/` geometry + `strips.ts` + `scrollSync.ts` (the novel part)          | `frontend/src/connectors/**`, `frontend/src/editor/**`, `ui/MergeView.vue` | band paths tested on numbers; Epiphany screenshot of 3 panes + bands; drift ≤ 1 line                         |
| 1.4 | apply: gutter, chunk status + undo, bulk apply, dismiss; toolbar, counts, finish | `frontend/src/editor/**`, `frontend/src/ui/**`                             | apply/undo + one-undo-step bulk apply tests; fixture merge completed in Epiphany; `finishFile` logs the text |

(Re-cut during M1: store and file list moved into 1.0; `apply.ts` moved from 1.1 to 1.4, the
first slice with a caller; 1.1' connectors folded into 1.2, their only user; toolbar, counts and
finish from 1.3 into 1.4.)

**M2 — Tauri shell**: 2.0 commands + state + error enum; 2.1 `TauriChunkSource`; 2.2 sidebar
reset/finish wired; 2.3 exit code + `--repo`. Acceptance: a real 16-file merge resolved,
`git status` clean of unmerged paths, reset of a resolved file restores markers.

**M3 — hardening**: DMABUF guard, font bundling, macOS build, startup measurement script.
**M4**: `gmt` function.

---

## 10. Open product questions (for the product owner; the technical consequence is spelled out)

Technical detail decisions (type shapes, library picks, algorithms) are made by the orchestrator
and recorded in `docs/plan.md` §2 with rationale. Questions to the human are phrased as
product or codebase consequences. Current open ones:

1. **How aggressively should nearby edits be grouped into one chunk?** Tight grouping (gap 0–1)
   shows more, smaller chunks with finer-grained accept buttons; loose grouping (gap 3+) shows
   fewer, larger chunks that are easier to scan but force all-or-nothing on neighbouring
   changes. The goldens compared against PhpStorm will decide; default starts at 1.
2. **"Apply both" on a conflict: your side's text first, then theirs?** That is IntelliJ's
   order and what muscle memory expects; the alternative (theirs first) is only better when
   merging upstream into a feature branch. Default: local then remote.
3. ~~Files the tool cannot show in v0~~ — answered 2026-10-10: two buttons in the middle pane in
   v0 (plan §2 #36).
4. ~~After the last file is finished, close or stay open~~ — answered 2026-10-10: stays open,
   resolved files can be reopened, the top bar says everything is resolved (plan §2 #37).
