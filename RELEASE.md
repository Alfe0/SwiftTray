# SwiftTray v1.1.0 — controlled release checklist

**Status:** prepared release candidate; **NOT published**.
Previous public GitHub Release verified December 4, 2026: `v1.0.2`.
The release package was prepared from the tested Final Lab Candidate 01 code. **All 19 Rust source files and all icon assets are byte-for-byte unchanged.** Only packaging metadata, release scripts and documentation were adjusted.

## Mandatory gates, in order

1. **Build on Windows 11 x64** using `01-VERIFY-AND-BUILD.ps1` at the top level of the supplied release kit. It checks original code/icon SHA256, validates versions, runs icon audit + Rust locked tests, builds EXE and unsigned MSIX. Nothing is published.
2. Confirm successful Windows build and test logs. Confirm the final executable is **not experimental** and uses the expected GitHub repository `Alfe0/SwiftTray` as its update source. Production config path is `%LOCALAPPDATA%\SwiftTray`, unlike Lab.
3. Compare SHA256 for portable `dist\Release-Candidate\SwiftTray.exe` and staged `packaging\msix\Output\stage\VFS\ProgramFilesX64\SwiftTray\SwiftTray.exe`. They should match (the builder verifies automatically). Verify `SwiftTray.sha256` and the generated MSIX manifest Identity `1.1.0.0`.
4. Test **this exact v1.1.0 release build**, not just prior v1.0.3 Lab: portable launch, audio, Smart Volume Memory, startup, updater checks, rollback/failure handling, and correct hand-off of Store updates. Avoid installing a locally signed Store package on the actual host if the Store edition is present.
5. Run Windows App Certification Kit where feasible, submit the unsigned official MSIX to Partner Center, and confirm matching Store identity. Windows 10 and Windows 11 MSIX final smoke checks and packaged startup remain pending; clean install and Discord test were deferred by choice.
6. Compare source against current `origin/main` and review ALL intended differences, including release notes. Never overwrite newer public commits with stale archives. Never push test certificates, temporary VM files, or local data.
7. Push a reviewed source commit to the intended `Alfe0/SwiftTray` branch. When CI succeeds, explicitly push tag `v1.1.0` for that verified commit. CI automatically prepares a **DRAFT**, not a published Release.
8. Review the GitHub draft assets (`SwiftTray.exe` and `SwiftTray.sha256`) and their hashes, portable updater tests, then publish the draft intentionally. Unsigned MSIX is **only a CI artifact** for Partner Center, not a GitHub download.
9. Submit the approved MSIX to Microsoft Partner Center separately; wait for certification. Store publication is not performed by GitHub Actions.

## Critical compatibility details

- GitHub portable users keep `%LOCALAPPDATA%\SwiftTray\settings.json`, with `volume-memory.json` added for v1.1.0. Existing preferences are loaded with backward-compatible defaults.
- Preserve package Identity Name `MohammedAlfehaid.SwiftTray`, Publisher `CN=AF51EB05-4F62-4CEA-A009-91A47BA6CFD5`, Application Id `SWIFTTRAY`, x64 executable path and task Id `SwiftTrayStartup`.
- Windows 10 VM demonstrated in-place MSIX upgrade **1.0.2.0 → 1.0.3.0** with the renamed `UpgradeTest` device preserved; the v1.1.0 Store update itself has NOT been tested or certified.
- Final MSIX package version is `1.1.0.0`, greater than prior published/test versions.
- Store signs accepted packages; do not ship an unsigned or test-signed MSIX for ordinary sideload distribution.
- Light-mode appearance previews and mouse hiding during FPS-game camera control were documented and accepted without code changes. The Discord microphone interaction and a brand-new audio endpoint were not fully tested.
- Verify permissions/rights for contributed tray artwork before distributing a new public release.
- GitHub portable updater verifies SHA256 from the **same release**, not independent publisher authenticity; review its real replacement/rollback sequence on Windows.

## Safest PowerShell flow (ONLY after successful release build)

From an existing, verified clone of `https://github.com/Alfe0/SwiftTray.git`, manually reconcile the package's `Source` tree. Verify `git remote -v` and `git status`, then run:

```powershell
git diff --check
git diff --stat
git status --short
# Review every changed file. Only then commit:
git add -A
git commit -m "Prepare SwiftTray v1.1.0"
git push origin main
# After GitHub Actions green and explicit publication decision:
git tag -a v1.1.0 -m "SwiftTray v1.1.0"
git push origin v1.1.0
```

Pushing the tag creates a draft GitHub Release; editing the draft to public is a separate decision. Never run the above from a ZIP folder without `.git` or before reviewing the published repository's state.
