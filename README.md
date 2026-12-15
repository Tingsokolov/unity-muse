<h1 align="center">Unity Muse - AI Texture and Animation Generator for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6f42c1?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Unity Muse - Unity AI assistant, texture generation, animation prompts, in-editor code generation</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Unity Muse on Windows, reference page banner" width="100%"></p>

<h2 align="center">Grab the Installer</h2>
​
<p align="center">
  <a href="https://tingsokolov.github.io/unity-muse/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added the Muse Texture window under `Window > Muse > Texture Generator` with support for 2048px albedo, normal, and mask map export.
* Fixed a crash in the Sprite generation panel when the prompt contained non-Latin characters.
* Improved animation preview playback so generated clips stream at a stable framerate in the Animation window.
* Updated the bundled inference client to 3.8.2, reducing first-token latency on short prompts.
* Removed the legacy Prompt History sidebar in favor of the unified Muse panel dock.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | 2048px texture export, animation preview fix, inference client 3.8.2 |
| 2026.1 | 2026-01-14 | Unified Muse panel, code generation for C# scripts, prompt caching |
| 2025.4 | 2025-11-19 | Mask map channels, prompt history import, tiling fix |
| 2025.3 | 2025-10-02 | Animation clip export, faster texture generation, UI density option |
| 2025.2 | 2025-08-21 | Sprite generation, batch texture queue, editor theme fix |

## Core features

* Generate albedo, normal, and mask map textures from a text prompt inside the Unity Editor.
* Create animation clips from prompt descriptions and preview them in the Animation window.
* Produce C# editor and runtime scripts from natural language input straight into the project.
* Export generated textures as PNG with configurable resolution and tiling mode.
* Queue multiple texture prompts and process them as a batch job in the background.
* Apply generated assets directly to the selected material or sprite target without leaving the Editor.
* Keep a local prompt library with reusable presets stored in the project settings.

## Migration from previous versions

Version 2026.2 moves the Muse panel into a single docked window and drops the standalone Prompt History sidebar. Existing prompt presets saved under `ProjectSettings/Muse/Prompts.json` are read automatically on first launch, but the old `Window > Muse > History` menu entry no longer exists and any project shortcuts bound to it will report as missing.

Before upgrading, open `Window > Muse > Settings` and use "Export Prompt Library" to write a backup copy of your presets to disk. After installing 2026.2, the import runs automatically from `ProjectSettings/Muse/Prompts.json`; if you kept a manual export, load it from the new Muse window menu with "Import Prompt Library". Rebind any keyboard shortcuts that pointed at the removed History window.

## FAQ

### Does Muse Texture output stay inside the project folder?

Generated textures are written to the asset path you select in the Texture Generator window, defaulting to `Assets/Muse/Textures`. Nothing is uploaded to an external service beyond the prompt payload.

### Can I regenerate a texture with a different seed?

Yes. The Texture Generator panel exposes a seed field and a "Reroll Seed" button; leaving the seed blank produces a fresh result on every run.

### Where are generated animation clips saved?

Clips land in the folder chosen in the Muse settings, defaulting to `Assets/Muse/Animations`, and are added to the project as standard `.anim` assets.

### Do prompt presets sync across machines?

Prompt presets live in `ProjectSettings/Muse/Prompts.json` inside the project, so they travel with version control rather than through a separate account sync.

## Notes

Unity and Unity Muse are trademarks of Unity Technologies. This page describes the Windows desktop distribution of the Unity Muse editor extension and is not affiliated with or endorsed by Unity Technologies.

<!-- m:5b414d9038 -->
