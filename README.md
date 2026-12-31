<p align="center">
  <img src="assets/icon.png" alt="Teak icon" width="128">
</p>

<h1 align="center">Teak</h1>

<p align="center">A fast, native text editor for macOS.</p>

<p align="center">
  <a href="https://github.com/ernilambar/teak/releases/latest"><img src="https://img.shields.io/github/v/release/ernilambar/teak?label=release&color=blue" alt="Latest release"></a>
  <a href="https://github.com/ernilambar/teak/actions/workflows/lint.yml"><img src="https://img.shields.io/github/actions/workflow/status/ernilambar/teak/lint.yml?branch=main&label=CI" alt="CI status"></a>
  <a href="docs/install.md"><img src="https://img.shields.io/badge/platform-macOS%2015%2B-blue?logo=apple" alt="Supported platforms"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/ernilambar/teak?label=license&color=blue" alt="License"></a>
</p>

<p align="center">
  <img src="screenshot.png" alt="Screenshot" width="100%" style="max-width: 900px; height: auto;">
</p>

## Features

- Tabs and syntax highlighting
- File explorer sidebar with git status marks
- Command palette (`Cmd+Shift+P`), ranked the same way as Quick Open
- Quick Open (`Cmd+P`) to fuzzy-find files, by file name or by path
- Custom keybindings in `keybindings.json`, in VS Code's format
- Find and Replace in Files (`Cmd+Shift+F`), with regex and globs
- Markdown preview (`Cmd+Shift+V`)
- Image viewer for common formats, with zoom and fit controls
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

See [CONTRIBUTING.md](CONTRIBUTING.md) to build from source.

## License

[MIT](LICENSE) © Nilambar Sharma ([nilambar.net](https://nilambar.net/))
