<div align="center">

# Frequently asked questions

Common questions and troubleshooting.

[Home](README.md) · [Installation](INSTALL.md) · [Support](SUPPORT.md)

</div>

---

[Git & deployment](#git--deployment) · [Settings & compatibility](#settings--compatibility) · [Troubleshooting](#troubleshooting)

## Git & deployment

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
| Gray | Missing address or password. |

Use **Test RCON** for an immediate check. The password must match server.cfg without the surrounding quotation marks. Checks use a read-only server variable query approximately every 30 seconds while the app is visible. They do not restart resources, but may appear in FXServer logs.

</details>

## Settings & compatibility

<details>
<summary><strong>Where are my settings and password stored?</strong></summary>

Settings are stored in `%LOCALAPPDATA%\\CFX-AutoPull\\config.json`. Windows DPAPI protects saved passwords for the current Windows user. Changing the endpoint clears the previous password; clearing the password field removes the saved credential. Failed credential recovery pauses automatic monitoring. If configuration loading fails, automatic saving is disabled to avoid overwriting the existing file; back it up before using Save settings.

</details>

<details>
<summary><strong>Can I monitor several servers or build NUI assets automatically?</strong></summary>

The app supports multiple local repositories and one RCON endpoint. Multiple server endpoints, automatic NUI builds and built-in application updates are not currently supported.

</details>

<details>
<summary><strong>Does monitoring continue when I close the app?</strong></summary>

No. Minimize it instead to keep automatic synchronization running. See [Enable automation](INSTALL.md#6-enable-automation) for Windows startup options.

</details>

<details>
<summary><strong>Is it suitable for a production server?</strong></summary>

CFX AutoPull is intended for development. Resource restarts can disrupt players, and live FXServer integration is still being validated. Test with your own resources before relying on automation.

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
| No RCON response | Check IP, UDP port, password, firewall and server status. |
| Git updated, RCON unconfirmed | Check FXServer before restarting manually; a timed-out command may have executed. |


---

[Back to CFX AutoPull](README.md)
