<div align="center">

# Changelog

Release history and source commits.

[Home](README.md) · [Releases](https://github.com/smdz-studios/cfx-autopull/releases)

</div>

---

## v0.2.6 — Development release

- Redesign Credits with locally embedded Discord, Tebex, website and GitHub SVG icons and updated studio attribution (2024–2026).
- Check official GitHub releases asynchronously on launch and every six hours while the application is visible.
- Add a manual update check in Credits and a persistent automatic-check preference in Settings.
- Notify users of newer downloadable versions without installing or replacing the executable.
- Add version comparison and release validation tests.

**Commits:** [`7b18da9`](https://github.com/smdz-studios/cfx-autopull/commit/7b18da928f35ad96321625910536788f756f3e70) · [`841066b`](https://github.com/smdz-studios/cfx-autopull/commit/841066bb760bfdf0125bc9bba0a824d1f817b7e3) · [`c22e0de`](https://github.com/smdz-studios/cfx-autopull/commit/c22e0de953633bbf4a01f16b68bde8e66260454d) · [`d5bab0d`](https://github.com/smdz-studios/cfx-autopull/commit/d5bab0d7787448882cb80725130eb3b6d50d4c64)

## v0.2.5 — Development release

- Remove redundant information glyphs that may render as squares.
- Add a persistent, localized Show tooltips setting, enabled by default.
- Keep visible RCON diagnostics independent of the tooltip preference.
- Clarify the RCON password tooltip.

**Commits:** [`6fe45d5`](https://github.com/smdz-studios/cfx-autopull/commit/6fe45d5d52c0a0f8929dc1375eef06a8a4bcbbc2) · [`92a623a`](https://github.com/smdz-studios/cfx-autopull/commit/92a623ad6b1578723b3784b33656822e1a059570)

## v0.2.4 — Development release

- Add contextual help to synchronization, deployment, repository fields, RCON and application preferences in all 11 interface languages.
- Add visible information indicators next to Monitor and Auto deploy.
- Test tooltip translation coverage.

**Commits:** [`ffa57f3`](https://github.com/smdz-studios/cfx-autopull/commit/ffa57f3bbe28eb78638713a439dd768a6b8622b9) · [`841607d`](https://github.com/smdz-studios/cfx-autopull/commit/841607dce7002ecbfb0900ff8ed6fd64b9eeb226)

## v0.2.3 — Development release

- Accept RCON password tokens without arbitrary punctuation restrictions and support localhost endpoints.
- Send RCON commands without a trailing NUL byte.
- Distinguish invalid configuration, missing credentials, rejected authentication, disabled RCON and connection failures.
- Add a manual RCON test and localized validation messages.

**Commit:** [`338e591`](https://github.com/smdz-studios/cfx-autopull/commit/338e591c38c39114c5c523987d766d514b3fc0c4)

## Unreleased

- Document the verified txAdmin RCON startup method and explain how local Git clones supply the remote URL. ([`53928f1`](https://github.com/smdz-studios/cfx-autopull/commit/53928f17e0c559490c994c258a3bb75f328113ff))

- Simplify the product overview, installation guide, FAQ and support policies; consolidate repeated information. ([`5c5ccd8`](https://github.com/smdz-studios/cfx-autopull/commit/5c5ccd82f56e495be3a57547822f17e4e8afbf59))

## v0.2.2 — Development release

- Expand the activity console to the full panel width with a non-overlay scrollbar and wrapped messages.
- Remove the studio label from the main header and retain attribution in Credits.
- Update the slogan to **Push, Pull, Test.** and add a brief opening transition.

- Add persistent Start with Windows and dependent Start minimized options.
- Keep automatic monitoring independent of GUI rendering, including when minimized.
- Prevent duplicate application instances and cap queued activity messages.

- Run refresh and ensure only after an update changes the tracked file tree.
- Replace unconditional deployment with per-resource synchronization.
- Add tests for unchanged trees and unattended scheduling.

[Release](https://github.com/smdz-studios/cfx-autopull/releases/tag/v0.2.2) · **Commits:** [`367e484`](https://github.com/smdz-studios/cfx-autopull/commit/367e484cf846ea042fa9d4cf8e7dc9145ceecf20) · [`c76bf64`](https://github.com/smdz-studios/cfx-autopull/commit/c76bf642abd87a2177da24eafe86d87bba34e575) · [`7a572f3`](https://github.com/smdz-studios/cfx-autopull/commit/7a572f376fb83cb7a842a3e0260970f72262bba6) · [`d700334`](https://github.com/smdz-studios/cfx-autopull/commit/d700334adb31505c8d40267ff43c92c831c017db)

## v0.2.1 — Development release

### Interface

- Color activity log tags independently of the message text, with light and dark theme palettes.
- Show a live RCON status indicator in the Development server header.
- Translate connection states into all 11 supported interface languages.

- Check RCON authentication with a read-only server variable query, without restarting resources.
- Invalidate stale connection results when the endpoint or password changes.
- Add tests for log tag parsing and authenticated UDP health checks.

[Release](https://github.com/smdz-studios/cfx-autopull/releases/tag/v0.2.1) · **Commits:** [`5b8b60d`](https://github.com/smdz-studios/cfx-autopull/commit/5b8b60d90c9a1047f9abf2dd748f3a02df438acf) · [`9980bb1`](https://github.com/smdz-studios/cfx-autopull/commit/9980bb1bef6692b9a44fd995f9ee292c64527b8a) · [`c7bd17f`](https://github.com/smdz-studios/cfx-autopull/commit/c7bd17fb5faff70b437bb9cbab807370b106d6f7)

## v0.2.0 — Development release

[Release](https://github.com/smdz-studios/cfx-autopull/releases/tag/v0.2.0)

### Reliability

- Limit individual Git operations to 90 seconds and bound captured output.
- Skip empty and duplicate repository paths; recheck the resource manifest after updating.
- Exercise local Git fast-forward updates and dirty-worktree protection, UDP command ordering and authentication rejection, and repeated settings writes.

- Add a categorized FAQ with collapsible questions and answers.
- Restore the complete contribution, security and support policies.
- Link release history to the relevant Git commits.

**Commits:** [`a4e876f`](https://github.com/smdz-studios/cfx-autopull/commit/a4e876f79062533092186ca651e7a801c1ab1add) · [`b2971c5`](https://github.com/smdz-studios/cfx-autopull/commit/b2971c5b986aea298e32d2284305f49e6d646abf) · [`d6c31f0`](https://github.com/smdz-studios/cfx-autopull/commit/d6c31f01fba987786501e2ee5655a189cb28cd29) · [`fb215c3`](https://github.com/smdz-studios/cfx-autopull/commit/fb215c3a2a911d9ba4efa1799e19fd960af726d4)

## v0.1.3 — Developer Preview

[Release](https://github.com/smdz-studios/cfx-autopull/releases/tag/v0.1.3) · **Commits:** [`faa841d`](https://github.com/smdz-studios/cfx-autopull/commit/faa841d1151ee42b612a8130dcc7c5aab393d829) · [`c51cd6e`](https://github.com/smdz-studios/cfx-autopull/commit/c51cd6eed813a49416d26c0fc5a8c4d5d021a479) · [`8708da6`](https://github.com/smdz-studios/cfx-autopull/commit/8708da6227a8bf8465e9c2e8c044ca1cbc32f33f) · [`feafc7e`](https://github.com/smdz-studios/cfx-autopull/commit/feafc7ee6fff2d162062e5f151475a6aa03870a7)

- Dedicated Settings window accessible via an SVG gear icon in the top-right corner.
- Embedded SVG flag icons for all 11 supported interface languages.

- Language, theme and Credits now live in Settings.
- Refreshed repository documentation and visual identity.

- Existing configuration, saved language preference and encrypted RCON credentials.

## v0.1.2 — Developer Preview

[Release](https://github.com/smdz-studios/cfx-autopull/releases/tag/v0.1.2) · **Commits:** [`9a246de`](https://github.com/smdz-studios/cfx-autopull/commit/9a246de42e4461d35b05dddf157140d5d6efc1d9) · [`8a20e1c`](https://github.com/smdz-studios/cfx-autopull/commit/8a20e1c692c44bdfd6f81a9ae440bb4dc8a7bd8a) · [`3ac7f99`](https://github.com/smdz-studios/cfx-autopull/commit/3ac7f9947322b4837273a3f6d7a125af1970f5e2) · [`ec08848`](https://github.com/smdz-studios/cfx-autopull/commit/ec08848d8e88e10860bd5cc5771428e99ee769ec) · [`5ff7226`](https://github.com/smdz-studios/cfx-autopull/commit/5ff7226a91c32ca66623fc12f98a64a53d09a9eb) · [`5f32299`](https://github.com/smdz-studios/cfx-autopull/commit/5f32299060b88de1570b54b452b1894cfa4a5ef3)

- Add an in-app language selector with automatic preference persistence.
- Translate the interface into English, Spanish, German, French, Portuguese (Portugal and Brazil), Italian, Dutch, Polish, Turkish and Russian.
- Keep technical activity messages in English for consistent troubleshooting.

## v0.1.1 — Developer Preview

[Release](https://github.com/smdz-studios/cfx-autopull/releases/tag/v0.1.1) · **Commits:** [`dfcb9c5`](https://github.com/smdz-studios/cfx-autopull/commit/dfcb9c55b64c65e1f3f3d5e76443c55ea2b7c3b1) · [`9500b5a`](https://github.com/smdz-studios/cfx-autopull/commit/9500b5a588e203fd940f31862c3fbac0a6b56c05) · [`cbf0b1b`](https://github.com/smdz-studios/cfx-autopull/commit/cbf0b1bf3fbef4a48d376941bec9cf40eb6d972c) · [`2976b6c`](https://github.com/smdz-studios/cfx-autopull/commit/2976b6c6ce73c210e37482d28e32243061dfed88)

- Automatically save repository settings, server endpoint, interval, theme and monitoring state.
- Remember the RCON password using Windows DPAPI (current Windows user).
- Clear the previous password when the server endpoint is changed.
- Preserve settings from v0.1.0 and protect unreadable configuration files from automatic overwrites.
- Add an in-app Credits window with official Discord, store, website and GitHub links.
- Add credential protection and configuration migration tests.

## v0.1.0 — Developer Preview

[Release](https://github.com/smdz-studios/cfx-autopull/releases/tag/v0.1.0) · **Commits:** [`32d28d9`](https://github.com/smdz-studios/cfx-autopull/commit/32d28d90c47ea5c712683afce85790c682e5ef01) · [`1870842`](https://github.com/smdz-studios/cfx-autopull/commit/18708426b756b740affd446a49b0e21318750551) · [`98acbf5`](https://github.com/smdz-studios/cfx-autopull/commit/98acbf554bd4839ae973c239f9fef7d975db031c) · [`c88785b`](https://github.com/smdz-studios/cfx-autopull/commit/c88785ba43e3bac221f47ffc54bacbf87c482017) · [`f0b35f9`](https://github.com/smdz-studios/cfx-autopull/commit/f0b35f94545d727362633fd3d1d18732d5f6ca61) · [`2bcab7c`](https://github.com/smdz-studios/cfx-autopull/commit/2bcab7c75f8c5f3dfea170a56db2af8603e5f06e)

- Native Rust desktop application foundation.
- Local Git repository monitoring and fast-forward-only updates.
- UDP RCON refresh and ensure with manual retry.
- Multiple repositories, one development server, session-only password.
- Local settings, light/dark mode and bounded activity log.
- Initial validation tests and successful Windows compilation. Live FXServer testing pending.

---

[Back to CFX AutoPull](README.md)
