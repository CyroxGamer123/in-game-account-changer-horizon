# Implementation status

## Implemented

- Validated account profile model.
- Offline username validation.
- Add, remove and select profile operations.
- JSON profile metadata persistence and validation.
- Unit tests for profile behavior.
- GitHub Actions formatting, tests and Clippy.
- GitHub Actions workflow that generates a Horizon-pinned native project and packages a prototype `.hmod` artifact.

## Prototype limitation

The generated `.hmod` is a native-mod scaffold from Horizon's official CLI. It is a packaging/build-pipeline proof, **not yet the finished account changer**. It does not provide the in-game account screen or change the active Minecraft account.

## Not implemented

- In-game account screen and key binding.
- Reading the active Horizon account list through a supported mod hook.
- Switching the active Microsoft authentication session.
- A tested offline-session switch implementation.

The documented mod API does not currently provide a verified hook for replacing the active Microsoft authentication session. The project must not pretend that selecting a locally saved profile changes the authenticated game session.

## Security

Never collect Microsoft passwords, browser cookies, access tokens, refresh tokens, or pasted session data. Native Horizon mods run with the player's operating-system permissions; only build code you trust.

## Build

The **Build Horizon .hmod prototype** workflow creates a pinned native starter project with `cargo horizon-mod new --template native`, then packages it with `cargo horizon-mod build`. Download the workflow artifact named `horizon-account-switcher-hmod-prototype`.

The separate **Rust core CI** workflow runs formatting, tests and Clippy.

## Next real implementation requirement

A supported Horizon hook for the active authentication session is required before an in-game account-switch action can be implemented and honestly marked complete.
