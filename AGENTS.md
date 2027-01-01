# AGENTS.md

## Overview

This project is a text editor written in Rust: UI via [GPUI Kit](https://gpui-kit.com) (`gpui-kit`),
text buffering and syntax parsing via `ropey` and `tree-sitter`.
[GPUI Kit](https://gpui-kit.com) (`gpui-kit`, which bundles GPUI, GPUI Base and GPUI
Component), text buffering and syntax parsing via `ropey` and `tree-sitter`.

## Setup

Requires Rust 1.100 or later, macOS 15 or later, and Xcode Command Line Tools.

```sh
xcode-select --install
rustup component add rustfmt clippy
cargo build
```

## Commands

- Build: `cargo build`; release: `cargo build --release`; typecheck: `cargo check`
- Test: `cargo test`; lint: `cargo clippy --all-targets --locked -- -D warnings`
- Format: `cargo fmt`; format check: `cargo fmt --check`
- Markdown format: `npx prettier@3 --write "**/*.md"` after editing any Markdown file
- Run the app: `cargo run` — needs a graphical macOS session; do not rely on it headless
- Perf budgets: `cargo test --release bench_ -- --ignored --nocapture` (release build, quiet machine)
- Run and restart on save: `bacon run` (install: `cargo install bacon`)
- Bundle: `./scripts/dev.sh [--release]` installs to `/Applications` and relaunches (needs
  `cargo install cargo-bundle`; replaces the app, kills the running copy; bundle-only: `teak` command,
  Finder's Open With, LaunchServices). `./scripts/bundle.sh` builds without installing; icon: `python3 scripts/make-icon.py`

## Conventions

- `gpui-kit` is the only UI dependency: `use gpui_kit::*;` for GPUI, `gpui_kit::component` for components,
  `use gpui_kit::base::StyledExt as _;` (`.h_flex()`/`.v_flex()`) and `use gpui_kit::component::ActiveTheme as _;`
  (`cx.theme()`) in scope. Never add `gpui`/`gpui-component` directly (the kit pins their versions). Exception:
  `print.rs` links `objc2`, `objc2-app-kit`, `objc2-foundation`, `dispatch2` for the print panel, on gpui-pre's versions.
- Never edit `Cargo.lock` by hand (regenerate with a `cargo` command); the app targets macOS — no per-OS `cfg` branches.
- Module layout: `main.rs` (entry, actions, keybindings) and `app/`. `TeakApp` holds `focus_handle` plus one field
  per state group — `Workspace`, `TabSet`, `Overlays`, `Chrome`, `SettingsState` (`app/workspace.rs`, `tabs.rs`,
  `overlays.rs`, `chrome.rs`, `preferences.rs`) — plus every method taking `cx`/`Window`. Group fields stay private
  to their module (callers use methods; each group needs a `new()`); leaf records (`OpenTab`, `TreeRow`,
  `Settings`) keep `pub(super)` fields for rendering. Further `impl TeakApp` orchestration in `app/` (changes,
  files, editor, find_in_files, picker, quick_open, ui); GPUI-free helpers in `cli.rs`, `git.rs`, `language.rs`,
  `paths.rs`, `search.rs`, `session.rs`, `settings.rs`, `update.rs`, `watcher.rs`, `workspace_file.rs`; printing
  in `print.rs`; window coordination in `windows.rs`. Add a module only once a feature justifies the boundary.
- `Document` (`app/document.rs`) owns file state — buffer (`Entity<EditorState>`), path, title, language, on-disk
  format, dirty flag, disk-conflict bookkeeping; `OpenTab` (`app/tabs.rs`) is a view — preview, Find Results rows,
  subscriptions. Put file and disk-state transitions on `Document`, not the tab; paths dedupe within a window.
- One picker overlay (`app/picker.rs`) for all lists — command palette, quick open and Open Recent share it,
  differing only in `PickerKind` and row builders. A new chooser is a kind plus a row builder, never a second overlay.
- `keybindings.json` is VS Code-shaped (`[{ "key": "cmd+shift+p", "command": "…" }]`, comments and trailing commas
  allowed), applied by `keymap::bind_keys_with`; commands are named by palette label or bare action name, a leading
  `-` removes chords; tests bind with no overrides (never depend on the machine's file).
- Every user-invokable command is declared once in `commands.rs` (label, action, chords, menu and palette placement,
  keywords); menu bar, palette and keymap derive from that table — a new command is one row plus its `actions!` type
  and handler. Hand-written: each menu's `Entry` skeleton and handler registration (GPUI dispatches by concrete type;
  build with `KeyBinding::load` and `MenuItem::Action`).
- State lives in `paths::support_dir()`: `session.json` (one entry per open window, tab sets parked under each
  workspace file, shared recents; only `windows.rs` writes it) and `settings.json`; `.teak-workspace`
  (`workspace_file.rs`) holds just a workspace's folders, is written only by Save Workspace As, and is safe to
  commit (a window records which one it shows and parks its tabs there). Write `settings.json` only for a starter
  file or a Settings-overlay/view-toggle choice, as a surgical `section.key` update; group new keys by area
  (`editor.*`, `ui.*`, `files.*`). `files.exclude` hides paths from tree, Quick Open and Find in Files (default:
  version-control metadata, `.DS_Store`, `Thumbs.db`; empty shows everything); `search.exclude` adds search-only
  patterns; `files.auto_reveal` (on) expands and selects the active tab's file on tab focus change (a hidden
  sidebar stays hidden).
- `editor.ligatures` must stay off until `gpui-fast`'s `LineLayout` carries a cluster map: "off" sends `0` for
  `liga`/`clig`/`calt` (some fonts ligate `fi` alone; CoreText ignores `calt`, where programming fonts ligate), and
  the AAT pair that would unjoin them is not expressible in `FontFeatures` — the fix is `gpui-fast-apple`'s.
- `editor.cursor_width` (points, 1–4, default 2) and `editor.cursor_blink` (on) are application-wide — the width
  is the `vendor/gpui-base` caret global, the blink policy the theme's; `theme::apply_cursor` applies both at
  startup, on every theme apply, and from `apply_editor_options_to_all`.
- `vendor/gpui-base` is gpui-base with `patches/gpui-base.patch` applied via `[patch.crates-io]`; the patch is exactly
  `selected_ranges()`, the caret-width global (upstream: one pixel), and full-line-box caret height (upstream: 85%);
  changed-line bars come from gpui-base's `GutterDecorationCollection`, fed by `app/mod.rs` from `git::gutter_ranges`.
  Never edit `vendor/` without regenerating (`./scripts/vendor-gpui-base.sh --diff`); after bumping `gpui-kit`:
  `cargo fetch`, then `./scripts/vendor-gpui-base.sh <version>` with the gpui-base version from `Cargo.lock` (mismatch
  → Cargo ignores the patch); if it no longer applies, re-add by hand, run `--diff`.
- Performance is a contract: a change that regresses a budget ceiling does not land, and a
  ceiling move updates `docs/performance.md` in the same change.
- Source control is read-only: one `SidebarView` at a time (Explorer or Changes, status-bar switch); `app/changes.rs`
  lists `git status` and opens a generated diff tab per path; generated tabs (`OpenTab::generated()`: Find Results,
  diffs) are read-only — never saved, moved or restored; `git.rs` never writes to a repository.
- Raster images open as view-only tabs (`OpenTab::raster`), never as text: `read_file` detects by extension, the tab
  shows `Preview::Image`, save/move/duplicate refuse them; zoom/fit lives on the tab; `imagesize` reads only the header.

## Quality gate

Run in order; every command must exit 0:

```sh
npx prettier@3 --check "**/*.md" && cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings && cargo test && cargo build
```

A future-incompatibility warning from the transitive `block` crate is expected, not a failure. If a command fails, fix
the cause and rerun the full sequence. Do not run `git add`/`git commit` unless explicitly asked.
