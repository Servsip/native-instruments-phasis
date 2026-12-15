<h1 align="center">Native Instruments Phasis - Phase Modulation Audio Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-6366f1?style=flat&labelColor=24292e" alt="Release 2026"></p>
​
<p align="center"><i>Native Instruments Phasis - phase modulation plugin, stereo sweep effects, four pole filter, VST3 audio effect</i></p>

<p align="center"><img src="./assets/cover.png" alt="Native Instruments Phasis on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Windows Install Guide</h2>

<p align="center">
  <a href="https://servsip.github.io/native-instruments-phasis/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a Spread control to the stereo section that offsets the two phase paths independently per channel.
* Fixed a denormal issue that caused CPU spikes when the plugin was idle on silent input in REAPER.
* Improved modulation smoothing so LFO rate changes no longer produce audible stepping at low frequencies.
* Removed the legacy 32-bit VST2 build from the Windows installer package.
* Updated the bundled preset library with 24 new sweep presets organized under the Sweeps and Motion folders.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 1.4.2 | 2026-01-14 | Stereo Spread control, denormal fix, smoother LFO |
| 1.4.1 | 2025-11-03 | Preset browser sorting, VST3 scanner fix, UI scaling |
| 1.4.0 | 2025-08-19 | Four pole modulation depth, new filter routing, preset bank |
| 1.3.6 | 2025-05-27 | Crash fix on project reload, meter accuracy, CPU tuning |
| 1.3.5 | 2025-02-11 | Automation recall fix, dark theme contrast, installer cleanup |

## Core features

* Modulates phase through four pole filters to produce sweeping comb and notch movement.
* Routes two independent filter paths per channel for stereo phase offset and width control.
* Syncs the internal LFO and envelope follower to host tempo for rhythmic sweeps.
* Ships as VST3 and AAX for use in any Windows host that supports those formats.
* Stores all parameters in the host project file so settings recall with the session.
* Includes a preset browser with category folders, search field, and user bank support.
* Supports host automation for every control, including modulation depth and filter routing.

## Migration from previous versions

Version 1.4 changes how stereo modulation is stored: projects saved under 1.3.x load with the Spread control at zero, which reproduces the old mono-linked behavior, but any manual stereo offset you had dialed in on the previous build will need to be re-entered. The 32-bit VST2 target is no longer installed, and 64-bit VST2 users should switch their projects to the VST3 version before upgrading. Preset files from 1.3.x remain readable.
​
Before running the 1.4.2 installer, copy your user preset folder from `Documents\Native Instruments\Phasis\Presets` to a backup location outside that directory. Run the installer, start your host, then use the preset browser's Import command to point at the backup folder and merge your banks. If you keep project archives, render stems for any session that used the 32-bit VST2 build, then swap the plugin instance for VST3 after the upgrade.
​
## FAQ

### Does Phasis remember different settings when it is loaded twice in the same session?
Yes. Each plugin instance writes its own parameter state to the host project, so two inserts on separate tracks keep independent filter routing, modulation depth, and Spread values.

### Can I sync the sweep rate to my DAW tempo instead of setting it in hertz?
The rate control has a Sync toggle that switches the LFO from free-running hertz to note divisions. When Sync is on, the sweep stays locked to the host tempo, and the rate knob steps through divisions from 8 bars down to 1/16.

### Why does the plugin show no output when the input is completely silent?
Phasis only processes audio that passes through its input, so a silent source produces silence. Raise the input level or enable your host's monitor path before checking the meter.

### Where are my presets stored after the 1.4 update?
User presets live in `Documents\Native Instruments\Phasis\Presets`, with factory banks kept in the plugin's install directory. The browser's Reindex command rebuilds its database if a folder is moved.

## Notes

Native Instruments and Phasis are trademarks of Native Instruments GmbH. This page is an independent release reference and is not affiliated with or endorsed by the vendor. Feature availability, file paths, and plugin formats may differ between builds, so confirm against your own system and host version.

<!-- m:911644d9b2 -->

