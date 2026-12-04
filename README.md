<p align="center">
  <img src="assets/SwiftTray-logo.svg" alt="SwiftTray logo" width="128">
</p>

<h1 align="center">SwiftTray</h1>

<p align="center">
  A lightweight, native audio utility for Windows 10/11, built with Rust.
</p>

<p align="center">
  <a href="https://github.com/Alfe0/SwiftTray/releases/latest">Download</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="LICENSE">MIT License</a>
</p>

SwiftTray keeps essential audio controls within easy reach of the Windows system tray. Adjust individual application volumes, switch between selected output devices, and open Windows screen capture—all from a compact native interface.

**Source version:** `v1.1.0`  
**Latest published download:** [GitHub Releases](https://github.com/Alfe0/SwiftTray/releases/latest)

> **Microsoft Store:** SwiftTray is available through Microsoft Store. Store installations are updated through Microsoft Store, not by replacing the EXE from GitHub. Production Store updates are distributed via Microsoft Store certification, independently of GitHub Releases.

## Features

- **Per-app audio mixer** — Adjust and mute individual application volumes from a compact flyout, with live activity indicators.
- **Audio output switching** — Choose which output devices participate in switching, then cycle between them with a customizable shortcut.
- **Smart Volume Memory** — Remember app volume and mute separately for each output device.
- **Global keyboard shortcuts** — Configure shortcuts to open SwiftTray, switch output devices, or invoke Windows screen capture.
- **System tray integration** — Keep audio controls available without a large application window.
- **Windows 10/11 design** — A dark, compact native interface with SwiftTray gradient or Windows accent color options.
- **Personal preferences** — Configure device aliases, output notifications, shortcuts, tray style, mixer toolbar and optional launch at sign-in.
- **Small native application** — Built with Rust and Win32/GDI+, without an Electron or WebView-based interface.
- **Open source** — Released under the MIT License.

## What's new in v1.1.0 — pending publication

- **Smart Volume Memory** stores application volume and mute independently for each output device, with persistence across app and PC restarts.
- Refined volume sliders (Normal 9 / Hover 13 / Drag 5) and the on-drag percentage capsule.
- Added five tray icon styles: Default, Outline Speaker, Solid Speaker, Color Speaker and Waveform.
- Added the optional **Hide toolbar** mixer setting and polished device, shortcuts and appearance screens.
- Preserved device aliases, keyboard shortcuts, app mixer, screenshot command and distinct GitHub/Store update paths.
- Validated the experimental EXE on Windows 11 and a local signed MSIX **in-place** upgrade from 1.0.2.0 to 1.0.3.0 on a Windows 10 VM. These are valuable smoke tests, **not** certification of this new v1.1.0 build.

**Release status:** Source candidate only. The v1.1.0 Windows build, portable updater, packaged startup, and Microsoft Store submission must still pass release checks. A Windows 10 clean install and Discord switching test were deferred. Store package identity must remain unchanged.

Prior v1.0.2 addressed Windows 10 icon rendering, the GitHub updater and packaged startup plumbing; v1.0.1 improved the brand icon resources. **Unsigned MSIX files generated for Microsoft Store review are not direct-install packages.**

## Download and run

1. Open [GitHub Releases](https://github.com/Alfe0/SwiftTray/releases/latest).
2. Download `SwiftTray.exe` from the release assets, if provided for that release.
3. Keep the executable in a permanent folder, then run it on a supported x64 Windows PC.

Rust, Visual Studio, and `BUILD.bat` are **not** required to run a published executable.

**Note:** An unsigned executable may trigger a Windows SmartScreen warning. Confirm that you downloaded it from this repository's official release page and verify the published checksum when available. A warning is not proof that a file is safe or unsafe.

## Build from source

**Requirements:** Windows with the Rust MSVC x64 toolchain, Visual Studio C++ Build Tools, and Windows SDK.

For a **release candidate** with a configured update source use `./tools/Build-Release-Candidate.ps1` on Windows, or run:

```powershell
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo test --release --locked
cargo build --release --locked
```

`BUILD.bat` runs the controlled release-candidate builder, which places `SwiftTray.exe` and its SHA256 file under `dist\Release-Candidate`; it does not publish anything.

### MSIX packaging

The repository includes the Windows MSIX manifest and packaging script under `packaging/msix/`:

```powershell
./packaging/msix/Build-MSIX.ps1 -RepoRoot (Get-Location).Path
```

The script uses the Windows SDK packaging tools to create a package for submission/testing. GitHub Actions also builds an **unsigned** MSIX artifact. Do not distribute an unsigned MSIX as an ordinary end-user installer; Store distribution and signing are handled through the Microsoft Store submission process.

See [`packaging/msix/README.md`](packaging/msix/README.md) for packaging details.

## User-initiated updates

In an **official portable GitHub build**, selecting **Check for updates** queries the latest published stable GitHub Release. If it finds a newer version, SwiftTray downloads that release's EXE and checksum, checks the SHA256 hash, closes itself and attempts to replace/restart its EXE. It keeps a rollback copy. Automatic installation does not occur in the background; the flow still requires controlled release-candidate validation. SHA256 from the same GitHub release does **not** independently authenticate the publisher; signed updates are a future improvement.

**Experimental builds** compiled with `SWIFTTRAY_EXPERIMENTAL_BUILD=1` can query release information but cannot self-install. **Microsoft Store** installations show **Open Store updates** and delegate updates to Microsoft Store.

Official GitHub Actions and the included `BUILD.bat` release-candidate builder embed this repository address. For a manual `cargo build`, set `SWIFTTRAY_GITHUB_REPO` before building:

```cmd
set SWIFTTRAY_GITHUB_REPO=Alfe0/SwiftTray
BUILD.bat
```

Manually compiled builds without that setting may display `Update source not configured` when the user selects **Check for updates**. Ordinary end users should download a published build instead of running release tools.

## Configuration

Settings are stored in `%LOCALAPPDATA%\SwiftTray\settings.json`. A `settings.json.bak` recovery copy may be retained. Existing preferences, including user-selected shortcuts, are preserved across upgrades.

**Launch at startup** is optional. For the portable executable, startup registration points to the executable's current path; if the file is moved, disable and re-enable that setting.

## Compatibility and known limitations

- **Target platform:** Windows 11 x64 and Windows 10 x64 (22H2 recommended). The experimental candidate passed broad Windows 11 usage tests and a signed 1.0.2.0-to-1.0.3.0 upgrade on a Windows 10 VM; the actual v1.1.0 distribution outputs still require separate verification. Broad device compatibility and ARM64 have not been validated.
- Audio output switching uses the Windows `IPolicyConfig` COM interface, which is undocumented and may change in future Windows releases.
- Screen capture invokes the Windows `Win + Shift + S` behavior. Elevated or protected windows may restrict simulated keyboard input.
- Audio sessions can appear or disappear as applications start, stop, or produce sound. The activity indicator is an estimate, not a calibrated loudness measurement.
- The selected Windows accent affects supported controls; SwiftTray does not switch to a separate light UI simply because Windows is in Light mode.
- No administrator rights, Windows service, or third-party audio utility are required for normal operation.
- Global shortcuts may be restricted when a higher-integrity program (for example an elevated Task Manager) is foreground.
- Exclusive fullscreen games may minimize when an interactive window or notification is shown; borderless mode behaves differently.
- If Discord microphone audio pauses when switching outputs with input set to Windows Default, select the named input device explicitly in Discord (verified on two devices; not a SwiftTray input-device change).

## Project and license

- [Changelog](CHANGELOG.md)
- [Windows release checklist](RELEASE.md)
- [MIT License](LICENSE)

SwiftTray is an independent, open-source Windows audio utility.
