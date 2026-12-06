# CFX AutoPull

**Push. Pull. Play.**

Native Rust desktop utility for FiveM and RedM development by SMDZ Studios.
CFX AutoPull is proprietary freeware; see [LICENSE](LICENSE).

## Status

CFX AutoPull is available as a Windows x64 Developer Preview. See Releases for
published builds. Live FXServer and interactive UI testing are pending.

## Download and installation

- [Download the official release](https://github.com/smdz-studios/cfx-autopull/releases)
- [Step-by-step installation and usage guide](INSTALL.md)

## Initial functionality

- Monitor multiple local Git repositories without opening GitHub Desktop.
- Update the selected branch using fetch and fast-forward-only merge.
- Skip dirty worktrees, unexpected branches and divergent histories.
- Optionally send UDP RCON refresh and ensure after an update.
- Manual deployment retry, local settings, light/dark UI and session logs.
- In-app language selector with saved preference (11 interface languages in current development source).

## Requirements

Git or GitHub Desktop with authenticated access to the repository. The local
Git root must be the actual resource directory read by FXServer (or a shared
directory). Remote file transfer is not included. Use a development server.

Enable RCON in server.cfg with a strong password. Use localhost or a private
network/VPN: the RCON protocol sends credentials unencrypted. Configure the
server endpoint and password in the app. Settings are saved automatically and
RCON credentials are encrypted using Windows DPAPI for the current Windows user.
Automatic monitoring and resource deployment are opt-in; the monitoring switch
is remembered and resumes when the application is reopened.

RCON replies are not a guarantee that a resource started successfully. If
Git updates but RCON fails, inspect the server and use Deploy only to retry.
Do not run concurrent Git operations on monitored repositories.

## Development

Rust stable with the Windows MSVC build tools. Maintainer commands:
`cargo fmt --check`, `cargo check`, `cargo test`, `cargo clippy`,
`cargo build --release`. No GitHub Actions required.

Support and vulnerability reporting: [SUPPORT.md](SUPPORT.md),
[SECURITY.md](SECURITY.md). External code contributions are not accepted.
