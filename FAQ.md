<div align="center">

# Frequently asked questions

Answers to common questions about installation, Git and FXServer.

[Home](README.md) · [Installation](INSTALL.md) · [FAQ](FAQ.md) · [Changelog](CHANGELOG.md) · [Support](SUPPORT.md) · [Security](SECURITY.md)

</div>

---

## Quick navigation

[Getting started](#getting-started) · [Git and repositories](#git-and-repositories) · [RCON and deployment](#rcon-and-deployment) · [Settings and updates](#settings-and-updates) · [Security and support](#security-and-support)

## Getting started

<details>
<summary><strong>Is CFX AutoPull free?</strong></summary>

Yes. The official application is free to download and use under the [proprietary license](LICENSE). The source is publicly visible, but modification and redistribution require permission, subject to applicable law and GitHub's terms.

</details>

<details>
<summary><strong>Do I need Rust or Visual Studio?</strong></summary>

No. Download the Windows x64 portable executable from [Releases](https://github.com/smdz-studios/cfx-autopull/releases). Git for Windows or GitHub Desktop is required for repository synchronization.

</details>

<details>
<summary><strong>Does it support FiveM and RedM?</strong></summary>

The application targets both FXServer environments through Git and UDP RCON. Validate the first deployment on your development server before enabling automation. Live compatibility testing is still ongoing.

</details>

## Git and repositories

<details>
<summary><strong>Does GitHub Desktop have to remain open?</strong></summary>

No. CFX AutoPull locates Git from the system PATH or GitHub Desktop installation. Your repository must already be cloned and its remote accessible.

</details>

<details>
<summary><strong>Can I use a private GitHub repository?</strong></summary>

Yes, provided the Git executable can authenticate non-interactively to the configured origin remote. GitHub Desktop sign-in alone may not supply credentials to another process. Configure Git Credential Manager or your existing SSH credentials as appropriate.

</details>

<details>
<summary><strong>Will it overwrite my local changes or push commits?</strong></summary>

No forced resets, automatic branch switching or pushes are performed. The tool skips dirty working trees and refuses non-fast-forward merges. Pause monitoring while you edit files or operate on the same repository in GitHub Desktop.

</details>

<details>
<summary><strong>Can I monitor several repositories?</strong></summary>

Yes. Add each repository with its own local root, branch, resource name and deployment preference. One RCON endpoint is supported in the current version. Duplicate local repository paths are skipped within a synchronization pass in v0.2.0.

</details>

## RCON and deployment

<details>
<summary><strong>Does the application need an additional FiveM script?</strong></summary>

No. The built-in FXServer RCON feature is sufficient. Enable it in the server configuration and follow the [installation guide](INSTALL.md).

</details>

<details>
<summary><strong>Can I use a remote VPS or dedicated server?</strong></summary>

Yes, if the application has access to the actual resource files and can reach the server's UDP RCON endpoint over a trusted network. Run the application on a Windows server or use a properly configured shared resource directory. RCON alone does not upload files; FTP and SFTP are not implemented.

</details>

<details>
<summary><strong>What is the difference between Sync now and Sync resource?</strong></summary>

Sync now checks all enabled repositories. Sync resource checks one selected repository. Auto deploy sends refresh and ensure only after a successful Git update that changes the tracked file tree. Empty commits and unchanged repositories do not restart resources.

</details>

<details>
<summary><strong>Why does RCON time out or fail?</strong></summary>

Verify the server address, UDP port, password, firewall and server status. A timeout does not prove that the command failed to execute. Check the server console before retrying. An RCON reply does not guarantee that the resource started correctly.

</details>

<details>
<summary><strong>Why does my resource not restart after a commit?</strong></summary>

Check Monitor, Auto deploy, branch, local root, resource name and the Activity log. If a local update was already applied outside CFX AutoPull, its next check may find no new commit to deploy. If a previous update was applied elsewhere or a deployment failed, inspect the server console and restart the intended resource manually if necessary.

</details>

<details>
<summary><strong>What does the RCON connection indicator mean?</strong></summary>

Green indicates a successful authenticated response, red indicates an unavailable endpoint or rejected request, yellow indicates a pending check and gray means the connection is not configured correctly. Checks run approximately every 30 seconds while the app is visible using a read-only server variable query and do not restart resources.

</details>

## Settings and updates

<details>
<summary><strong>Where are the settings stored?</strong></summary>

On Windows, settings are stored in the following folder:

```text
%LOCALAPPDATA%\CFX-AutoPull\
```

The configuration includes your repositories, server endpoint, interval, language, theme and monitoring preference. Passwords are protected by Windows DPAPI for the current Windows user.

</details>

<details>
<summary><strong>How do I change the language or theme?</strong></summary>

Click the gear icon in the top-right corner. Choose a language from the flag list or toggle dark mode. Preferences are saved automatically. Credits are also available from Settings.

</details>

<details>
<summary><strong>How do I update the application?</strong></summary>

Close the application, download the new official portable executable, verify its SHA-256 checksum and replace the old executable. Your local settings remain in the configuration folder. There is no built-in application updater yet.

</details>

<details>
<summary><strong>Does automatic synchronization run when the application is closed?</strong></summary>

No. Closing the application stops monitoring. Minimizing the window keeps automatic synchronization active if enabled. If Automatic sync was enabled, monitoring resumes when you open the app again.

</details>

<details>
<summary><strong>Can CFX AutoPull start with Windows and remain minimized?</strong></summary>

Yes. Open Settings, enable Start with Windows and then Start minimized if desired. Enable Automatic sync separately to keep monitoring while minimized. The application uses per-user Windows startup registration, without administrator permissions. Disable and re-enable startup after moving the executable.

</details>

## Security and support

<details>
<summary><strong>Is RCON encrypted?</strong></summary>

No. FXServer RCON uses UDP and sends credentials without transport encryption. Use localhost or a trusted private network/VPN. Windows DPAPI only protects the password stored on your computer. See the [security policy](SECURITY.md).

</details>

<details>
<summary><strong>Can I use it on a live production server?</strong></summary>

Resource restarts can disrupt players. CFX AutoPull is intended for development workflows. Live FXServer integration has not yet been comprehensively validated; test with your own resources before relying on automation.

</details>

<details>
<summary><strong>Where can I report a bug or suggest a feature?</strong></summary>

Use [GitHub Issues](https://github.com/smdz-studios/cfx-autopull/issues) or the [official Discord](https://discord.gg/6HPcHR4N8m). Include your app version, steps to reproduce and sanitized logs. Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

</details>

---

<div align="center">

**SMDZ Studios** · [Website](https://smdzstudios.com/) · [Discord](https://discord.gg/6HPcHR4N8m) · [Store](https://smdz-studios.tebex.io/)

<sub>Copyright © 2026 SMDZ Studios. All rights reserved.</sub>

</div>
