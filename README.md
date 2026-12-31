<p align="center">
  <img src="assets/icon.png" alt="Teak icon" width="128">
</p>

<h1 align="center">Teak</h1>

<p align="center">A fast, native text editor for macOS.</p>

[![Latest release](https://img.shields.io/github/v/release/ernilambar/teak?label=release&color=blue)](https://github.com/ernilambar/teak/releases/latest)
[![CI status](https://img.shields.io/github/actions/workflow/status/ernilambar/teak/lint.yml?branch=main&label=CI)](https://github.com/ernilambar/teak/actions/workflows/lint.yml)
[![Supported platforms](https://img.shields.io/badge/platform-macOS%2015%2B-blue?logo=apple)](docs/install.md)
[![License](https://img.shields.io/github/license/ernilambar/teak?label=license&color=blue)](LICENSE)

## Screenshot

![Screenshot](screenshot.png)

## Features

- Tabs and syntax highlighting
- File explorer sidebar with git status marks
- Changed lines marked in the editor gutter while you type, before saving
- Git branch, with ahead/behind counts, in the status bar
- Watches open folders, so changes made by other programs show up on their own
- Drag files and folders in from Finder; hold Option to open them in a new window
- Command palette (`Cmd+Shift+P`), ranked the same way as Quick Open
- Quick Open (`Cmd+P`) to fuzzy-find files, by file name or by path
- Open Recent (`Ctrl+R`) to jump back to a recent folder or file
- Custom keybindings in `keybindings.json`, in VS Code's format
- Find and Replace in Files (`Cmd+Shift+F`), with regex and globs
- Markdown preview (`Cmd+Shift+V`)
- Image viewer for PNG, JPEG, GIF, WebP, BMP, TIFF and ICO — fitted to the pane,
  `Cmd`-scroll to zoom, double-click to toggle fit and actual size
- Restores your tabs and folders on relaunch
- `teak` command to open files from the terminal
- Light, dark, and system themes

## Requirements

macOS 15 or later on Apple Silicon (M1 or newer).

## Install

Install with [Homebrew](https://brew.sh):

```sh
brew tap ernilambar/tap
brew trust ernilambar/tap
brew install --cask ernilambar/tap/teak
```

This installs the app into `/Applications`.

## Docs

- [Keyboard shortcuts](docs/keymaps.md)
- [Custom keybindings](docs/keybindings.md)
- [Install options](docs/install.md)
- [Color schemes](docs/themes.md)

## Contributing

Bug reports and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) to
build it from source.

## License

[MIT](LICENSE) © Nilambar Sharma ([nilambar.net](https://nilambar.net/))
