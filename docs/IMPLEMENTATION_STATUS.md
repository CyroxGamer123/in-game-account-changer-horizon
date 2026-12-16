# Implementation status

## Implemented in this commit

- Validated account profile model.
- Offline username validation.
- Add, remove and select profile operations.
- JSON profile metadata persistence and validation.
- Unit tests for profile behavior.
- GitHub Actions formatting, test and Clippy checks.

## Not implemented yet

- In-game screen and key binding.
- Horizon native-mod manifest and pinned SDK.
- Reading the existing Microsoft account list from Horizon.
- Replacing the active online authentication session.
- Microsoft OAuth flow.
- .hmod artifact build.

## Why the online bridge is not stubbed

A fake Switch button would be misleading. The documented launcher API manages accounts outside the mod hook surface. A real in-game switch requires a supported authentication-session hook and a compatible Horizon/Mixins build. The project will only mark that feature complete after it is implemented and tested against the pinned build.

Never paste Microsoft credentials or session tokens into issues, chat, source files, or build logs.
