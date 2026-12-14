---
title: Vice Visor · GTA 6 FPS overlay, stutter tools and story mode trainer
description: >-
  Free GTA 6 FPS counter with 1% lows, frame times, VRAM and a live RAM cache, plus a
  vehicle spawner and Garage for offline story mode. For VODKA, LARP and Americas Launcher on Windows.
permalink: /
---

# Vice Visor · GTA 6 FPS overlay and story mode trainer for VODKA

**Why does GTA 6 still stutter when the counter says 60 FPS?** Press **F9** twice to see the slow frames. Open **F10** to test a fix on the street where it happens.

![Vice Visor’s one-eyed pixel mascot above a neon sunset skyline](art/vice-visor-arcade.png)

Vice Visor is a free, open source performance toolkit and offline story mode trainer for **Grand Theft Auto VI** on Windows x64. It is a custom build of **VODKA**, the Windows fork of the **LARP** compatibility layer, and it works with an existing **Americas Launcher** setup and your own game files.

**[Download the latest release](https://github.com/jthmz/Vice-Visor/releases/latest)** · [Install on Windows](install.md) · [Source on GitHub](https://github.com/jthmz/Vice-Visor)

## What you get

| Guide | What it covers |
| --- | --- |
| **[GTA 6 FPS counter and overlay](vice-visor.md)** | F9 shows FPS, 1% lows, frame times, PC RAM, VRAM budget and file cache reuse. Time two drives and compare them. |
| **[FPS and stutter guide](gta-6-fps-larp-vodka-americas-launcher.md)** | Start from the symptom: GPU busy, drops in traffic, over VRAM budget, a flat 30 or 40 FPS, DLSS, FSR and XeSS. |
| **[Auto RAM Assist](ram-assist-explained.md)** | Keeps repeated file reads in spare system RAM. Explains what it can help and why RAM cannot become VRAM. |
| **[Windows launcher](desktop-updates.md)** | Launch the game, verify runtime packages, check for signed releases or build a preview from source. |
| **[Dual GPU preview](dual-gpu.md)** | Let a second GPU compete with the CPU on a texture job. F9 includes time spent copying the data. |
| **[Mods Manager](mods-manager.md)** | Add the desktop companion from the current source to install Mandy Love, protect saves, shuffle outfits and switch back to Lucia. |
| **[Vehicle spawner](spawn.md)** | Spawn cars, motorcycles, wildlife, civilian NPCs and props in offline story mode. Weather, clock, God Mode and road trips. |
| **[Spawn list](catalog.md)** | The preview includes 285 models across 205 vehicles (17 motorcycles), 32 animals, 36 civilian NPCs and 12 props. |
| **[Garage](garage.md)** | Paint, tint, underglow, rims, acceleration and headlights. 12 movie-inspired builds and 32 saved builds of your own. |

## See it

**Development preview** · [Midnight Customs and Dream Garage](midnight.md) include 14 custom builds, two supermoto styles and three display bays. [Animal Storm](animal-storm.md) can stage one timed wildlife wave. Both need the matching preview runner and story plugin. The stable download above may have a different feature set.

| F9 · Find the hitch | F10 · Garage |
| :---: | :---: |
| ![Detailed F9 overlay with FPS, 1% low and frame time graphs](f9-fps-frame-times.png) | ![F10 Garage with a silver and blue Elegy](visor-garage.png) |

The illustrated car scenes are AI-generated concept art. The pixel mascot and skyline are original Vice Visor artwork. The UI previews use sample readings and simulated plugin responses. No gameplay FPS gain has been established.

## Install in four steps

1. Set up Americas Launcher with your own game files and launch VODKA once. The story controls need offline story build 1.0.2.1.
2. Get [ViceHook 0.9.0](https://github.com/0x000NULL/vicehook/releases/tag/v0.9.0) separately and [check its hash](install.md#verify-vicehook-090).
3. Download the [latest Vice Visor release](https://github.com/jthmz/Vice-Visor/releases/latest), extract the source zip and run **Install Vice Visor.cmd**.
4. Launch Vice Visor from your desktop. Tap **F9** for readings and **F10** for the menu.

[Full install guide, backups and rollback](install.md) · [Desktop shortcut and signed updates](desktop-updates.md)

**Looking for Mandy?** Version 0.3.1 includes the in-game controls. Add [Vice Visor Mods from the current source](mods-manager.md#getting-the-manager) for the one-click installer. It leaves your existing game build in place.

## Common questions

### Can I use the GTA 6 FPS counter without the trainer?

Yes. The Vice Visor runner provides the overlay. You can leave RAM Assist off, skip ViceHook and never open Spawn.

### Can I use RAM as VRAM to get more FPS?

No. The graphics card keeps the same physical VRAM. If the GPU is busy, try a lower render resolution. If you're over budget, test a shorter draw distance. [RAM Assist](ram-assist-explained.md) is for the case where the game keeps reading and decoding the same files.

### Will this work on any LARP build?

The menus and cache live in this VODKA fork, so use its `vodka.exe`. Dropping the plugin into another runner won't install the performance features.

### Is Vice Visor an official PC release?

No. It is an independent community project for offline story mode with no affiliation with Rockstar Games or Take-Two. Supply your own game files.

### F9 works but F10 Spawn is offline. What's missing?

Check the [plugin status messages](spawn.md#why-is-the-f10-spawn-menu-missing-or-offline), the game build and both files under `mods`.

## More reading

[Smart cache for repeat drives](smart-cache.md) · [RAM cache research and test notes](ram-assist-research.md)

<script type="application/ld+json">
{"@context":"https://schema.org","@type":"SoftwareApplication","name":"Vice Visor","applicationCategory":"GameApplication","operatingSystem":"Windows 10, Windows 11","description":"FPS overlay, stutter diagnostics, RAM cache and offline story mode trainer for Grand Theft Auto VI on VODKA, LARP and Americas Launcher.","url":"https://jthmz.github.io/Vice-Visor/","downloadUrl":"https://github.com/jthmz/Vice-Visor/releases/latest","license":"https://github.com/jthmz/Vice-Visor/blob/main/LICENSE","author":{"@type":"Person","name":"Joe Martin","url":"https://github.com/jthmz"},"offers":{"@type":"Offer","price":"0","priceCurrency":"USD"}}
</script>
