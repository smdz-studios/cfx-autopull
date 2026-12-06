<div align="center">

<img src="assets/docs/banner.svg" alt="CFX AutoPull — SMDZ Studios" width="100%">

# CFX AutoPull

**Push, Pull, Test.**

A lightweight native Rust desktop companion for FiveM and RedM developers.

[![Download](https://img.shields.io/badge/Download-Windows%20x64-2563eb?style=for-the-badge)](https://github.com/smdz-studios/cfx-autopull/releases)
[![Installation](https://img.shields.io/badge/Installation-Guide-334155?style=for-the-badge)](INSTALL.md)
[![License](https://img.shields.io/badge/License-Proprietary-334155?style=for-the-badge)](LICENSE)

[FAQ](FAQ.md) · [Discord](https://discord.gg/6HPcHR4N8m) · [Official store](https://smdz-studios.tebex.io/) · [Website](https://smdzstudios.com/)

</div>

---

## Overview

<table>
<tr>
<td width="33%" align="center"><strong>Native Rust</strong><br><sub>No browser runtime</sub></td>
<td width="33%" align="center"><strong>Windows x64</strong><br><sub>Portable executable</sub></td>
<td width="33%" align="center"><strong>FiveM &amp; RedM</strong><br><sub>Git + RCON workflow</sub></td>
</tr>
</table>


CFX AutoPull automates the repetitive work between publishing a Git commit and
testing a resource in-game. It monitors existing local Git repositories, applies
safe fast-forward updates and optionally instructs FXServer to reload the resource.

Built and maintained by **SMDZ Studios**, using Rust and a native desktop UI.
No Electron, Node.js or browser-based runtime is required.

> [!IMPORTANT]
> CFX AutoPull is intended for everyday development workflows. Published Windows builds pass automated
> compilation and tests, but live FXServer integration and interactive UI validation
> are still ongoing. Use a development server, not a live production server.

## How it works

```mermaid
flowchart LR
    A["New remote commit"] --> B["CFX AutoPull"]
    B --> C["Safe Git update"]
    C --> F{"Files changed?"}
    F -->|Yes, auto deploy enabled| D["RCON: refresh"]
    F -->|No| G["No restart"]
    D --> E["RCON: ensure resource"]
```

RCON deployment is optional. No remote file transfer is performed.

## Features

| Feature | Description |
| :--- | :--- |
| Automatic synchronization | Monitor multiple existing local repositories at configurable intervals. |
| Safe Git updates | Fast-forward only; skip dirty worktrees, unexpected branches and divergent histories. |
| RCON deployment | Send `refresh` and `ensure` only when a successful Git update changes tracked files and Auto deploy is enabled. |
| Windows startup | Optional launch at sign-in and start minimized in the taskbar. |
| Background monitoring | Continue automatic synchronization while minimized without relying on UI frames. |
| Persistent settings | Remember repository paths, branches, resources, server endpoint and preferences. |
| Protected credentials | Store RCON passwords with Windows DPAPI for the current Windows user. |
| Native interface | Rust desktop application with light and dark themes. |
| Activity log | Inspect synchronization and deployment results with color-coded tags. |
| RCON health | View the latest authenticated RCON response with a live status indicator. |
| Community | Access official SMDZ Studios links from the Credits window. |

The v0.1.2 update adds a language selector with automatic preference persistence.
It is available in English, Spanish, German, French, Portuguese (Portugal and
Brazil), Italian, Dutch, Polish, Turkish and Russian. Technical logs remain in
English. The v0.1.3 update moves language, theme and credits into a unified Settings panel with embedded SVG flags. See Releases for published builds.

## Languages

| | Language | | Language |
| :---: | :--- | :---: | :--- |
| <img src="assets/flags/gb.svg" width="24" alt="UK"> | English | <img src="assets/flags/es.svg" width="24" alt="Spain"> | Español |
| <img src="assets/flags/de.svg" width="24" alt="Germany"> | Deutsch | <img src="assets/flags/fr.svg" width="24" alt="France"> | Français |
| <img src="assets/flags/pt.svg" width="24" alt="Portugal"> | Português | <img src="assets/flags/br.svg" width="24" alt="Brazil"> | Português (Brasil) |
| <img src="assets/flags/it.svg" width="24" alt="Italy"> | Italiano | <img src="assets/flags/nl.svg" width="24" alt="Netherlands"> | Nederlands |
| <img src="assets/flags/pl.svg" width="24" alt="Poland"> | Polski | <img src="assets/flags/tr.svg" width="24" alt="Türkiye"> | Türkçe |
| <img src="assets/flags/ru.svg" width="24" alt="Russia"> | Русский | | |

## Download

Visit [GitHub Releases](https://github.com/smdz-studios/cfx-autopull/releases)
and choose the latest published version.

| File | Purpose |
| :--- | :--- |
| `CFX-AutoPull-Portable.exe` | Windows x64 portable application. |
| `SHA256SUMS.txt` | Executable integrity checksum. |
| `LICENSE.txt` | Software usage terms. |
| `INSTALL.md` | Step-by-step guide, included in newer packages. |

No Rust compiler, development tools or installation wizard are required to run
the portable application. Git or GitHub Desktop is required for synchronization.

## Getting started

1. Download and open the portable executable.
2. Clone your resource into the directory used by FXServer.
3. Enable RCON on your development server if automatic deployment is desired.
4. Add the repository root, branch and exact resource name in CFX AutoPull.
5. Configure the RCON endpoint and password, then test with the RCON status indicator and **Sync now**.
6. Enable **Automatic sync** when the configuration is working.
7. Optionally enable **Start with Windows** and **Start minimized** in Settings.

For detailed instructions, examples and troubleshooting, read the
[installation guide](INSTALL.md).

> [!CAUTION]
> RCON uses unencrypted UDP. Use localhost or a trusted private network/VPN.
> The application updates local files only. The FXServer must read the same
> resource directory; RCON does not transfer files.
> A received RCON reply does not guarantee that the resource started successfully.

## Compatibility and scope

| Platform or capability | Status |
| :--- | :--- |
| Windows x64 | Supported build target |
| FiveM / RedM | Designed for FXServer; live validation pending |
| Git for Windows / GitHub Desktop | Local Git executable integration |
| Multiple local repositories | Supported |
| Multiple RCON servers | Not yet supported |
| Remote file transfer / automatic NUI builds | Not yet supported |
| Installer / automatic app updater | Not yet supported |

## Documentation

| Document | Description |
| :--- | :--- |
| [Installation](INSTALL.md) | Download, setup, usage and troubleshooting. |
| [FAQ](FAQ.md) | Common questions about Git, RCON and settings. |
| [Changelog](CHANGELOG.md) | Version history and changes. |
| [Support](SUPPORT.md) | Where and how to ask for help. |
| [Contributing](CONTRIBUTING.md) | Community participation and project policy. |
| [Security](SECURITY.md) | Safe configuration and private vulnerability reporting. |
| [License](LICENSE) | Proprietary software usage terms. |

## Frequently asked questions

Have questions about private repositories, remote servers, automatic deployment or saved credentials? Read the [FAQ](FAQ.md) before opening an issue.

## Development

The application is written in Rust and maintained exclusively by SMDZ Studios.
Windows builds are checked, tested, compiled and packaged with GitHub Actions.
External code contributions are not accepted; bug reports and suggestions are welcome.

## License and credits

CFX AutoPull is **proprietary freeware**, not open-source software.
The public repository allows source visibility; usage is governed by the
[license](LICENSE). Third-party dependencies retain their respective licenses.

<div align="center">

**Developed and maintained by SMDZ Studios**

[Discord](https://discord.gg/6HPcHR4N8m) · [Tebex](https://smdz-studios.tebex.io/) · [Website](https://smdzstudios.com/)

Copyright © 2026 SMDZ Studios. All rights reserved.

<sub>Independent project. Not affiliated with Cfx.re or Rockstar Games.</sub>

</div>
