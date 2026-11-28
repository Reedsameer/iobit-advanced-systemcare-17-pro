<h1 align="center">Iobit Advanced SystemCare 17 Pro - Windows PC Cleanup and Optimization Suite for Windows 10/11</h1>

<p align="center"><i>Advanced SystemCare 17 Pro is a maintenance toolkit for Windows administrators and power users who need scripted cleanup, registry repair, startup tuning and real-time protection from a single console. This page documents the module map, configurable settings, CLI flags, keyboard accelerators and known failure modes on Windows 10 and Windows 11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-1f6feb?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Iobit Advanced Systemcare 17 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://reedsameer.github.io/iobit-advanced-systemcare-17-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Advanced SystemCare 17 Pro bundles a set of maintenance modules behind a single dashboard plus a background agent (ASCService.exe) that handles scheduled scans and real-time guards. The body below is written for people who already intend to deploy or tune it, not for first-time buyers.

### What It Does

The suite scans for junk and temporary files, invalid shortcuts, registry inconsistencies and startup entries, then applies the selected fixes through module-specific cleaners. Real-time protection watches browser homepages, startup item changes and downloaded files. A separate Turbo Boost and game mode reassigns process priority and suspends background services on demand.

### Who It Is For

Admins and power users running Windows 10/11 desktops, lab machines and small fleets that want a repeatable one-click maintenance pass with an auditable settings surface. Home users who schedule weekly scans also fit, provided they review quarantine and registry backups before applying repairs.

### What Ships in the Build

The installer deploys the main GUI (ASCTray.exe and ASC.exe), the background service, the Performance Monitor tray widget, the Software Updater helper, and a command-line launcher used for unattended scans. FaceID, Surfing Protection and the browser extension are optional components selected during setup.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later (x64) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or higher |
| RAM | 2 GB | 8 GB |
| GPU or display | 1024x768, DirectX 9 | 1920x1080, hardware accelerated |
| Storage | 500 MB free for install plus 1 GB scratch | 2 GB free on system volume, SSD |
| Product-specific | .NET Framework 4.8 and active internet for definition updates | .NET Framework 4.8, broadband, Defender exclusions configured |

## Key Features

* **One-Click Maintenance** , runs junk file, registry, shortcut, privacy and startup modules in a single configurable pass.
* **Registry Cleaner** , detects orphaned keys and invalid file associations, with per-item backup before repair.
* **Startup Optimizer** , lists autoruns from Run keys, Task Scheduler and services, and lets you delay or disable entries.
* **Real-Time Protection** , monitors browser homepage changes and startup mutations, prompting on write events.
* **Turbo Boost** , suspends background processes and raises foreground priority for the active application.
* **Software Updater** , enumerates installed applications and checks vendor endpoints for newer release versions.
* **Performance Monitor** , renders a tray-resident graph of CPU, RAM, disk and network usage.
* **Uninstaller** , removes leftover registry entries and install directories after a standard uninstall completes.

## Configuration

| Path | Purpose |
|------|---------|
| `%PROGRAMDATA%\IObit\Advanced SystemCare` | Service-side data, scan definitions and machine-wide policy |
| `%APPDATA%\IObit\Advanced SystemCare` | Per-user GUI preferences, theme and module visibility |
| `%LOCALAPPDATA%\IObit\Advanced SystemCare\Log` | Per-user scan logs and per-module execution traces |
| `%LOCALAPPDATA%\IObit\Advanced SystemCare\Backup` | Registry and file backups created before each repair pass |
| `%PROGRAMDATA%\IObit\Advanced SystemCare\Update` | Downloaded definition and program update packages |
| `%PROGRAMDATA%\IObit\Advanced SystemCare\Reports` | Exported scan reports and scheduled task outputs |

| Setting | Default | Notes |
|---------|---------|-------|
| Auto-start at login | On | Toggle in Settings, General; writes a Run-key entry for ASCTray.exe |
| Scheduled scan | Weekly, Sunday 03:00 | Configurable day, time and module selection under Settings, Schedule |
| Update channel | Stable | Can switch to Beta for early definitions, requires restart of service |
| Real-time protection level | Balanced | Options are Off, Balanced, Strict; Strict prompts on every startup write |
| Registry backup retention | 30 days | Prune interval in Settings, Backup; increase for audit trails |
| Log verbosity | Info | Debug writes per-item traces to `%LOCALAPPDATA%\IObit\Advanced SystemCare\Log` |
| Telemetry and usage data | On | Disable in Settings, Privacy; does not affect definition downloads |

## Mode Comparison

| Mode | Background service | Turbo Boost | Real-time prompts | Approx. idle RAM | When to pick |
|------|--------------------|-------------|-------------------|------------------|--------------|
| Performance | Running | Auto | Off | 95 MB | Gaming or single-app workloads |
| Balanced | Running | Manual | Balanced | 130 MB | Default daily desktop use |
| Safe | Running | Off | Strict | 160 MB | Shared or lab machines needing audit trails |
| Scan Only | Running | Off | Off | 110 MB | Scheduled maintenance windows with no user present |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open main window from tray | Ctrl+Alt+A |
| Start one-click scan | F5 |
| Pause or resume active scan | Ctrl+P |
| Open Settings panel | Ctrl+, |
| Toggle Performance Monitor graph | Ctrl+Shift+M |
| Switch to Turbo Boost view | Ctrl+T |
| Open scan log for last run | Ctrl+L |
| Jump to next module in scan list | Tab |
| Cancel current operation | Esc |
| Copy selected log line to clipboard | Ctrl+C |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-scan` | `quick` or `full` | Runs the selected scan preset without opening the GUI |
| `-module` | `junk,registry,startup,privacy` | Limits the scan to the listed modules |
| `-silent` | none | Suppresses UI and progress dialogs, logs only |
| `-report` | `<path>` | Writes an XML report to the given file |
| `-schedule` | `daily`, `weekly`, `monthly` | Registers or updates the scheduled task |
| `-turbo` | `on`, `off`, `auto` | Sets Turbo Boost behavior for the session |
| `-restore` | `<backup-id>` | Rolls back a registry backup created during a prior repair |
| `-update` | `definitions` or `program` | Triggers the corresponding update channel |

```
ASCTray.exe -scan full -module junk,registry,startup -silent -report "%PROGRAMDATA%\IObit\Advanced SystemCare\Reports\nightly.xml"
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Scan finished, no items required attention |
| 1 | Scan finished, items were found and left unfixed |
| 2 | Scan was cancelled by user or policy |
| 3 | Module error, check log for the failing submodule |
| 4 | License or activation check failed |

## Troubleshooting

### Scan stalls at the registry module

The progress bar freezes near registry cleanup and the window becomes unresponsive. This usually points at a locked hive or a corrupted backup directory.

1. Close the GUI and stop the Advanced SystemCare Service from services.msc.
2. Rename `%LOCALAPPDATA%\IObit\Advanced SystemCare\Backup` to `Backup.old` to force a fresh backup path.
3. Relaunch ASC.exe and run a registry-only scan with log verbosity set to Debug.
4. Inspect the last log in `%LOCALAPPDATA%\IObit\Advanced SystemCare\Log` for the offending key or file.
5. If it recurs, exclude the offending path in Settings, Exclusions before rerunning.

### Real-time protection blocks a legitimate app

The file guard quarantines an installer or updater you trust, and the app disappears from the download directory.

1. Open the Quarantine panel from the tray context menu.
2. Select the entry, then choose Restore and confirm the restore destination.
3. Add the containing folder under Settings, Exclusions, File Guard.
4. Reinstall or rerun the affected application.
5. Optionally switch Real-time protection level to Balanced if Strict keeps triggering.

### Scheduled scan does not run at the configured time

The scheduled task exists but no report is written overnight, and the scan log shows no new entry.

1. Verify the task under Task Scheduler, library path IObit, and confirm the trigger time.
2. Ensure the task runs under an account with local admin and stored credentials.
3. Check that the machine is not in Modern Standby and that wake timers are allowed in Power Options.
4. Confirm the service is set to Automatic and is currently running.
5. Test manually with `ASCTray.exe -scan quick -silent -report C:\Temp\test.xml` to isolate task scheduling from the scan engine.

### Turbo Boost leaves background services suspended

After enabling Turbo Boost, print spooler or Bluetooth services stay stopped once the boost ends.

1. Open Turbo Boost and toggle the mode Off to release suspended processes.
2. Restart the Advanced SystemCare Service to force a state recheck.
3. Confirm the services in question are excluded from Turbo Boost in Settings, Turbo Boost, Exclusions.
4. Restart the affected service manually from services.msc if it is still stopped.
5. Re-enable Turbo Boost and verify exclusions persist across reboot.

## FAQ

### Does Advanced SystemCare 17 Pro modify Windows Update or Defender settings?

No. It does not disable Windows Update, Defender or SmartScreen. Its real-time guards are separate from Defender and can run alongside it, but you should add the install directory to Defender exclusions if you see repeated false positives during scans.

### Can I run the CLI from a SYSTEM context service or scheduled task?

Yes. `ASCTray.exe` accepts the `-scan`, `-silent` and `-report` flags when launched as SYSTEM, provided the target report directory grants write access to that account. Reports land under `%PROGRAMDATA%\IObit\Advanced SystemCare\Reports` by default, which SYSTEM can write.

### Does a registry backup restore everything the cleaner changed?

The per-pass backup captures the keys removed during that specific run. It does not snapshot the whole registry, so restoring a backup only reverts that pass. Chain multiple passes with separate backup IDs if you need broader rollback coverage.

## Notes

Advanced SystemCare is a product of IObit, and Advanced SystemCare 17 Pro is a commercial edition of that suite. Windows, Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Feature availability and defaults may vary by build channel; consult the vendor release notes for the exact version you install.