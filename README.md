<p align="center">
  <img alt="MoonTerm — The terminal, at full speed" src="./assets/moonterm-readme-hero-v2.png" width="900" />
</p>

<p align="center">
  <a href="https://github.com/zaorenn/moonterm/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/zaorenn/moonterm?style=flat-square&color=7aa2f7&labelColor=16161e" /></a>
  <a href="https://github.com/zaorenn/moonterm/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/zaorenn/moonterm?style=flat-square&color=9ece6a&labelColor=16161e" /></a>
  <a href="./LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-c0caf5?style=flat-square&labelColor=16161e" /></a>
</p>

<p align="center">
  <a href="https://github.com/zaorenn/moonterm"><strong>Download</strong></a> ·
  <a href="https://github.com/zaorenn/moonterm"><strong>Documentation</strong></a> ·
  <a href="https://github.com/zaorenn/moonterm/releases"><strong>Releases</strong></a> ·
  <a href="./CONTRIBUTING.md"><strong>Contribute</strong></a>
</p>

MoonTerm is a fast, native terminal for macOS, Linux, and Windows. It combines GPU-accelerated rendering with the terminal workflows you use every day—tabs, splits, search, tasks, layouts, themes, and optional tmux sessions—without turning the interface into a control panel.

- Damage-scoped GPU rendering with dirty-span cell caching
- Tabs, splits, search, tasks, and reusable layouts
- Configurable keybindings, colors, themes, and terminal behavior
- Optional tmux control-mode sessions
- Native platform integration with a reusable headless runtime and FFI

## Install

Download the latest build from **[moonterm.sh/download](https://github.com/zaorenn/moonterm)** or browse every artifact on **[GitHub Releases](https://github.com/zaorenn/moonterm/releases)**.

macOS DMGs from v0.2.75 onward are signed and notarized. Open the DMG and drag
MoonTerm to `/Applications`. See [macOS troubleshooting](https://github.com/zaorenn/moonterm)
if the app still does not open.

On Windows, run `MoonTerm-<version>-windows-x64-Setup.exe` (or the `arm64` one on
ARM64 PCs). It installs for the current user without an administrator prompt;
pass `/ALLUSERS` or pick **Install for all users** to install under Program
Files. See the [installation guide](https://github.com/zaorenn/moonterm)
for SmartScreen and winget notes.

### Build from source

MoonTerm is a Rust workspace. Build and launch the desktop app with:

```bash
cargo run --release -p moonterm
```

See the [installation guide](https://github.com/zaorenn/moonterm) for platform-specific steps.

## What you can shape

MoonTerm keeps its behavior in plain configuration rather than burying it in hidden application state.

| Surface | What you control |
| --- | --- |
| Appearance | Themes, colors, fonts, chrome contrast, and tab presentation |
| Input | Keybindings, terminal behavior, mouse reporting, and shortcuts |
| Workspace | Tabs, split panes, tasks, reusable layouts, and working directories |
| Sessions | Local shells and optional tmux-backed sessions |

Start with [Customize MoonTerm](https://github.com/zaorenn/moonterm) or use the complete [configuration reference](https://github.com/zaorenn/moonterm).

## Architecture

MoonTerm is more than a window around a PTY. Its terminal emulation uses MoonTerm's own streaming parser, screen storage, and native PTY runtime. The repository also contains a GPUI desktop application, CLI, native FFI, website, and release tooling.

```text
desktop / embedding hosts
        │
        ├── terminal UI and platform integration
        │
        ├── reusable command, search, theme, and release crates
        │
        └── terminal runtime, PTY, parser, and rendering snapshots
```

Read [Project Layout](./docs/architecture/project-layout.md) for ownership boundaries and [Release Packaging](./docs/architecture/release-packaging.md) for artifact flow.

## Sponsors

MoonTerm is supported by companies and people who care about fast, native developer tools.

<p align="center">
  <a href="https://neon.tech">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/legends/neon-logo-dark-color.svg" />
      <source media="(prefers-color-scheme: light)" srcset="./assets/legends/neon-logo-light-color.svg" />
      <img alt="Neon" src="./assets/legends/neon-logo-light-color.svg" width="157" />
    </picture>
  </a>
  &nbsp;&nbsp;&nbsp;&nbsp;
  <a href="https://github.com/mezotv">
    <img alt="Dominik Koch" src="https://github.com/mezotv.png" width="64" />
  </a>
</p>

<p align="center">Analytics by <a href="https://kobbe.io">Kobbe</a>.</p>

## Roadmap and contributing

- [Engineering quality roadmap](./docs/engineering/roadmap.md)
- [Contributor setup and validation](./CONTRIBUTING.md)

Contributions are welcome. Keep changes scoped, run the nearest validation command, and preserve the boundaries documented in the architecture guide.

<p align="center">
  <sub>MIT licensed · Built in Rust · <a href="https://github.com/zaorenn/moonterm">moonterm.sh</a></sub>
</p>
