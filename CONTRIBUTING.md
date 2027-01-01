# Contributing

Contributions are welcome from anyone — bug reports, fixes, documentation, and feature
work. See [AGENTS.md](AGENTS.md) for setup, commands, conventions and the quality gate.

## Who can contribute

Anyone. The project is maintained by [Nilambar Sharma](https://nilambar.net/)
([@ernilambar](https://github.com/ernilambar)), but external contributions are encouraged.
If you are planning a larger change, open an issue to discuss the approach first so we can
agree on the direction before you write code.

Report bugs through [GitHub Issues](https://github.com/ernilambar/teak/issues) — include
the Teak version, the macOS version, and steps to reproduce.

## Open a pull request

1. Branch off `main` (fork first if you lack write access).
2. Make your changes and pass the quality gate from [AGENTS.md](AGENTS.md).
3. Open a pull request explaining what changed and why, and mention anything you could not
   verify locally.

## Release

Maintainers only. `version` in `Cargo.toml` is the single source of truth: the About
dialog, `--version` output, and the bundle's `Info.plist` read it at build time, so never
hardcode a version anywhere else.

1. Bump `version` in `Cargo.toml`, then run `cargo update -p teak` so `Cargo.lock` picks
   up the new version (do not edit it by hand).
2. Record user-facing changes in `CHANGELOG.md`, which is managed with
   [flatlog](https://github.com/ernilambar/flatlog) 3.x and is the only source of GitHub
   release bodies. Bullets are flat, prefixed `Added:`, `Changed:` or `Fixed:`, grouped in
   that order under each version header, and the text after the prefix starts with a
   capital letter or a backticked name:
   `npx --yes @nilambar/flatlog@3.4.0 bullet "Added: ..."`.
3. Promote the unreleased changelog block and validate it:
   `npx --yes @nilambar/flatlog@3.4.0 release X.Y.Z`, then
   `npx --yes @nilambar/flatlog@3.4.0 validate X.Y.Z`.
4. If the year changed, update `copyright` under `[package.metadata.bundle]`.
5. Pass the quality gate and report the changes.
6. Tag `vX.Y.Z` and push it; the tag must match the `Cargo.toml` version exactly.
7. `.github/workflows/release.yml` then validates the changelog, builds, ad-hoc signs, and
   publishes `Teak-macos-arm64.zip` with the changelog notes to a GitHub Release. Do not
   rename that asset: `scripts/install.sh` downloads it by name.
8. Start the next block with `npx --yes @nilambar/flatlog@3.4.0 next`.

## Resources

- [GPUI Kit documentation](https://gpui-kit.com/docs/)
- [GPUI Kit component catalog](https://gpui-kit.com/component)
