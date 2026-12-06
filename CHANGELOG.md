<div align="center">

# Changelog

Release history and source commits.

[Home](README.md) · [Releases](https://github.com/smdz-studios/cfx-autopull/releases)

</div>

---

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
