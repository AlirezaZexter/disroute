# Changelog

Notable changes to DisRoute are recorded here. The project follows Semantic Versioning while it remains in preview.

## [Unreleased]

## [0.5.11] - 2026-11-28

- Community connections and failover now use the public IP that passed the isolated probe. Verify the Discord gateway response through the active bridge before reporting a successful connection.
- Reuse recent scan results for matching configurations, try recent local successes early, and keep ranked backups when an endpoint disappears between scanning and activation.
- Use the latest backend snapshot when connecting. A partially stale cache with fresh sources can be tested immediately.
- When automatic failover runs out of ranked backups, probe additional eligible candidates from enabled sources using the existing retry cooldown.

## [0.5.10] - 2026-10-31

### Fixed

- Improve light-theme text/control contrast, selected states, disabled buttons and long source attribution wrapping; add contrast regression tests for both themes.
- Do not stop a community scan early merely because several slow endpoints are stable; the early shortlist now also requires measured median HTTPS latency at most 700 ms and jitter at most 150 ms. Existing total scheduling budget remains unchanged.
- Prevent concurrent update downloads and starting a new personal/community connection during an update; read current backend connection state immediately before installation instead of relying on a stale render.

### Added

- Authorized public PulseConfigs verified and Radikal Fast subscription feeds, with one-time catalog migration preserving user-edited, disabled and deleted sources.
- Strict DPAPI persistence/legacy-profile verification, exact Discord-only routing assertions and updater lifecycle regression tests.
- Disposable CI-runner NSIS install/upgrade smoke test with pinned previous release, packaged engine/bootstrapper checks and encrypted profile preservation.
- Read-only selective-routing diagnostic, Persian quick-start/announcement copy, updated bug form and public beta verification ledger. Clean Windows driver setup and installed signed update/relaunch remain manual gates.

## [0.5.9] - 2026-10-10

### Changed

- Liquid Glass chrome with translucent blurred surfaces, reflective edges and shared-layout selection; explicit light/dark controls retain the saved appearance preference. Reduced-transparency and unsupported-filter fallbacks keep controls opaque and readable.
- Apple-inspired silver desktop interface with a right-side workspace navigation, light/dark appearances, readable Persian supporting text and restrained shared-layout transitions.
- Replaced the in-app header image with a text wordmark; desktop and taskbar icon assets are unchanged.
- Moved live connection health below configuration controls. Existing Discord-only routing, proxy lifecycle, community source behavior and updater are unchanged.

## [0.5.8] - 2026-10-10

### Added

- Live connection panel with certificate-verified Discord HTTPS response time, elapsed session duration, the last 24 checks and a manual check action. Measurements are in memory and do not represent voice ping or upload speed.

### Fixed

- Community recovery now requires three consecutive failed checks, tests the replacement separately and backs off after failed attempts. Personal connections never switch to community endpoints automatically.
- Status polling continues after disconnection, waits for slow requests and ignores results from cancelled sessions. Old success measurements are not shown as current connectivity.
- Explicit disconnect prevents an in-flight recovery result from restoring active UI state. Discord-only routing rules, profile storage and updater trust are unchanged.

## [0.5.7] - 2026-09-30

### Fixed

- Unclipped, non-shrinking vector header logo; explicitly set the native window/taskbar icon from the current bundled logo at startup.
- Community freshness now distinguishes fresh sources from cached fallback instead of labelling a mixed list entirely old. Enabled-source failures are visible outside collapsed source settings.
- Sanitized source fetch errors distinguish HTTP status, timeout and connection failure without disclosing subscription URLs.
- Release descriptions use real headings/lists, stable Persian direction, one keyboard-accessible scroll area and clear installation implications. Routing and updater trust/download logic are unchanged.

## [0.5.6] - 2026-09-30

### Added

- In-app prerequisite detection and an explicit, interactive installation action for missing Windows Packet Filter and Visual C++ x64 components.
- Bundled checksum-pinned official ProxiFyre prerequisite bootstrapper in both setup and portable packages. Normal users no longer need a separate portable download.
- Clear setup progress, cancellation, failure/retry, and restart feedback; connection/test operations cannot overlap prerequisite installation.
- Persian What's new view and a dismissible once-per-version notice. Offline in-app notes and the published release body share one version-validated source.

### Fixed

- Removed the dark matte and noisy colored edges around the accepted D logo. Rebuilt desktop/tray icons from a transparent vector master and explicitly configured installer/uninstaller icons.
- Production-feature Rust tests no longer attempt to run an empty executable test harness requiring UAC elevation; the library test suite remains enabled.

### Changed

- Production executables automatically request Administrator permission through Windows UAC.
- Embed the WebView2 bootstrapper in the Windows installer; runtime downloads still require internet.
- Updated the in-app guide, Persian text guide, and installation/troubleshooting documentation. Discord-only routing is unchanged. Windows Authenticode signing remains unavailable.

## [0.5.5] - 2026-09-27

### Changed

- Removed the ambiguous traffic-direction diagram from the connection status card.

## [0.5.4] - 2026-09-26

### Fixed

- Show the status route as `Discord → Proxy → Internet` with two right-facing arrows instead of bidirectional arrowheads.

## [0.5.3] - 2026-09-26

### Changed

- Applied the new DisRoute logo across the desktop UI, executable, tray, installer, and project page.
- Improved Community source refresh, source fairness, local result reuse, early healthy-shortlist completion, and updater progress reporting.

## [0.5.2] - 2026-09-25

### Changed

- Split the desktop interface into focused view and controller components without changing the connection backend.
- Added restrained shared-layout and cross-fade transitions with reduced-motion support.
- Bundled Vazirmatn locally and improved the type scale, line height, mixed-direction text, and small-label readability.
- Refined the connection status, profile persistence feedback, route summary, Community scan progress, and setup guide presentation.

### Fixed

- Keep saved-profile state visible after loading and make form state changes clearer in the Persian interface.

## [0.5.1] - 2026-09-25

### Changed

- Refined the desktop layout and synchronized the Persian setup guide with the installer, updater, Community mode, tray lifecycle, and voice requirements.

## [0.5.0] - 2026-09-25

### Fixed

- Normalize Tauri verbatim resource paths before passing executable paths to Windows Firewall, and quote netsh arguments correctly. Existing DisRoute rules are updated instead of deleted before replacement.
- Prepare pinned engine resources for portable builds as well as installers.

### Added

- Optional Persian Community Quick Connect: refresh sources, test through isolated sing-box instances, rank measured Discord HTTPS connectivity, and connect with one click.
- Public Radikal subscription and CDN mirror, explicit first-use warning, configurable sources, encrypted cached fallback and local history.
- Rustls HTTPS checks with mandatory SOCKS routing, UDP reporting, preflight before switching, and opt-in failover.
- Regression coverage for installed Firewall paths, mixed subscriptions, one-click UI flow and actual isolated engine authentication/cleanup.

## [0.4.1] - 2026-09-24

### Added

- Signed in-app update checks, download progress, and passive Windows installation.
- A reproducible NSIS installer containing checksum-pinned ProxiFyre and sing-box resources.
- Automatic GitHub release metadata and updater signatures for tagged versions.

### Changed

- Stops the active proxy engines before the Windows updater exits the application.
- Keeps the portable ZIP as a fallback while making the installer the recommended first download.

## [0.3.0] - 2026-09-23

### Added

- VMess, Trojan, and Shadowsocks share-link support alongside VLESS.
- Live protocol detection and inline unsupported-link feedback in the connection form.

### Changed

- Renamed the encrypted profile field from VLESS-specific `vlessLink` to `configLink` while preserving automatic migration for 0.2.x profiles.
- Generalized connection checks, status copy, documentation, and sing-box outbound tags for every supported protocol.

## [0.2.6] - 2026-09-23

### Added

- Support for `xudp`, `packetaddr`, and disabled UDP packet encoding values supplied by VLESS share links.
- Focused voice and streaming troubleshooting documentation.
- Structured GitHub issue and pull-request templates.

### Changed

- Replaced ambiguous one-way route arrows with an explicit bidirectional network path.
- Rebuilt the project README around current behavior, architecture, security boundaries, and contributor onboarding.
- Reduced ProxiFyre runtime logging from Info to Warning to avoid unnecessary background I/O.

## [0.2.5] - 2026-09-16

- Prevented redirects and edge/WAF responses from incorrectly shutting down a valid VLESS tunnel.
- Kept successful SOCKS connections active when the optional Windows HTTPS check is inconclusive.

## [0.2.4] - 2026-09-15

- Added in-app Discord restart and single-instance handling.

## [0.2.3] - 2026-09-15

- Repaired mixed Persian/English layout in the Windows text guide.

## [0.2.2] - 2026-09-15

- Refined Persian interface copy and added the portable setup guide.

## [0.2.1] - 2026-09-15

- Shipped a GUI-only executable with an explicit notification-area icon.

[Unreleased]: https://github.com/AlirezaZexter/disroute/compare/v0.5.9...HEAD
[0.5.9]: https://github.com/AlirezaZexter/disroute/compare/v0.5.8...v0.5.9
[0.5.8]: https://github.com/AlirezaZexter/disroute/compare/v0.5.7...v0.5.8
[0.5.7]: https://github.com/AlirezaZexter/disroute/compare/v0.5.6...v0.5.7
[0.5.6]: https://github.com/AlirezaZexter/disroute/compare/v0.5.5...v0.5.6
[0.5.5]: https://github.com/AlirezaZexter/disroute/compare/v0.5.4...v0.5.5
[0.5.4]: https://github.com/AlirezaZexter/disroute/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/AlirezaZexter/disroute/compare/v0.5.2...v0.5.3
[0.5.2]: https://github.com/AlirezaZexter/disroute/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/AlirezaZexter/disroute/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/AlirezaZexter/disroute/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/AlirezaZexter/disroute/compare/v0.3.0...v0.4.1
[0.3.0]: https://github.com/AlirezaZexter/disroute/compare/v0.2.6...v0.3.0
[0.2.6]: https://github.com/AlirezaZexter/disroute/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/AlirezaZexter/disroute/compare/v0.2.4...v0.2.5
[0.2.4]: https://github.com/AlirezaZexter/disroute/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/AlirezaZexter/disroute/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/AlirezaZexter/disroute/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/AlirezaZexter/disroute/releases/tag/v0.2.1
