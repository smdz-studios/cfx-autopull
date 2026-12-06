# CFX AutoPull

**Push. Pull. Play.**

Native Rust desktop utility for FiveM and RedM development by SMDZ Studios.
CFX AutoPull is proprietary freeware; see [LICENSE](LICENSE).

## Status

Version 0.1.0 Developer Preview is available for Windows x64. Windows compilation
and automated tests passed; live FXServer and interactive UI testing are pending.

## Download and installation

- [Download the official release](https://github.com/smdz-studios/cfx-autopull/releases/tag/v0.1.0)
- [Step-by-step installation and usage guide](INSTALL.md)

## Initial functionality

- Monitor multiple local Git repositories without opening GitHub Desktop.
- Update the selected branch using fetch and fast-forward-only merge.
- Skip dirty worktrees, unexpected branches and divergent histories.
- Optionally send UDP RCON refresh and ensure after an update.
- Manual deployment retry, local settings, light/dark UI and session logs.

## Requirements

Git or GitHub Desktop with authenticated access to the repository. The local
Git root must be the actual resource directory read by FXServer (or a shared
directory). Remote file transfer is not included. Use a development server.

Enable RCON in server.cfg with a strong password. Use localhost or a private
network/VPN: the RCON protocol sends credentials unencrypted. Configure the
server endpoint and password in the app. Passwords are not written to disk.
Automatic monitoring and resource deployment are opt-in.

RCON replies are not a guarantee that a resource started successfully. If
Git updates but RCON fails, inspect the server and use Deploy only to retry.
Do not run concurrent Git operations on monitored repositories.

## Development

Rust stable with the Windows MSVC build tools. Maintainer commands:
`cargo fmt --check`, `cargo check`, `cargo test`, `cargo clippy`,
`cargo build --release`. No GitHub Actions required.

Support and vulnerability reporting: [SUPPORT.md](SUPPORT.md),
[SECURITY.md](SECURITY.md). External code contributions are not accepted.
