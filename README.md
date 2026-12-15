<h1 align="center">Xln Audio Life - Spontaneous Take Recorder for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0891b2?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Xln Audio Life - loop based song ideas, spontaneous take recording, music production tool, MIDI drag and drop</i></p>

<p align="center"><img src="./assets/cover.png" alt="Xln Audio Life on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://albertof05.github.io/xln-audio-life/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added an auto-tempo estimate to the Takes browser so recorded clips are sliced and pitched to the detected BPM before they reach the Loop Editor.
* Fixed a crash when dragging a take from the Takes browser into a host project while the preview player was still running.
* Improved waveform redraw performance in the Loop Editor, cutting visible lag on long takes over four minutes.
* Updated the bundled VST3 and AU wrapper to build 4.2.1, which resolves host scanning failures in Ableton Live and Studio One.
* Removed the legacy 32-bit installer from the download package; only the 64-bit Windows build ships now.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Auto-tempo estimate, Loop Editor performance, VST3 wrapper update |
| 2026.1 | 2026-01-15 | Take scoring improvements, MIDI export fixes, new preview shortcuts |
| 2025.4 | 2025-11-06 | Cloud sync for take folders, resizable browser panes |
| 2025.3 | 2025-09-18 | Batch take cleanup, undo history expanded to 40 steps |
| 2025.2 | 2025-07-29 | Loop slice markers, drag to MIDI, host latency compensation |

## Core features

* Records spontaneous takes straight into the app with a single input, keeping every pass in the Takes browser.
* Slices recorded audio into loops and lays them onto a timeline to sketch full song arrangements.
* Detects tempo and key from each take and offers matching loop variations.
* Exports loops and arrangements as WAV, AIFF, or MIDI for use in any DAW.
* Runs as a standalone Windows app and as a VST3 instrument inside a host project.
* Ships with a bundled sample and one-shot library organized by instrument and mood.
* Keeps take history with undo across the Loop Editor, arrangement view, and export settings.

## Migration from previous versions

Version 2026.2 changes the take folder layout: takes and their metadata now live in a single `Takes` directory under the project root, and the `.xll` project file stores relative paths instead of absolute ones. Users upgrading from 2025.x should expect the first launch to offer a one-time conversion of existing project folders, and any custom preview key bindings will be reset to defaults.

Before upgrading, copy your project folders and the contents of `%APPDATA%\XLN Audio\Life` to a backup location on another drive. After installing 2026.2, launch the app once, accept the folder conversion prompt, then use the Settings panel to re-import the backup of your key bindings and preview preferences. Projects created in 2026.2 cannot be opened by 2025.x builds.

## FAQ

### How does Life decide which part of a take becomes a loop?

The app scans each take for transient and energy changes, then places slice markers at the points it scores highest. You can move, add, or delete markers in the Loop Editor before exporting.

### Can I record multiple microphone inputs at the same time?

Yes. The input panel lets you arm more than one device, and each armed input writes its own take into the Takes browser so you can audition alternatives side by side.

### Where are exported MIDI files written?

MIDI exports default to a `MIDI` subfolder inside the active project directory. You can change the destination in Settings, and the last used folder is remembered per project.

### Does Life require a connected DAW to work?
​
No. The standalone app runs the full record, slice, and export workflow on its own. The VST3 version is optional and mirrors the same takes folder when installed.

## Notes

XLN Audio Life is developed and published by XLN Audio. Windows, VST3, and Ableton Live are trademarks of their respective owners. This page describes the Windows release and is not an official XLN Audio publication.

<!-- m:11c497d9b5 -->
