<div align="center">

# Installation & usage

From download to your first automatic deployment.

[Home](README.md) · [Installation](INSTALL.md) · [FAQ](FAQ.md) · [Changelog](CHANGELOG.md) · [Support](SUPPORT.md) · [Security](SECURITY.md)

</div>

---

This guide covers CFX AutoPull v0.2.2 for development workflows for Windows x64.
No installer or Rust development tools are required.

## Quick navigation

[Requirements](#1-check-the-requirements) · [Download](#2-download-and-open-the-application) · [Git setup](#3-prepare-the-local-git-repository) · [RCON](#4-enable-rcon-on-fxserver) · [Configuration](#5-configure-cfx-autopull) · [Manual test](#6-test-the-first-deployment-manually) · [Automation](#7-enable-automatic-synchronization) · [Troubleshooting](#8-troubleshooting)

## 1. Check the requirements

- A Windows x64 computer.
- [Git for Windows](https://git-scm.com/download/win) or [GitHub Desktop](https://desktop.github.com/).
- A local clone of each repository, with authenticated access to its `origin` remote.
- A running FiveM or RedM development server for RCON deployment.
- Access to the actual resource files used by FXServer.

CFX AutoPull updates local files. It does not upload files over FTP, SFTP or SSH.
If FXServer runs on another machine, use a shared directory accessible to both
machines or run CFX AutoPull on the Windows server itself.

## 2. Download and open the application

1. Open the [official release page](https://github.com/smdz-studios/cfx-autopull/releases).
2. Under **Assets** of the desired published version, download **CFX-AutoPull-Portable.exe**.
3. Optionally download `SHA256SUMS.txt` and `LICENSE.txt` from the same release.
4. Move the executable to a permanent folder, for example `C:\Tools\CFX-AutoPull\`.
5. To verify the download, open PowerShell in that folder and run:

   ```powershell
   Get-FileHash .\CFX-AutoPull-Portable.exe -Algorithm SHA256
   ```

   Compare the hash with the value in `SHA256SUMS.txt`. Do not run a file with a mismatched hash.
6. Double-click `CFX-AutoPull-Portable.exe`. No installation wizard is needed.
   Windows may warn about an unsigned application; verify the official source
   and checksum before deciding whether to run it. Do not disable Windows security.

## 3. Prepare the local Git repository

1. In GitHub Desktop, clone your resource repository if it is not already cloned.
2. Select the resource directory that FXServer actually reads. For example:

   ```text
   D:\FXServer\server-data\resources\[local]\example_resource
   ```

   The directory must be the Git repository root, not its parent or a subdirectory.
   For automatic deployment, it must contain `fxmanifest.lua` or `__resource.lua`.
3. Check out the branch you want to monitor, such as `main`.
4. Run **Fetch origin** in GitHub Desktop to verify that Git can access the remote.
   For private repositories, the Git executable used by CFX AutoPull must also
   have working non-interactive credentials (for example via Git Credential Manager).
   GitHub Desktop sign-in alone may not supply those credentials to other processes.
5. Commit, stash or otherwise safely resolve any local changes before monitoring.
   CFX AutoPull does not discard your changes, switch branches or push commits.

If the repository is already cloned elsewhere, do not clone on top of existing
files. Move or configure the resource carefully so that the server uses the
same working directory. Avoid concurrent Git operations on monitored folders.

## 4. Enable RCON on FXServer

Skip this section if you only want Git synchronization.

1. Stop your development server before editing its configuration.
2. Open the active `server.cfg`.
3. Add or update the RCON password directive:

   ```cfg
   rcon_password "REPLACE_WITH_YOUR_OWN_STRONG_PASSWORD"
   ```

   Use a unique random password, not the example. This version accepts ASCII
   letters, digits and these symbols: `-_.!@#$%^&*+=`. Do not use spaces.
4. Save the file and start your server.
5. Check the server's UDP endpoint. The usual default port is `30120`;
   use your actual configured port if different.
6. Keep RCON accessible only from localhost or a trusted private network/VPN.
   RCON sends credentials unencrypted over UDP. Do not expose it directly to the
   public internet. If connecting remotely, restrict firewall access to trusted hosts.

Never commit the real RCON password to a public or private source repository.
Keep it in a local server configuration excluded from version control.

## 5. Configure CFX AutoPull

1. Open the application.
2. Under **Development server**, fill in the fields:

   | Field | Example | Meaning |
   | --- | --- | --- |
   | RCON endpoint | `127.0.0.1:30120` | Server IP address and UDP port |
   | Password | Your own RCON password | Must match the server configuration |
   | Interval (seconds) | `15` | Delay between completed checks (5–3600 seconds) |

   Use the loopback address only when the server runs on the same machine.
   The current version accepts numeric IP addresses, not hostnames.
3. Click **+ Add repository** under **Repositories**.
4. Fill in the repository fields:

   | Field | Example | Meaning |
   | --- | --- | --- |
   | Local root | `D:\FXServer\server-data\resources\[local]\example_resource` | Full local Git root path |
   | Branch | `main` | Branch already checked out locally |
   | Resource | `example_resource` | Exact FXServer resource name |
   | Monitor | Enabled | Include this repository in sync operations |
   | Auto deploy | Enabled | Send RCON commands after a successful Git update |

5. Leave **Auto deploy** unchecked if you only want to update the Git files.
6. Repeat for each additional repository if needed.
7. Click the gear icon at the top right to open **Settings**, then choose your preferred language from the flag list. Theme and Credits are also available there. The interface updates immediately and the preference is saved automatically. Technical activity logs remain in English.
8. Settings are saved automatically after editing. **Save settings** can also
   be used to save immediately.

The endpoint, repositories, interval, theme, language and Automatic sync switch are
remembered across application restarts. The RCON password is encrypted by
Windows DPAPI for the current Windows user and stored in the local configuration,
not as plaintext. It cannot normally be decrypted under another Windows account
or on another machine. Changing the server endpoint clears the previous password;
enter the correct password for the new server. Clear the password field to
remove the saved credential. A failed credential recovery pauses automatic
monitoring until you configure the password again. Existing v0.1.0 settings
remain compatible.

If Automatic sync was enabled, monitoring resumes when the application opens.
Disable it before closing if you do not want automatic deployment on the next launch.
If a configuration file cannot be read, automatic saving is disabled to avoid
overwriting it; back up the original before using Save settings to replace it.

### RCON connection indicator

The Development server header displays the result of the most recent authenticated RCON check.

| Indicator | Meaning |
| :--- | :--- |
| Green | RCON responded successfully. |
| Red | RCON is unavailable or authentication failed. |
| Yellow | A check is pending or in progress. |
| Gray | Endpoint or password is missing or invalid. |

The app checks approximately every 30 seconds when configured and visible, deferring checks during synchronization where possible. It queries `sv_maxclients` without changing its value or restarting resources. These checks may appear in the FXServer console. The green indicator confirms the latest RCON response, not the state of individual resources.

## 6. Test the first deployment manually

1. Start FXServer and make sure the configured resource is available.
2. Keep **Automatic sync** disabled while testing.
3. Confirm that the RCON indicator is green if Auto deploy is enabled.
4. Push a test commit that changes a tracked resource file from a different working copy.
5. Click **Sync now** to check all monitored repositories, or **Sync resource** to check a single repository.
6. If the update changes the tracked file tree and Auto deploy is enabled, CFX AutoPull sends:

   ```text
   refresh
   ensure example_resource
   ```

7. Inspect the FXServer console to confirm successful resource startup, then test in-game.

An up-to-date repository, an empty commit or an update with an unchanged final Git tree does not trigger a restart. There is no unconditional deploy button. If a deployment fails after Git updates, inspect the server and restart the intended resource manually from the server console when safe.

## 7. Enable automatic synchronization

1. Enable **Monitor** for each repository to check.
2. Enable **Auto deploy** for each resource that should restart after an update.
3. Enable **Automatic sync**.
4. Leave CFX AutoPull running. GitHub Desktop does not need to remain open.
5. Push a test commit to the monitored branch from a different working copy,
   or another computer. For this test, do not manually pull the commit into the
   monitored working copy.
6. CFX AutoPull checks the remote, fetches the commit and performs a
   fast-forward-only update if the local working copy is clean.
7. If the update changes the tracked file tree and Auto deploy is enabled,
   CFX AutoPull sends `refresh`, then `ensure <resource>`.
8. Inspect the Activity panel and FXServer console, then test in-game.

To pause scheduled checks, uncheck **Automatic sync**. An operation already
running may finish. Minimizing the window keeps the scheduler running independently of the UI. Closing the application stops monitoring.

### Launch with Windows

Open **Settings** using the gear icon:

- Enable **Start with Windows** to register CFX AutoPull for the current Windows user at sign-in.
- Enable **Start minimized** to start in the taskbar when launched by Windows. This option is available only when Windows startup is enabled.
- Keep **Automatic sync** enabled if you want repository monitoring to resume automatically.

Both options are saved. Open the app from the taskbar to view its logs. RCON health checks resume when the window is visible. No administrator permissions are required for per-user startup registration. If you move the portable executable, disable and re-enable Windows startup to update its registered path. Disable Windows startup before removing the executable.

## 8. Troubleshooting

See the [FAQ](FAQ.md) for additional answers.

| Message or symptom | What to do |
| --- | --- |
| Git not found | Install Git for Windows or GitHub Desktop; restart CFX AutoPull. |
| Git operation timed out | Inspect the repository and network; retry only after confirming no Git operation remains active. |
| Git fetch failed | Check the network, origin remote and non-interactive Git credentials. |
| Repository directory not found | Enter the full path to an existing local clone. |
| Select the root directory | Choose the actual Git working-tree root. |
| Expected branch | Check out the configured branch in GitHub Desktop. |
| Local changes detected | Preserve your changes by committing or stashing them before retrying. |
| Git merge failed | Inspect the local and remote branch history; resolve divergence manually. |
| No resource manifest found | Point the repository at the correct FXServer resource root. |
| Invalid resource name | Use letters, digits, underscores or hyphens; enter the exact resource name. |
| No RCON response | Check the endpoint, UDP port, password, firewall and server status. |
| Git updated, RCON unconfirmed | Inspect the server console; restart the resource manually if appropriate. |
| Git up to date but resource not restarted | Expected behavior; no new tracked file changes were applied. |

Avoid repeating a restart after an RCON timeout without checking the server console: the command may already have executed.

## 9. Update or remove CFX AutoPull

To update, close the application, download the new official executable, verify
its checksum and replace the old executable. Review the new release notes.

To remove the portable application, disable **Start with Windows**, close it and delete the executable.
To also remove its saved settings, delete this directory after backing up any
settings you want to keep:

```text
%LOCALAPPDATA%\CFX-AutoPull\
```

This does not delete your Git repositories or FXServer resources.

## 10. Current limitations and support

Use the published Windows build for development workflows. See the release and CI results for build validation;
live FXServer integration and interactive UI testing are still pending.
The current version supports multiple repositories but one RCON endpoint.
There is no installer, remote file transfer, built-in NUI build, automatic
application updater. Only a changed Git file tree may trigger a restart, including changes to documentation tracked in that resource repository.

Use a development server, not a production server with active players.

Report problems through [GitHub Issues](https://github.com/smdz-studios/cfx-autopull/issues).
Include the app version, steps to reproduce and sanitized Activity logs.
Never include credentials, access tokens or sensitive server details.
See [SECURITY.md](SECURITY.md) for private vulnerability reporting.

---

<div align="center">

**SMDZ Studios** · [Website](https://smdzstudios.com/) · [Discord](https://discord.gg/6HPcHR4N8m) · [Store](https://smdz-studios.tebex.io/)

<sub>Copyright © 2026 SMDZ Studios. All rights reserved.</sub>

</div>
