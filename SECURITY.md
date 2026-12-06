<div align="center">

# Security policy

Secure configuration and vulnerability reporting.

[Home](README.md) · [Installation](INSTALL.md) · [Support](SUPPORT.md)

</div>

---

## Supported versions

Security fixes target the newest supported [published version](https://github.com/smdz-studios/cfx-autopull/releases/latest). Backports to older versions are not guaranteed.

## Report a vulnerability

[Submit a private vulnerability report](https://github.com/smdz-studios/cfx-autopull/security/advisories/new)

Include the affected version, environment, security impact and minimal reproduction steps with sanitized logs. Do not disclose exploit details or credentials publicly. If private GitHub reporting is unavailable, contact SMDZ Studios through [support](SUPPORT.md) to arrange private reporting.

## Safe configuration

| Area | Recommendation |
| :--- | :--- |
| RCON | Use a unique password and restrict UDP access to localhost or a trusted private network/VPN. |
| Credentials | Never commit passwords or tokens, including FXServer startup arguments containing secrets. Saved RCON passwords use Windows DPAPI under the current user account. |
| Git | Monitor trusted repositories and branches; use secure authentication. |
| Deployment | Use development servers and avoid concurrent Git operations. |
| Downloads | Verify the SHA-256 checksum against the official release. |

> [!WARNING]
> RCON traffic is unencrypted. DPAPI protects stored credentials, not network traffic. A checksum is not a digital code signature.

## Responsible disclosure

Only test systems you own or have explicit permission to test. Avoid disrupting services or accessing third-party data. Give maintainers an opportunity to investigate before publishing technical details. No bounty or fixed response time is promised.

---

[Back to CFX AutoPull](README.md)
