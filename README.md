# Horizon Account Switcher

A native in-game account-switcher project for Horizon Launcher.

## Current status

**Prototype stage.** The repository contains a tested Rust profile-management core and a GitHub Actions workflow that packages a Horizon-native `.hmod` scaffold.

The generated `.hmod` is a build-pipeline prototype, **not yet a working account changer**. It does not include the finished in-game account UI or switch the active Minecraft authentication session.

## What is implemented

- Validated offline profile metadata.
- Add, select and remove saved profiles.
- JSON profile metadata persistence.
- Display-only references for Microsoft accounts already managed by Horizon.
- Rust formatting, tests and Clippy in GitHub Actions.
- A workflow that generates a Horizon-pinned native project and uploads a `.hmod` artifact.

## Build the prototype .hmod

1. Open the repository's **Actions** tab.
2. Run **Build Horizon .hmod prototype** (or push a README/status/workflow change).
3. Open the completed run.
4. Download the `horizon-account-switcher-hmod-prototype` artifact.

The workflow uses Horizon's official `cargo horizon-mod` CLI to generate a native project pinned to the current Nightly build and package it as `.hmod`.

## Important limitation

The documented Horizon mod hooks do not currently expose a verified API for replacing the active Microsoft authentication session. A saved profile selection is only local metadata; it does not log the player into that account. The in-game UI and actual account-switch operation remain unfinished until a supported authentication hook is available and tested.

## Security

Never paste Microsoft passwords, browser cookies, access tokens, refresh tokens, or session cookies into this project. Native mods run with the player's operating-system permissions; inspect source code before trusting a native mod.

## Test the profile core

Requires stable Rust.

~~~sh
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
~~~

## Horizon references

- https://playhorizon.dev/docs/make-a-mod
- https://playhorizon.dev/docs/mod-code
- https://playhorizon.dev/docs/api/launcher
- https://playhorizon.dev/docs/apis

## License

MIT
