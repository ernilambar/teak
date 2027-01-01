# AGENTS.md

Guidance for AI coding agents (Claude, Cursor, Copilot, Codex) working in this repository.

## Overview

This project is a text editor written in Rust. It builds its UI with
[GPUI Kit](https://gpui-kit.com) (`gpui-kit`), which bundles GPUI, GPUI Base, and GPUI
Component, and uses `ropey` plus `tree-sitter` for text buffering and syntax parsing.

## Setup

Requirements: Rust 1.100 or later, macOS 15 or later, and Xcode Command Line Tools.

```sh
git clone git@github.com:ernilambar/teak.git
cd teak
xcode-select --install
rustup component add rustfmt clippy
cargo build
```

`cargo build` fetches and compiles all dependencies. The first build compiles GPUI and is
slow; later builds are fast.

## Commands

Run every command from the repository root.

- Build: `cargo build`
- Release build: `cargo build --release`
- Test: `cargo test`
- Lint: `cargo clippy --all-targets -- -D warnings`
- Format: `cargo fmt`
- Format check: `cargo fmt --check`
- Markdown format: `npx prettier@3 --write "**/*.md"` after editing any Markdown file
- Typecheck: `cargo check`
- Run the app: `cargo run`
- Perf budgets: `cargo test --release bench_ -- --ignored --nocapture`
- Run and restart on save: `bacon run`
- Install bundle to `/Applications` and relaunch: `./scripts/dev.sh [--release]`

`cargo run` opens a native window and needs a graphical macOS session; do not rely on it
in headless environments.

## Conventions

- Use `gpui-kit` as the only UI dependency. Import GPUI via `use gpui_kit::*;` and
  components via `gpui_kit::component`. Do not add `gpui` or `gpui-component` directly —
  the kit pins their versions together. `objc2`, `objc2-app-kit`,
  `objc2-foundation` and `dispatch2` are the one exception: `print.rs` links them
  for the native print panel, which GPUI does not provide. Keep them on the
  versions gpui-pre already uses so no second copy of the bindings is built.
- Bring element helper traits into scope: `use gpui_kit::base::StyledExt as _;` for
  `.h_flex()` / `.v_flex()`, and `use gpui_kit::component::ActiveTheme as _;` for
  `cx.theme()`.
- Never edit `Cargo.lock` by hand; regenerate it with a `cargo` command.
- Module layout: `main.rs` (entry, actions, keybindings) and `app/`, which is one
  coordinator type plus five state groups. `TeakApp` holds `focus_handle` and one
  field per group — `Workspace` (`app/workspace.rs`), `TabSet` (`app/tabs.rs`),
  `Overlays` (`app/overlays.rs`), `Chrome` (`app/chrome.rs`), `SettingsState`
  (`app/preferences.rs`) — and keeps every method that takes a `cx`/`Window`, since a
  plain field has no `Context`. A group's fields are private to its own module: callers
  go through methods, and each group needs a `new()` because `mod.rs` cannot initialize
  private fields. Leaf records (`OpenTab`, `TreeRow`, `Settings`) keep `pub(super)`
  fields so rendering can read them directly. `app/changes.rs`, `files.rs`, `editor.rs`,
  `find_in_files.rs`, `picker.rs`, `quick_open.rs` and `ui.rs` hold further `impl TeakApp`
  orchestration blocks; GPUI-free helpers live in `cli.rs`, `git.rs`, `language.rs`,
  `paths.rs`, `search.rs`, `session.rs`, `settings.rs`, `update.rs`, `watcher.rs` and
  `workspace_file.rs`, and the AppKit printing wrapper in `print.rs`. `windows.rs` holds
  app-level window coordination: the live-window registry, the shared recent list, the one
  `session.json` writer, and the bootstrap every new or restored window goes through. Add a
  new module only once a feature is large enough to justify the boundary.
- A file and the tab showing it are separate types. `Document` (`app/document.rs`) owns
  the buffer (`Entity<EditorState>`), path, title, language, on-disk format, dirty flag and
  the disk-conflict bookkeeping; `OpenTab` (`app/tabs.rs`) is a view that owns only the
  preview, the Find Results rows and its subscriptions. Put file state and disk-state
  transitions on `Document`, not on the tab. A second view of the same path would share
  this document and its `EditorState` — and therefore its caret — because the engine has no
  buffer below that entity yet, so paths are deduplicated within a window instead.
- There is one picker overlay (`app/picker.rs`), not one per list. The command
  palette, quick open and Open Recent share its surface, focus handoff and
  dismissal; they differ only in `PickerKind` and the rows they build. A new
  list chooser is a kind plus a row builder, never a second overlay.
- `keybindings.json` is VS Code-shaped (`[{ "key": "cmd+shift+p", "command": "…" }]`,
  comments and trailing commas allowed) and is applied at startup by
  `keymap::bind_keys_with`. A command is named by its palette label or its bare
  action name (`ToggleSidebar`); a leading `-` removes its chords. The tests bind
  with no overrides, so results never depend on the machine's file.
- Performance budgets live in `app/bench.rs` as ignored tests (see `docs/performance.md`).
- Every user-invokable command is declared once in `commands.rs`: label, action,
  chords, menu placement, palette placement and search keywords. The menu bar, the
  command palette and the keymap are all derived from that table, so a new command
  means one row there plus its type in `actions!` and its handler — not three
  separate lists that can drift. Two things stay hand-written: each menu's `Entry`
  skeleton, because the menu bar also shows gpui-kit's own actions and two
  hand-written surfaces (a command's cluster number picks its slot there), and the
  handler registration, because GPUI dispatches by concrete type.
  The table holds `Box<dyn Action>`, which does not satisfy `KeyBinding::new`'s or
  `MenuItem::action`'s `impl Action` bound, so `commands.rs` builds those through
  `KeyBinding::load` and the `MenuItem::Action` variant directly — both public, but
  lower-level than the ergonomic constructors.
- `session.json` (app-written state) and `settings.json` (user-authored preferences) both
  live in `paths::support_dir()`. `session.json` holds one entry per open window, the tab
  set parked under each workspace file, and the shared recent list; only `windows.rs` writes
  it. A workspace's own file (`.teak-workspace`, see `workspace_file.rs`) holds just its
  folders and is written only by Save Workspace As, so it stays safe to commit; a window
  records which one it shows and parks its tabs under that path. The app writes
  `settings.json` only
  to create a starter file or to record a choice made from the Settings overlay or a view
  toggle. Each write is a surgical `section.key` update that never rewrites unrelated keys.
  Group new settings keys by area (`editor.*`, `ui.*`, `files.*`). `files.exclude`
  hides matching paths from the tree, Quick Open and Find in Files, and defaults to
  version-control metadata plus `.DS_Store` and `Thumbs.db`; `search.exclude` adds
  search-only patterns on top. An empty `files.exclude` shows everything.
  `files.auto_reveal` (on by default) expands and selects the active tab's file in the tree
  when tab focus changes, scrolling only when its row is off screen; a hidden sidebar stays
  hidden. `editor.ligatures` is off by default and must stay that way until
  `gpui-fast`'s `LineLayout` carries a cluster map: the layout keeps one byte index per
  glyph, so a pair the font joins into one glyph leaves the caret nowhere to sit between
  its two characters. The setting is applied as `liga`/`clig`/`calt`, and "off" sends
  `0` for all three rather than leaving the font alone, because fonts such as Helvetica
  ligate `fi` by themselves. CoreText honours `liga`/`clig` there but ignores the `calt`
  tag, and every programming font (Fira Code, JetBrains Mono) draws its programming
  ligatures from `calt`, so "off" cannot unjoin them: only the AAT pair (type 36,
  selector 1) does, and `FontFeatures` cannot express an AAT pair. A real off switch for
  those faces therefore needs a `gpui-fast-apple` change, not a teak one.
  `editor.cursor_width` (points, 1–4, default 2) and `editor.cursor_blink` (on by
  default) are application-wide, not per tab: the width is the `vendor/gpui-base` caret
  global and the blink policy is the theme's, so they also reach the palette, Quick Open
  and the search field. Both are applied by `theme::apply_cursor`, from startup, from
  every theme apply, and from `apply_editor_options_to_all` when the overlay changes one.
- `vendor/gpui-base` is gpui-base with `patches/gpui-base.patch` applied, wired in through
  `[patch.crates-io]`. The patch is three things and nothing else: `selected_ranges()`
  (read every selection; upstream `add_selection` covers adding them), the
  application-wide caret width (`input::cursor_width` / `set_cursor_width`), which
  upstream hardcodes at one pixel, and the caret height, which upstream keeps at 85% of
  the line box and this makes the full line box, as VS Code draws it. Changed-line bars
  come from gpui-base's own `GutterDecorationCollection`, created per document and fed
  byte ranges from `git::gutter_ranges` by `app/mod.rs`, which also supplies the colors.
  The caret width is a global of its own rather than a `Theme` field, because the styled
  layer replaces that theme wholesale on every projection;
  `theme::apply_cursor` is what sets it, from `editor.cursor_width`.
  Never edit `vendor/` without regenerating the patch: `./scripts/vendor-gpui-base.sh
--diff`. After bumping `gpui-kit`, run `cargo fetch`, then
  `./scripts/vendor-gpui-base.sh <version>` with the gpui-base version from `Cargo.lock`;
  a version mismatch makes Cargo ignore the patch. If the patch no longer applies, re-add the
  change by hand in the fresh copy and run `--diff`.
- Performance is a contract. Budgets live in `src/app/bench.rs` as ignored tests and
  are documented in `docs/performance.md`. A change that regresses a ceiling does not
  land; if a ceiling must move, update the doc in the same change.
- Source control is read-only. The sidebar shows one `SidebarView` at a time (Explorer or
  Changes), picked from the status-bar switch; `app/changes.rs` lists what `git status`
  reported and opens a generated diff tab (`OpenTab::diff`) per path. Generated tabs
  (`OpenTab::generated()`: Find Results and diffs) are read-only and never saved, moved or
  restored. `git.rs` never writes to a repository.
- Raster images open as view-only tabs (`OpenTab::raster`), never as text: `read_file`
  detects them by extension, the tab shows `Preview::Image`, and save/move/duplicate
  paths refuse them. View state (zoom/fit) lives on the tab, not the document.
  `imagesize` reads only the header for the pixel dimensions shown in the status bar.
- The app targets macOS. Do not add per-OS `cfg` branches.

## Releasing

`version` in `Cargo.toml` is the single source of truth. The About dialog, `--version`
output, and the bundle's `Info.plist` read it at build time; never hardcode a version
anywhere else.

`CHANGELOG.md` is managed with [flatlog](https://github.com/ernilambar/flatlog) 3.x and
is the only source of GitHub release bodies. Bullets are flat, prefixed `Added:`,
`Changed:` or `Fixed:`, grouped in that order under each version header, and the text
after the prefix starts with a capital letter or a backticked name. Record user-facing
changes with `npx --yes @nilambar/flatlog@3.4.0 bullet "Added: ..."`.

To release a new version:

1. Bump `version` in `Cargo.toml`.
2. Run `cargo update -p teak` so `Cargo.lock` picks up the new version (do not edit it
   by hand).
3. Promote the unreleased changelog block and validate it:
   `npx --yes @nilambar/flatlog@3.4.0 release X.Y.Z`, then
   `npx --yes @nilambar/flatlog@3.4.0 validate X.Y.Z`.
4. If the year changed, update `copyright` under `[package.metadata.bundle]`.
5. Pass the quality gate and report the changes.
6. After tagging and publishing, start the next block with
   `npx --yes @nilambar/flatlog@3.4.0 next`.

The maintainer tags `vX.Y.Z` and pushes it; the tag must match the `Cargo.toml` version
exactly. `.github/workflows/release.yml` then validates the changelog, builds, ad-hoc
signs, and publishes `Teak-macos-arm64.zip` with the changelog notes to a GitHub
Release. Do not rename that asset: `scripts/install.sh` downloads it by name.

## Quality gate

Before declaring any task complete, run these in order and confirm every one exits 0:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build
npx prettier@3 --check "**/*.md"
```

A future-incompatibility warning from the transitive `block` crate is expected and is not
a failure. If any command fails, fix the cause and rerun the full sequence. Do not run
`git add` or `git commit` unless explicitly asked; report uncommitted work instead.
