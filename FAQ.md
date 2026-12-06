<div align="center">

# Frequently asked questions

Common questions and troubleshooting.

[Home](README.md) · [Installation](INSTALL.md) · [Support](SUPPORT.md)

</div>

---

[Git & deployment](#git--deployment) · [Settings & compatibility](#settings--compatibility) · [Troubleshooting](#troubleshooting)

## Git & deployment

<details>
<summary><strong>Why do I not need to enter the GitHub repository URL?</strong></summary>

CFX AutoPull uses the existing remote named `origin` in your local Git repository. GitHub Desktop configures it when you clone the repository. You can inspect it in GitHub Desktop under Repository → Repository settings → Remote, or run `git remote get-url origin` in the local repository. The folder must already be a Git clone; the application does not clone repositories or ask for a separate GitHub token. The Git executable must already have working credentials for private repositories.

</details>

<details>
<summary><strong>Can I use private repositories?</strong></summary>

Yes. The Git executable must be able to authenticate non-interactively to the configured origin. GitHub Desktop sign-in alone may not supply credentials to other processes; configure Git Credential Manager or your existing SSH credentials.

</details>

<details>
<summary><strong>Can I use a remote VPS?</strong></summary>

Yes, if CFX AutoPull can access the same resource directory used by FXServer and reach its RCON endpoint over a trusted network. Run the application on a Windows server or use a shared directory. RCON does not upload files; FTP and SFTP are not supported.

</details>

<details>
<summary><strong>What happens if I change files locally?</strong></summary>

The application skips dirty working trees and rejects non-fast-forward merges. It does not force-reset, switch branches or push commits. Pause monitoring while editing or using Git on the same working copy.

</details>

<details>
<summary><strong>Will documentation-only commits restart a resource?</strong></summary>

Yes, if they change the tracked Git file tree and Auto deploy is enabled. Empty commits or updates with an unchanged final file tree do not trigger deployment.

</details>

<details>
<summary><strong>Why does my resource not restart after a commit?</strong></summary>

Check Monitor, Auto deploy, branch, resource name and the activity log. If another Git client already applied the update, CFX AutoPull may find no new files to deploy. If a deployment failed after pulling, inspect FXServer and restart the intended resource manually if appropriate.

</details>

<details>
<summary><strong>What does the RCON indicator mean?</strong></summary>

| Color | Status |
| :--- | :--- |
| Green | Authenticated RCON response received. |
| Red | Invalid settings, unavailable server, rejected password or RCON disabled. |
| Yellow | Check pending or in progress. |
| Gray | Missing address or password, or not yet tested. |

Use **Test RCON** for an immediate check. The password must match the FXServer startup configuration without the surrounding quotation marks. A read-only RCON test runs once when opening the configured application and on manual request only. Editing credentials resets the status until you test again. The indicator shows the last test, not a continuous connection. Periodic Git checks send no RCON commands unless a deployment is needed.

</details>

<details>
<summary><strong>Why does RCON say it is disabled even though rcon_password is in server.cfg?</strong></summary>

Some FXServer builds treat `rcon_password` as read-only. In txAdmin, open **Settings → FXServer → Additional Arguments**, add `+set rcon_password "YOUR_STRONG_PASSWORD"`, save and fully restart FXServer. Then test RCON again in CFX AutoPull. See the [RCON setup guide](INSTALL.md#3-enable-rcon-optional). Setting the password in the live console will not work on these builds.

</details>

<details>
<summary><strong>Why are some GitHub Desktop repositories not found?</strong></summary>

Discovery reads recent repository-addition entries from GitHub Desktop's local logs and scans common Git folders. GitHub Desktop does not expose a supported complete repository-list API. Select a custom parent folder with Browse for repositories elsewhere. Discovery is local, bounded and never changes GitHub Desktop's database or enables automatic deployment.

</details>

## Settings & compatibility

<details>
<summary><strong>Is Linux supported?</strong></summary>

The official portable application supports Windows x64. A Linux release is not currently planned and has no estimated date.

</details>

<details>
<summary><strong>Is CFX AutoPull free, and may I modify or redistribute it?</strong></summary>

Official unmodified releases are free for personal and internal professional use, including commercial resource development. The project is proprietary, not open source. Public access to the source does not grant unrestricted modification, redistribution or code reuse. Share the official release link. See [LICENSE](LICENSE) for the full terms and exceptions.

</details>

<details>
<summary><strong>How do I replay the tutorial?</strong></summary>

Open Settings → Help & about → Repeat tutorial. The guide is optional and does not change repository or server settings. Finishing or skipping it saves the preference for future launches.

</details>

<details>
<summary><strong>Where are my settings and password stored?</strong></summary>

By default settings are stored in `%LOCALAPPDATA%\\CFX-AutoPull\\config.json`. You can choose a different folder in Settings → General → Change folder. The previous file is retained as a backup. Windows DPAPI protects saved passwords for the current Windows user. Changing the endpoint clears the previous password; clearing the password field removes the saved credential. Failed credential recovery pauses automatic monitoring. If configuration loading fails, automatic saving is disabled to avoid overwriting the existing file; back it up before using Save settings.

</details>

<details>
<summary><strong>Can I monitor several servers or build NUI assets automatically?</strong></summary>

The app supports multiple local repositories and one RCON endpoint. Multiple server endpoints and automatic NUI builds are not currently supported. The version checker notifies you of newer releases; installation remains manual.

</details>

<details>
<summary><strong>Does monitoring continue when I close the app?</strong></summary>

Yes, if Automatic sync is enabled. The Windows close button (X) hides the application in the Windows notification area (or minimizes to the taskbar if the tray is unavailable). To stop monitoring and quit completely, select Settings → Exit application or use the tray menu. Confirm the exit, or disable confirmation in General. Any active synchronization finishes before exit. See [Enable automation](INSTALL.md#6-enable-automation).

</details>

<details>
<summary><strong>Is it suitable for a production server?</strong></summary>

CFX AutoPull is designed for development workflows. Resource restarts can disrupt active players; use a development server and maintain backups.

</details>

## Troubleshooting

| Activity message or symptom | What to check |
| :--- | :--- |
| Git not found | Install Git or GitHub Desktop. |
| Git fetch failed | Verify network, origin remote and Git authentication. |
| Git operation timed out | Confirm no Git operation remains active before retrying. |
| Repository directory not found / invalid root | Select the actual local Git repository. |
| Expected branch | Check out the configured branch. |
| Local changes detected | Commit or stash your edits. |
| Git merge failed | Inspect divergent history and resolve manually. |
| No resource manifest found | Check the resource root and manifest. |
| Invalid resource name | Use the exact resource name with letters, digits, underscores or hyphens. |
| RCON disabled on server | Configure the password in the FXServer startup arguments and fully restart. See [RCON setup](INSTALL.md#3-enable-rcon-optional). |
| No RCON response | Check IP, UDP port, password, firewall and server status. |
| Git updated, RCON unconfirmed | Check FXServer before restarting manually; a timed-out command may have executed. |


---

[Back to CFX AutoPull](README.md)
