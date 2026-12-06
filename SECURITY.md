# Security policy

CFX AutoPull interacts with Git repositories and FXServer RCON endpoints.
Protecting credentials and preventing unintended deployments are important
parts of the project's design.

## Supported versions

Security fixes are intended for the newest supported published version.
Older developer previews are not guaranteed to receive backported fixes.
Check [Releases](https://github.com/smdz-studios/cfx-autopull/releases) before reporting.

## Report a vulnerability

Please use GitHub's private vulnerability reporting feature:

[Report a vulnerability privately](https://github.com/smdz-studios/cfx-autopull/security/advisories/new)

Include:

- The affected version and environment.
- A description of the security impact.
- Minimal, reproducible steps using a test environment.
- Sanitized logs or screenshots where useful.

Do not post exploit details, credentials or sensitive server information in
public Issues or Discord channels. If private GitHub reporting is unavailable,
contact SMDZ Studios through its official support channels to arrange a private
report. Do not share live credentials.

## Secure configuration

| Area | Recommendation |
| :--- | :--- |
| RCON | Use a strong, unique password and restrict UDP access to localhost or a trusted private network/VPN. |
| Credentials | Never commit passwords or tokens. Windows DPAPI protects saved RCON passwords under the current Windows user account. |
| Git | Use trusted repositories and branches; keep authentication configured securely. |
| Deployment | Test updates on a development server. Avoid concurrent Git operations on monitored folders. |
| Downloads | Download from official GitHub Releases and verify SHA-256 checksums. |

> [!WARNING]
> RCON traffic is unencrypted. DPAPI protects saved credentials at rest, not
> credentials transmitted over the network. A checksum verifies file integrity
> against the published checksum; it is not a digital code signature.

## Responsible disclosure

Only test systems and repositories you own or have explicit permission to test.
Avoid accessing third-party data or disrupting services. Allow the maintainers
an opportunity to investigate before publishing technical vulnerability details.

No monetary bounty or fixed response time is promised.

---

[Support](SUPPORT.md) · [Installation](INSTALL.md) · [License](LICENSE)

Copyright © 2026 SMDZ Studios. All rights reserved.
