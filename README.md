<h1 align="center">Bitwig Producer - Modular Clip Sequencing on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ff8c00?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Bitwig Producer - modular sequencing, clip launcher, arrangement editor, Windows DAW</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Bitwig Producer on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup on Windows 10/11</h2>
​
<p align="center">
  <a href="https://borisbailey2004.github.io/bitwig-producer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added per-clip modulation for Device parameter macros, editable from the Clip Inspector without switching to the Device chain panel.
* Fixed clip launcher quantize drift when scenes were triggered while the transport was in loop-recording mode.
* Improved arrangement rendering speed by about 18 percent on large projects with 60 or more tracks.
* Removed the legacy 32-bit VST2 scanner from Preferences so plugin rescans run in a single pass.
* Updated the bundled FLAC and Ogg encoders to their current upstream releases for export stability.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 5.4 | 2026-02-10 | Per-clip macro modulation, launcher quantize fix, faster arrangement render |
| 5.3.2 | 2025-11-18 | Scene launch follow actions, MIDI clip slice fix, export preset recall |
| 5.3.1 | 2025-09-04 | Nested device panel fix, project browser sorting, faster sample load |
| 5.3 | 2025-06-21 | New modulation routing view, clip color rules, CPU meter rewrite |
| 5.2.4 | 2025-03-27 | VST3 scan fix, piano roll scroll bug, improved undo for grid edits |

## Core features

* Arrange tracks across a timeline with clip-based sequencing shared with the clip launcher.
* Chain devices and modular routing inside track chains, groups, and global effect slots.
* Edit MIDI and audio clips in the detail editor with note expression and slice tools.
* Route modulation from envelopes, LFOs, and note data to any device parameter.
* Scan and host VST2, VST3, and CLAP plugins from the Audio Settings window.
* Export stems, master mixes, and selections to WAV, FLAC, and Ogg.
* Run the project browser and sample content across multiple monitors.

## Migration from previous versions

Version 5.4 keeps the same project file format introduced in 5.0, so existing projects open without conversion. Preferences moved from the AppData roaming folder to the documented Local AppData location, and the old 32-bit VST2 scanner entry is gone, so 32-bit plugin paths are no longer scanned on startup. Scene follow-action settings saved in 5.3 projects load normally.

Before upgrading on Windows, back up your user folder and export your key commands in Preferences so you can verify them after the update. After installing 5.4, run Import Preferences from the Help menu, then let the plugin scanner finish a single pass. Projects saved in 5.4 will not open in 5.2 or earlier, so keep a copy of older project files until the upgrade settles.

## FAQ

### Why does a 5.3 project ask to rescan plugins after updating to 5.4?
The legacy 32-bit VST2 scanner was removed, so Bitwig Producer rebuilds its plugin list once on first launch after the update. Wait for the scan to finish before opening projects that reference 32-bit plugins.

### Do clip follow actions set in earlier versions survive the upgrade?
Yes. Follow actions and scene settings stored in 5.3 and 5.4 projects load with their original values, and the Scene Inspector shows them after the project opens.

### Can I keep working in 5.2 after saving a project in 5.4?
No. Projects saved in 5.4 use the current format and will not open in 5.2 or earlier. Save a copy under a new name before updating if you still need older-version access.

### Where are my settings stored after the 5.4 update?
User settings now live in the Local AppData folder for Bitwig Producer. The Import Preferences command in the Help menu copies key commands, colors, and browser favorites from the previous location.

## Notes

Bitwig and Bitwig Studio are trademarks of Bitwig GmbH. Bitwig Producer is a Windows build referencing Bitwig Studio workflows and is not affiliated with or endorsed by Bitwig GmbH. Plugin format support and project behavior depend on the installed version.

<!-- m:ee32d091b9 -->
