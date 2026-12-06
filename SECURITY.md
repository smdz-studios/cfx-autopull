<div align="center">

# Security policy

Safe usage and responsible vulnerability disclosure.

[Home](README.md) · [Installation](INSTALL.md) · [FAQ](FAQ.md) · [Changelog](CHANGELOG.md) · [Support](SUPPORT.md) · [Security](SECURITY.md)

</div>

---

## Supported versions

Security fixes are intended for the newest supported published version. Older versions are not guaranteed to receive backported fixes. Check [Releases](https://github.com/smdz-studios/cfx-autopull/releases) before reporting.

## Report a vulnerability

[Report a vulnerability privately](https://github.com/smdz-studios/cfx-autopull/security/advisories/new)

Include the affected version, environment, security impact, minimal reproduction steps and sanitized logs. Do not publish exploit details, credentials or sensitive server information in Issues or Discord channels. If private GitHub reporting is unavailable, contact SMDZ Studios through its official support channels to arrange a private report.

## Secure configuration

| Area | Recommendation |
| :--- | :--- |
| RCON | Use a strong, unique password. Restrict UDP access to localhost or a trusted private network/VPN. |
| Credentials | Never commit passwords or tokens. Windows DPAPI protects saved RCON credentials under the current Windows user. |
| Git | Monitor trusted repositories and branches; configure authentication securely. |
| Deployment | Test updates on a development server. Avoid concurrent Git operations on monitored folders. |
| Downloads | Use official GitHub Releases and verify SHA-256 checksums. |

> [!WARNING]
> RCON traffic is unencrypted. DPAPI protects saved credentials at rest, not in transit. A checksum is not a digital code signature.

## Responsible disclosure

Only test systems and repositories you own or have explicit permission to test. Avoid accessing third-party data or disrupting services. Allow maintainers an opportunity to investigate before publishing technical details.

No monetary bounty or fixed response time is promised.

---

<div align="center">

**SMDZ Studios** · [Website](https://smdzstudios.com/) · [Discord](https://discord.gg/6HPcHR4N8m) · [Store](https://smdz-studios.tebex.io/)

<sub>Copyright © 2026 SMDZ Studios. All rights reserved.</sub>

</div>
