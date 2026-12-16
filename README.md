# Horizon Account Switcher

A native in-game account-switcher project for Horizon Launcher.

## Current status

**Profile-core foundation only — this is not yet a working in-game account switcher.**

This commit adds a tested Rust profile manager. It can store offline profile names and display-only references to Microsoft accounts already managed by Horizon.

It does **not** change the active Minecraft authentication session. Horizon's documented mod hooks do not currently expose an official API for replacing the active Microsoft auth session. The launcher documents account management through its own commands/API, outside the in-game mod hook surface.

## Planned in-game experience

- Dark, compact account panel.
- Add, select and remove offline profiles.
- Show Microsoft accounts managed by Horizon.
- Real switch action only when a supported authentication-session hook is available and tested.
- Clear status and error messages.
- No collection of Microsoft passwords, browser cookies, or pasted session tokens.
- Exact Horizon build and Mixins compatibility pin.
- Native .hmod packaging and build workflow.

## Security

Native Horizon mods run with the player's operating-system permissions. Build only native mods whose source you trust. This project never asks users to paste Microsoft passwords, access tokens, refresh tokens, or session cookies.

The current core stores profile metadata only. A Microsoft-managed profile is a display/reference entry, not an authenticated session.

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

A native mod must pin the exact Horizon build and Mixins revision it targets. Those values must come from the actual SDK/build, not guesses.

## License

MIT
