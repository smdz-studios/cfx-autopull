<div align="center">

# Changelog

Release history and source commits.

[Home](README.md) · [Releases](https://github.com/smdz-studios/cfx-autopull/releases)

</div>

---

## v1.2.2 — Synchronization controls and licensing

- Move the synchronization interval and Save settings to the monitoring toolbar, with responsive wrapping and existing tooltips.
- Clarify proprietary usage permissions, reserved rights, official distribution and responsible security reporting.
- Align setup, support and contribution documentation with the updated controls and license.

**Commits:** [`cadc835`](https://github.com/smdz-studios/cfx-autopull/commit/cadc83508cacd3908acaa92ada0ef7f198b38d13) · [`3de7943`](https://github.com/smdz-studios/cfx-autopull/commit/3de7943b42bf8a1c0aa51d1cb0daedb4c95cadc6)

## v1.2.1 — Startup diagnostics

- Replace unsupported navigation glyphs in the tutorial with font-safe text separators in all languages.
- Show a concise startup summary with application version, configuration, Git detection, repository counts, monitoring and Windows startup preferences.
- Log actual RCON test results and state changes without periodic RCON polling or duplicate messages.
- Keep credentials out of startup diagnostics.

- Add live session statistics for repository checks, file updates, RCON deployment replies and failures.
- Append studio attribution to the Windows title while retaining tray restoration and single-instance behavior.

**Commits:** [`1632522`](https://github.com/smdz-studios/cfx-autopull/commit/1632522412613cb8d4bdf020b253ae5613987499) · [`2d46436`](https://github.com/smdz-studios/cfx-autopull/commit/2d46436db7e47bcbb07612e309c45cc71d5cf379) · [`280fde8`](https://github.com/smdz-studios/cfx-autopull/commit/280fde891b0d57c87aedee8690f49a265f52cc11)

## v1.2.0 — Guided onboarding

- Add a seven-step interactive guide with animated highlights, language selection and immediate navigation.
- Remember tutorial completion or dismissal and allow replay from Settings.
- Organize Settings into General, Appearance, Windows startup, Activity, Updates and Help & about.
- Localize the tutorial and new settings controls in all 11 supported languages.

**Commits:** [`c2bb4ba`](https://github.com/smdz-studios/cfx-autopull/commit/c2bb4ba76055023c3b8adf13635a368a98215196) · [`edfca65`](https://github.com/smdz-studios/cfx-autopull/commit/edfca654d3a4eb76f0471e075eec7032127adb4b) · [`a907083`](https://github.com/smdz-studios/cfx-autopull/commit/a9070837b51ba2e7bde4d9d9dfcc91995174e350) · [`cf2b04e`](https://github.com/smdz-studios/cfx-autopull/commit/cf2b04e3e31d9ff775a9f0d806b436cbae709887)

## v1.1.0 — Desktop experience

- Add a native Windows notification-area icon and menu, executable icon and persistent window geometry.
- Organize repositories into compact cards with commit metadata, status and expandable settings.
- Discover recent GitHub Desktop repositories and local clones; open repositories directly in GitHub Desktop.
- Add timestamped activity, filters, search, clipboard copy, TXT export and quiet automatic checks.
- Pause Git checks when Windows reports no connection, reuse unchanged commit metadata and skip hidden-window rendering.
- Use the United States flag for English.

**Commits:** [`1d611ee`](https://github.com/smdz-studios/cfx-autopull/commit/1d611ee24ea74e325920e2c590c8e0e5cb78572b) · [`7440ede`](https://github.com/smdz-studios/cfx-autopull/commit/7440ede1a98afd2a3df12e10c6802ede3d1f247a) · [`35fd278`](https://github.com/smdz-studios/cfx-autopull/commit/35fd278d286e8c1ab7357449aee51c655358d4fa) · [`bd94f11`](https://github.com/smdz-studios/cfx-autopull/commit/bd94f11d2c3d99008e000a9a48780cc1d5df6135) · [`c1300c5`](https://github.com/smdz-studios/cfx-autopull/commit/c1300c5bd4fe0133357002c77e7b4211f361f2f8) · [`15b752f`](https://github.com/smdz-studios/cfx-autopull/commit/15b752fc88eb99a57c26eeeb9101a8eb7d521aec)

## v1.0.1 — RCON console cleanup

- Remove periodic RCON queries to prevent repeated FXServer console messages.
- Test once at startup with valid credentials, or manually using Test RCON.
- Reset the connection indicator when credentials change and show the last verified result.
- Preserve change-only automatic deployment.

**Commits:** [`89ccfe0`](https://github.com/smdz-studios/cfx-autopull/commit/89ccfe07301f2ba33306b2513e5bb72cc48d1e8b) · [`45e3460`](https://github.com/smdz-studios/cfx-autopull/commit/45e34604be1edccd3530649f2d1477bc480bdfbc)

## v1.0.0 — Initial release

- Native Rust portable application for Windows x64, designed for FiveM and RedM development.
- Automatic Git synchronization for existing public and private repositories with configured credentials.
- Fast-forward-only updates and optional RCON refresh and ensure when tracked files change.
- RCON connection diagnostics, manual connection tests and color-coded activity logs.
- Persistent settings, DPAPI-protected credentials, 11 interface languages and optional tooltips.
- Windows sign-in startup, minimized monitoring and single-instance protection.
- Closing the window minimizes the application; explicit exit waits for active synchronization.
- Automatic and manual checks for official GitHub releases.

**Commits:** [`279885d`](https://github.com/smdz-studios/cfx-autopull/commit/279885d2bc0a3f786a5dd4151168666cbd7e88a2) · [`8a2c9a7`](https://github.com/smdz-studios/cfx-autopull/commit/8a2c9a7de38d474c08e93f7683692e24b544c7d3) · [`665fedc`](https://github.com/smdz-studios/cfx-autopull/commit/665fedc75917f7871b3fd3cc4bc89b3213efdd52)

---

[Back to CFX AutoPull](README.md)
