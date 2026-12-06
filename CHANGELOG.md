# Changelog

## 0.1.2 — Developer Preview

- Add an in-app language selector with automatic preference persistence.
- Translate the interface into English, Spanish, German, French, Portuguese (Portugal and Brazil), Italian, Dutch, Polish, Turkish and Russian.
- Keep technical activity messages in English for consistent troubleshooting.

## 0.1.1 — Developer Preview

- Automatically save repository settings, server endpoint, interval, theme and monitoring state.
- Remember the RCON password using Windows DPAPI (current Windows user).
- Clear the previous password when the server endpoint is changed.
- Preserve settings from v0.1.0 and protect unreadable configuration files from automatic overwrites.
- Add an in-app Credits window with official Discord, store, website and GitHub links.
- Add credential protection and configuration migration tests.

## 0.1.0 — Developer Preview

- Native Rust desktop application foundation.
- Local Git repository monitoring and fast-forward-only updates.
- UDP RCON refresh and ensure with manual retry.
- Multiple repositories, one development server, session-only password.
- Local settings, light/dark mode and bounded activity log.
- Initial validation tests and successful Windows compilation. Live FXServer testing pending.
