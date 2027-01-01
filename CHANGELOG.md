# Changelog

## 0.2.10 - 2026-12-01

- Changed: Upgrade GPUI Kit to 0.12
- Changed: Update the app tagline and trim CI work

## 0.2.9 - 2026-11-03

- Added: Caret width and blink settings
- Changed: Match VS Code caret height
- Changed: Upgrade GPUI Kit to 0.9.0 and use its gutter decorations
- Fixed: Save files atomically and resolve CLI and workspace paths
- Fixed: Save, rename and session edge cases
- Fixed: Keep broken workspace bindings and dedupe symlinked tabs
- Fixed: Data-loss bugs in save and session flows

## 0.2.8 - 2026-10-29

- Added: Workspaces with commands, tab switching, restore and a window title
- Added: Active tab reveal in the explorer tree
- Changed: Replace file icons with Seti
- Changed: Disambiguate same-named tabs with their folder
- Changed: Hide `files.exclude` matches from the tree and index

## 0.2.7 - 2026-10-28

- Added: Read-only Changes view and diff tabs
- Added: Image viewer with zoom and pan
- Added: Preview tabs and custom keybindings
- Added: Fuzzy-ranked command palette and Open Recent
- Changed: Unify list overlays into one picker
- Changed: Split document state from tab views
- Changed: Improve performance across editing, scrolling and search
- Fixed: Flag deleted files on background tabs
- Fixed: CLI launch tab order and duplicates

## 0.2.6 - 2026-10-28

- Added: Folder drag and drop
- Fixed: Tab order
- Fixed: Git indicator

## 0.2.5 - 2026-10-27

- Added: Git status marks in the sidebar and file tree
- Added: Changed-lines indicator in the editor gutter
- Added: Branch and ahead/behind counts in the status bar
- Changed: Move Go to Line to Ctrl+G and Find Next to Cmd+G
- Changed: Upgrade GPUI Kit to 0.8.1
- Fixed: Detect deleted files

## 0.2.4 - 2026-10-26

- Added: Multiple windows
- Added: `--new-window` CLI flag
- Added: Convert case commands
- Fixed: Crash when opening the print panel
- Fixed: Print and find issues

## 0.2.3 - 2026-10-25

- Changed: Rearrange menu items

## 0.2.2 - 2026-10-25

- Added: Build information in the About dialog
- Changed: Update dependencies and assets
- Fixed: Command-line install and update check on Linux
- Fixed: Path validation
- Fixed: Notify when a preview is unavailable

## 0.2.1 - 2026-10-24

- Added: Windows and Linux release builds
- Changed: Require Rust 1.99
- Changed: Make menus and keybindings platform-neutral
- Changed: Draw the menu bar in-window without a native menu
- Changed: Upgrade GPUI Kit to 0.8.0
- Fixed: Cross-target tests and lint findings

## 0.2.0 - 2026-10-22

- Added: Find and replace
- Changed: Rename the app to Teak
- Changed: Refine deletion behavior and context menus
- Fixed: Sidebar issues
- Fixed: Syntax highlighting
- Fixed: Text encoding

## 0.1.11 - 2026-10-15

- Added: Fuzzy finder
- Changed: Update file handling and preferences
- Fixed: Tab index

## 0.1.10 - 2026-10-14

- Added: Sidebar position and width settings
- Changed: Update the tab bar and tab icons

## 0.1.9 - 2026-10-13

- Added: Multi-select
- Changed: Show settings default values
- Changed: Update the color scheme
- Fixed: Background color

## 0.1.8 - 2026-10-12

- Added: Multi-cursor editing
- Added: Image preview
- Added: Color schemes
- Changed: Update settings

## 0.1.7 - 2026-10-11

- Added: Preferences
- Added: Tab reordering
- Changed: Improve saving and remember the language selection
- Fixed: Encoding issue

## 0.1.6 - 2026-10-08

- Changed: Update sidebar settings
- Changed: Update the configuration file
- Changed: Update the color scheme

## 0.1.5 - 2026-10-07

- Added: File icons in tabs
- Changed: Shrink tab width

## 0.1.4 - 2026-10-07

- Added: Command palette
- Added: Image viewing
- Added: Keymap documentation and more key combinations
- Changed: Update font configuration and edit menu items
- Fixed: Tabs
- Fixed: Tree refresh
- Fixed: Update checker

## 0.1.3 - 2026-10-06

- Added: Close-all-tabs button
- Added: Tooltips
- Changed: Refine and squeeze tab layout
- Changed: Hide the empty tab bar
- Changed: Allow replacing a folder
- Changed: Update install instructions

## 0.1.2 - 2026-10-06

- Added: File tree context menu
- Added: Font weight setting
- Changed: Design the tab bar
- Changed: Update the About dialog and menu list
- Fixed: Dirty file detection
- Fixed: Right-click handling
- Fixed: Markdown rendering

## 0.1.1 - 2026-10-05

- Added: File icons
- Changed: Move the tab bar
- Changed: Update settings
- Fixed: Click count
- Fixed: Opening a folder

## 0.1.0 - 2026-10-05

- Initial release
