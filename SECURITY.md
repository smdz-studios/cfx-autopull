<div align="center">

# Security policy

Secure configuration and vulnerability reporting.

[Home](README.md) · [Installation](INSTALL.md) · [Support](SUPPORT.md)

</div>

---

## Supported versions

Security reports are evaluated against the latest official [published version](https://github.com/smdz-studios/cfx-autopull/releases/latest). Use the newest release when possible. Older releases, modified builds and unofficial distributions are not maintained; mandatory legal obligations remain unaffected.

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

- Test only systems and repositories you own or have explicit authorization to test. Do not target other users, obtain credentials, disrupt services or access unrelated data.
- Share only the minimum information necessary to reproduce the issue; remove personal data, tokens, private URLs and RCON passwords.
- Coordinate disclosure privately and allow a reasonable opportunity to investigate and remediate. If a fix is not available, discuss safe disclosure with the maintainer.
- Reports do not authorize testing SMDZ Studios infrastructure or grant rights to modify or redistribute proprietary code. Lawful security research and mandatory rights remain unaffected.

No bounty, guaranteed response time or guaranteed fix is promised. Good-faith reports are welcome.

## Distribution integrity

Download only from the official GitHub releases. Verify the SHA-256 checksum against the official published value; do not treat it as a digital signature or proof of authenticity on its own. Do not disable Windows security. Keep Git and Windows updated, use least-privilege accounts and maintain backups of your resources. If credentials are exposed, rotate them before sharing further diagnostics.

For suspected unauthorized redistribution, impersonation or license violations, contact SMDZ Studios through [Support](SUPPORT.md) rather than filing a public vulnerability report. See the [license](LICENSE) for usage rights.

---

[Back to CFX AutoPull](README.md)
