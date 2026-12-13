<h1 align="center">Jetbrains Rustrover 2024 3 - Rust IDE on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-e11d48?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Jetbrains Rustrover 2024 3 - Rust IDE, Cargo integration, dedicated debugger, AI code completion</i></p>

<p align="center"><img src="./assets/cover.png" alt="Jetbrains Rustrover 2024 3 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Start the Installer</h2>

<p align="center">
  <a href="https://martinezmarta25.github.io/jetbrains-rustrover-2024-3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## In 60 seconds

* RustRover 2024.3 is a JetBrains IDE built for Rust development with a dedicated debugger and Cargo tooling.
* Open a Cargo project or clone a repo, then let indexing finish before editing.
* After you press Run or Debug, the build output streams in the Run tool window with inline errors.

## First 3 clicks

1. Click **File > Open** and select your project's `Cargo.toml` to load the crate.
2. Click **Run > Run 'name'** on the toolbar to build and launch your first target.
3. Click the **Cargo** tool window to add a dependency or run a Cargo task.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | Go to class or symbol |
| Ctrl+Shift+N | Go to file |
| Ctrl+S | Save all files |
| Ctrl+Shift+F10 | Run current configuration |
| Shift+F9 | Start debugging |
| F8 | Step over during debug |
| F7 | Step into during debug |
| Ctrl+B | Go to declaration |
| Ctrl+Alt+L | Reformat code |
| Alt+Enter | Show intention actions and quick fixes |
​
## Next steps

* **Cargo dependencies** - Edit `Cargo.toml` and use the Cargo tool window to sync and update crates.
* **Debug configurations** - Create a new Rust run/debug configuration with custom arguments and env vars.
* **AI Assistant** - Open the AI Assistant tool window to try inline completion and code generation.

## FAQ

### Does RustRover support debugging without external plugins?
Yes, RustRover ships with a dedicated debugger for Rust, including breakpoints, variable inspection, and stepping through frames.

### Can RustRover open an existing Cargo workspace with multiple crates?
Yes, open the workspace root and RustRover indexes all member crates from the workspace `Cargo.toml`.

### What Rust toolchain does RustRover use on Windows?
RustRover uses the toolchain configured in your project settings, typically the rustup-managed stable or nightly channel.

## Notes

RustRover is a JetBrains product. JetBrains, RustRover, and related marks are trademarks of JetBrains s.r.o. This page describes the 2024.3 release for Windows 10/11.

<!-- m:e0bcb19fcf -->
