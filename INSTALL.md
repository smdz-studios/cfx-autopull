<div align="center">

# Installation & usage

Set up your first automatic resource update.

[Home](README.md) · [FAQ](FAQ.md) · [Changelog](CHANGELOG.md)

</div>

---

## 1. Download

- Windows x64 and [Git](https://git-scm.com/download/win) or [GitHub Desktop](https://desktop.github.com/) are required.
- Download **CFX-AutoPull-Portable.exe** from the [latest official release](https://github.com/smdz-studios/cfx-autopull/releases/latest). Use unmodified official copies under the [license](LICENSE).
- Save it in a permanent folder, such as `C:\Tools\CFX-AutoPull\`, and open it. No installer or Rust toolchain is required.

To verify the executable, download `SHA256SUMS.txt` from the same release and run PowerShell in its folder:

```powershell
Get-FileHash .\CFX-AutoPull-Portable.exe -Algorithm SHA256
```

Compare the hash against the published value. Do not run a mismatched file. Windows may warn about the unsigned executable; verify its source and checksum without disabling Windows security.

## 2. Prepare your repository

1. Clone your resource using Git or GitHub Desktop into the folder FXServer uses.
2. Check out the branch to monitor, for example `main`.
3. Verify that **Fetch origin** works and that Git can authenticate without an interactive prompt.
4. Commit or stash local edits before starting automatic synchronization.

Example resource root:

```text
D:\FXServer\server-data\resources\[local]\example_resource
```

Select the Git repository root, not its parent. CFX AutoPull uses the existing remote named `origin` from the local Git configuration; no repository URL needs to be entered. To verify it, open a terminal in the repository and run `git remote get-url origin`. Auto deploy requires `fxmanifest.lua` or `__resource.lua` in that directory. Do not clone over existing files or operate on a monitored repository concurrently.

## 3. Enable RCON (optional)

Skip this step if you only want Git synchronization.

### With txAdmin (recommended)

1. Open txAdmin and go to **Settings → FXServer**.
2. Find **Additional Arguments** and append the following argument, keeping any existing arguments:

   ```text
   +set rcon_password "REPLACE_WITH_YOUR_OWN_STRONG_PASSWORD"
   ```

3. Replace the placeholder with your own strong, unique password without spaces or control characters.
4. Save the settings, then stop and start FXServer completely.
5. Enter the same password in CFX AutoPull without surrounding quotation marks and click **Test RCON**.

> [!IMPORTANT]
> On FXServer builds where `rcon_password` is read-only, setting it only in `server.cfg` may not enable RCON. The startup argument above is the recommended method and has been verified with a txAdmin-managed development server. Do not try to change the variable through the live server console.

### Without txAdmin

Add the same `+set rcon_password "REPLACE_WITH_YOUR_OWN_STRONG_PASSWORD"` argument to your existing FXServer launch command or startup script, preserving the other arguments. Restart FXServer completely.

If you also define the password in `server.cfg`, remove the duplicate setting to avoid ambiguity.

> [!WARNING]
> RCON sends credentials unencrypted over UDP. Restrict access to localhost or a trusted private network/VPN. Never commit your real password or share startup arguments containing it. See [Security](SECURITY.md).

## 4. Configure the application

Under **Development server**:

| Field | Example | Description |
| :--- | :--- | :--- |
| RCON endpoint | `127.0.0.1:30120` | Server IP or localhost and actual UDP port. |
| Password | Your RCON password | Same password as the FXServer startup argument. |

Use `127.0.0.1` when FXServer runs on the same machine. If RCON is configured, click **Test RCON** and wait for the connection indicator to turn green. Enter the password without surrounding quotation marks. The indicator reflects the last RCON test; there is no periodic RCON polling.

Click **Discover repositories** to find recent GitHub Desktop repositories and local Git folders, or **+ Add repository** to configure one manually. Newly discovered repositories are added with monitoring and deployment disabled until you enable them. Expand **Repository settings** to edit these fields:

| Field | Example | Description |
| :--- | :--- | :--- |
| Local root | `D:\FXServer\server-data\resources\[local]\example_resource` | Git repository root. |
| Branch | `main` | Branch already checked out locally. |
| Resource | `example_resource` | Exact FXServer resource name. |
| Monitor | Enabled | Include in automatic and global sync. |
| Auto deploy | Enabled | Reload the resource after tracked files change. |

Leave Auto deploy disabled for Git-only synchronization. Add more repositories as needed.

The first launch includes a eight-step guided tutorial with animated highlights, progress and a language selector on the welcome screen. Use Next or Previous at any time, or Skip tutorial. To replay it, open **Settings → Help & about → Repeat tutorial**.

Settings are saved automatically. The gear opens six categories: General (language, tooltips, configuration folder and exit confirmation), Appearance (theme), Windows startup, Activity, Updates and Help & about.

## 5. Test the first update

1. Keep **Automatic sync** disabled initially.
2. Start FXServer and confirm the RCON indicator is green if using Auto deploy.
3. Push a test commit that changes a tracked resource file from a different working copy.
4. Click **Sync now** for all monitored repositories or **Sync resource** for one repository.
5. Check the repository card, activity log and FXServer console. On launch, the activity log summarizes configuration, Git detection, repository counts, automatic synchronization and RCON test results. RCON state changes are logged once without periodic polling.

The session statistics strip counts successful repository checks (including unchanged repositories), file-changing updates, deployments with RCON replies and Git/deployment failures. Counters reset when the application fully exits, not when it is hidden. RCON replies do not guarantee that the resource started successfully. Activity can be filtered, searched, copied or exported as TXT. Hide idle logs suppresses routine automatic checks without changes.

When tracked files change and Auto deploy is enabled, the application sends:

```text
refresh
ensure example_resource
```

An unchanged repository or empty commit does not trigger a restart. Confirm successful resource startup in the server console; an RCON reply alone is not proof of success.

## 6. Enable automation

In the top synchronization toolbar, set **Interval (seconds)** (5–3600, default 15). It is the delay after each completed synchronization cycle. Use **Save settings** to save immediately, or let the app save automatically. Enable **Automatic sync** and leave the program running. Clicking the Windows close button (X) hides CFX AutoPull in the notification area next to the clock and keeps monitoring active. Left-click the icon to reopen the window; right-click for synchronization, monitoring and exit controls. If the tray cannot be created, the app minimizes to the taskbar instead.

To launch at Windows sign-in, open **Settings**:

| Setting | Effect |
| :--- | :--- |
| Start with Windows | Launch for the current Windows user. |
| Start minimized | Launch in the notification area; available only with Windows startup enabled. |

Automatic sync must be enabled separately. To stop monitoring without exiting, disable Automatic sync. Use **Settings → Minimize to tray** to hide the window. To quit completely, open **Settings → Exit application** or use the tray menu. The confirmation can be disabled or re-enabled under General. Any active synchronization is allowed to finish before the program exits. Window size, position and maximized state are remembered. Windows network status is used to pause scheduled Git checks when offline; it does not guarantee GitHub is reachable.

### Configuration folder

Open **Settings → General → Change folder** to choose where config.json is stored. The current configuration is copied to the selected folder and the previous file is retained as a backup. A different existing configuration is not overwritten. The location is remembered in `%LOCALAPPDATA%\\CFX-AutoPull\\config-location.json`. Keep the selected folder accessible and private; saved RCON credentials remain protected by Windows DPAPI.

## 7. Update or uninstall

**Update:** check for a new version in Settings → Updates or use the update notification in the header. Automatic checks can be disabled in Settings → Updates. When an update is available, open the official release page, quit using Settings → Exit application, verify the new executable and replace the old one. Your settings are retained. The app does not download or install updates automatically.

**Uninstall:** disable Start with Windows, select Settings → Exit application and delete the executable. To remove saved settings as well, back up and delete:

```text
%LOCALAPPDATA%\CFX-AutoPull\
```

If you selected a custom configuration folder, remove its config.json and any retained backups separately only if you no longer need them. This does not delete your repositories or resources. If you move the executable, disable and re-enable Windows startup to update its registered path.

---

Having trouble? See the [FAQ and troubleshooting](FAQ.md) or [contact support](SUPPORT.md).
