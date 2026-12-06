<div align="center">

<img src="assets/docs/banner.svg" alt="CFX AutoPull — Push, Pull, Test." width="100%">

**Automatic Git updates and resource reloads for FiveM & RedM.**

[![Download](https://img.shields.io/badge/Download-Windows%20x64-2563eb?style=for-the-badge)](https://github.com/smdz-studios/cfx-autopull/releases/latest/download/CFX-AutoPull-Portable.exe)
[![Release](https://img.shields.io/github/v/release/smdz-studios/cfx-autopull?style=for-the-badge)](https://github.com/smdz-studios/cfx-autopull/releases/latest)
[![Installation](https://img.shields.io/badge/Installation-Guide-334155?style=for-the-badge)](INSTALL.md)
[![License](https://img.shields.io/badge/License-Proprietary-334155?style=for-the-badge)](LICENSE)

[FAQ](FAQ.md) · [Changelog](CHANGELOG.md) · [Support](SUPPORT.md)

</div>

---

## What is CFX AutoPull?

CFX AutoPull is a free, portable Windows application that automates the process of updating and testing FiveM and RedM resources. It monitors your local Git repositories, downloads new changes and optionally reloads the affected resource through FXServer RCON.

Instead of manually pulling changes in GitHub Desktop and restarting resources in the server console, you can focus on developing and testing.

<img width="1915" height="1016" alt="cfx_autopull_1" src="https://github.com/user-attachments/assets/abbb3795-364a-40a9-8761-9f54e695921e" />

<img width="1919" height="796" alt="cfx_autopull_2" src="https://github.com/user-attachments/assets/9d44ea84-03e5-4a7d-b5b5-14ad9f3d7e6e" />


## How it works

```mermaid
flowchart LR
    A["Push changes"] --> B["Automatic Git sync"]
    B --> C{"Files changed?"}
    C -->|Yes, Auto deploy enabled| D["refresh"]
    D --> E["ensure resource"]
    C -->|No or deployment disabled| F["No restart"]
```
<img width="1390" height="141" alt="cfx_autopull_3" src="https://github.com/user-attachments/assets/63c70d0f-a68f-4b07-bd0a-95f7aa383f36" />


GitHub Desktop does not need to remain open. No resource restart is triggered by an unchanged Git tree.

## Features

| Feature | Description |
| :--- | :--- |
| Automatic synchronization | Monitor multiple repositories at a configurable interval. |
| Safe updates | Fast-forward only; preserve local edits and avoid divergent merges. |
| RCON deployment | Reload the affected resource only after tracked files change. |
| Version checker | Check official releases and notify when a newer portable build is available. |
| Connection status | See the last authenticated RCON test without periodic console spam. |
| Windows startup | Launch at sign-in and optionally start minimized. |
| Background monitoring | Hide to the Windows notification area, manage synchronization from the tray menu and confirm a full exit. |
| Repository discovery | Find recent GitHub Desktop repositories and scan local folders. |
| Session statistics | Track successful repository checks, file updates, RCON deployment replies and synchronization errors. |
| Activity console | Startup diagnostics, timestamped logs, filters, search, copy, TXT export and quiet monitoring. |
| Offline scheduling | Pause Git checks when Windows reports no network connection. |
| Guided tutorial | Learn the interface step by step on first launch or replay the guide from Settings. |
| Persistent settings | Remember repositories, server settings and preferences; choose the configuration folder and protect saved passwords with Windows DPAPI. |
| Native Rust interface | Light and dark themes, colored activity logs and 15 interface languages. |

## Supported platforms

**Windows x64** is supported. Linux is not currently planned for a release; a port may be considered in the future, but there is no schedule or estimated release date.

## Get started

**Requirements:** Windows x64, Git or GitHub Desktop, and an existing local clone of your resource. For automatic deployment, FXServer must read the same resource files and have RCON enabled.

1. Download **CFX-AutoPull-Portable.exe** from [Releases](https://github.com/smdz-studios/cfx-autopull/releases/latest).
2. Open the application and add your local repository. Its existing Git remote (`origin`) supplies the repository URL.
3. Configure the branch, resource name and optional RCON connection using the [FXServer startup instructions](INSTALL.md#3-enable-rcon-optional).
4. Set the interval in the synchronization toolbar, test with **Sync now**, then enable **Automatic sync**. Use **Settings → Exit application** or the tray menu to quit.

[Read the complete installation guide →](INSTALL.md)

## Languages

| | Language | | Language |
| :---: | :--- | :---: | :--- |
| <img src="assets/flags/us.svg" width="24" alt="United States"> | English | <img src="assets/flags/es.svg" width="24" alt="Spain"> | Español |
| <img src="assets/flags/de.svg" width="24" alt="Germany"> | Deutsch | <img src="assets/flags/fr.svg" width="24" alt="France"> | Français |
| <img src="assets/flags/pt.svg" width="24" alt="Portugal"> | Português | <img src="assets/flags/br.svg" width="24" alt="Brazil"> | Português (Brasil) |
| <img src="assets/flags/it.svg" width="24" alt="Italy"> | Italiano | <img src="assets/flags/nl.svg" width="24" alt="Netherlands"> | Nederlands |
| <img src="assets/flags/pl.svg" width="24" alt="Poland"> | Polski | <img src="assets/flags/tr.svg" width="24" alt="Türkiye"> | Türkçe |
| <img src="assets/flags/ru.svg" width="24" alt="Russia"> | Русский | <img src="assets/flags/se.svg" width="24" alt="Sweden"> | Svenska |
| <img src="assets/flags/dk.svg" width="24" alt="Denmark"> | Dansk | <img src="assets/flags/no.svg" width="24" alt="Norway"> | Norsk (bokmål) |
| <img src="assets/flags/fi.svg" width="24" alt="Finland"> | Suomi | | |

## License

CFX AutoPull is proprietary freeware, not open-source software. Official unmodified releases are free for personal and internal professional use, including commercial resource development. Public source visibility does not grant permission to modify, redistribute, rebrand or reuse proprietary materials. Share the official release link instead of republishing copies. GitHub platform permissions, third-party licenses and mandatory legal rights remain unaffected. See [LICENSE](LICENSE).

## Documentation

| Document | Purpose |
| :--- | :--- |
| [Installation](INSTALL.md) | Setup, configuration and first deployment. |
| [FAQ](FAQ.md) | Common questions and troubleshooting. |
| [Changelog](CHANGELOG.md) | Releases and commit history. |
| [Support](SUPPORT.md) | Help and bug reports. |
| [Contributing](CONTRIBUTING.md) | Participation policy. |
| [Security](SECURITY.md) | Security guidance and private reporting. |

---

<div align="center">

**Developed and maintained by SMDZ Studios**

[Website](https://smdzstudios.com/) · [Discord](https://discord.gg/6HPcHR4N8m) · [Store](https://smdz-studios.tebex.io/)

<sub>Proprietary freeware · [License](LICENSE) · Copyright © 2024 SMDZ Studios.</sub>

<sub>Independent project. Not affiliated with Cfx.re or Rockstar Games.</sub>

</div>
