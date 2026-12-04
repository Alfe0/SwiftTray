# Changelog

## [1.1.0] — 2026-12-04

- Add per-output-device Smart Volume Memory for application volume and mute, with persistence across application and Windows restarts.
- Refine slider thumb states (Normal 9, Hover 13, Drag 5) and add a drag percentage capsule.
- Provide five selectable system tray icon designs while keeping the original Default icon.
- Add the optional mixer `Hide toolbar` preference and polish Appearance, Audio devices and Shortcuts views.
- Preserve existing user preferences, device aliases, hotkeys, default device switching and Store/GitHub update separation.
- Perform successful Windows 11 candidate smoke tests and Windows 10 VM MSIX 1.0.2.0-to-1.0.3.0 upgrade test, with remaining release validation pending.


## [1.0.2]

- Improve Windows 10 interface-icon compatibility while retaining the Windows 11 experience.
- Preserve stable audio device switching, mixer control, and shortcut behavior; improve output-notification visibility in borderless games.
- Add a user-initiated, GitHub release portable auto-updater with download verification, duplicate-update prevention, staged replacement, rollback/restart and cleanup.
- Direct Microsoft Store installs to Store updates; add StartupTask handling for packaged startup.
- Require version-matched GitHub tags and manually reviewed draft release publication; CI uses locked dependencies.
- Correct the mixer pagination label for one remaining application.

## [1.0.1] — Published 2026-11-22

- Refine the application/tray identity with multi-resolution Windows icons.
- Embed native EXE resources and create reproducible MSIX assets.
- Add Windows CI build artifacts and asset checks.

## [1.0.0] — First public release, 2026-11-20

- Native audio flyout and per-app volume mixer with mute and live activity indicators.
- Output device switching, configurable global shortcuts and Windows screen capture integration.
- Preferences, optional startup registration and system tray controls.

## Pre-1.0 history

Development versions 0.18.x established native icon quality, audio activity display and tray branding. Their historical test notes are preserved separately in the developer archive rather than in the published source release.
