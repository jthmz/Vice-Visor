---
title: Vice Visor · GTA 6 FPS overlay, Garage and Vice Life for VODKA
description: >-
  Get the signed Vice Visor 0.3.1 release for GTA 6 on VODKA, LARP and Americas Launcher.
  Explore the Windows dashboard, in-game character creator and homes in the Vice Life preview.
permalink: /
landing: true
---

<img class="poster" src="art/vice-visor-arcade.png" width="1600" height="536" fetchpriority="high" alt="Vice Visor’s one-eyed pixel mascot above the neon waterfront">

<section class="intro" markdown="1">

# GTA 6 on VODKA, from frame times to your first home

Tap **F9** to spot a stutter. Open **F10** to tune the game or build a car. Try the **Vice Life preview** to create a resident and buy a place on the coast.

Vice Visor is Joe Martin’s free, open source toolkit for Grand Theft Auto VI in offline story mode. It uses a custom build of **VODKA**, the Windows fork of **LARP**. Bring your existing **Americas Launcher** setup and your own game files.

[Try F9 and F10 in your browser](https://vice-visor.lovable.app/#tools) · Switch between sample readings and the settings menu before you install.

</section>

## Choose your setup

<section class="editions" markdown="1">

<div markdown="1">

**Stable · 0.3.1**

### Play story mode

Get the F9 overlay, F10 menu, Auto RAM Assist, vehicle spawner and Garage. This shortcut opens the game directly.

[Download 0.3.1](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.3.1) · [Install on Windows](install.md)

</div>

<div markdown="1">

**Development · Launcher 1.2.0**

### Add the dashboard

Install from source for Mods Manager, runtime checks and build tools. Your existing game version stays in place.

[Install the dashboard](desktop-updates.md#install-the-shortcut)

</div>

<div markdown="1">

**Preview · Vice Life**

### Create a character

Build a separate preview for the Life tab. The local preview shares story saves. Experimental Studio starts with a copy.

[Local preview](desktop-updates.md#play-a-local-preview) · [Studio setup](vice-life-research.md#install-a-local-studio)

</div>

</section>

<section class="feature" markdown="1">

<a href="art/vice-life-homes.png"><img loading="lazy" width="952" height="637" src="art/vice-life-homes.png" alt="Open the full F10 Homes preview with price tiers and the illustrated Marina Lofts"></a>

<div markdown="1">

**Vice Life · In-game preview**

## What would you do with $1,450?

Open **F10 → Life** once the world loads. [Name your resident](vice-life.md#create-your-resident), pick a trait and choose a job. Walk a block for Kiki Bell, scout a location for Sol Reyes or take the night shift behind the wheel.

Find a room you can walk into. In **Homes**, choose **Sunset Courts** and confirm the $1,200 purchase. You’ll have $250 left in your Life wallet. The pictures represent price tiers. Locked doors stay locked, and your story money stays separate.

[Tour a home](vice-life.md#find-your-place) · [Start your first shift](vice-life.md#your-first-afternoon) · [Vice Life guide](vice-life.md)

</div>

</section>

<section class="feature reverse" markdown="1">

<a href="art/vice-life-continue.png"><img loading="lazy" width="1040" height="672" src="art/vice-life-continue.png" alt="Open the full dashboard preview with Story mode and Continue Vice Life side by side"></a>

<div markdown="1">

**Dashboard · Current source**

## One shortcut, separate saves

Choose **Play Vice Visor** for the signed game. With Studio installed, **Start Vice Life** or **Continue Vice Life** opens its own copy of your saves. The dashboard shows your last saved resident, day and balance.

The dashboard checks for signed updates in the background and applies them on the next start with VODKA closed. **Stable 0.3.1 has no dashboard or Studio update.**

**Launcher 1.2.0 (development)** adds [opt-in Studio updates](desktop-updates.md#studio-updates). With Studio installed and VODKA closed, choose **Vice Life guide → Enable updates**. Studio then checks at launch and updates its runner, story plugin and Modmee editor together. The local preview keeps your own build.

[How updates work](desktop-updates.md#dashboard-updates) · [Runtime files and NVIDIA profile](desktop-updates.md#runtime-files-and-nvidia-profile)

</div>

</section>

## Dress for the occasion

<section class="pair" markdown="1">

<div markdown="1">

### Studio · 3D appearance

With the [wardrobe build](vice-life-wardrobe.md), open **F10 → Life → Change clothes** and press **Enter**, **A** or **Cross**. Dress your current character, then switch to **Outfits** with **LB/RB** or **Page Up/Page Down**. [Save a set and wear it again](vice-life.md#save-and-wear-an-outfit) · [Controller guide](vice-life.md#change-clothes).

For [Modmee’s full editor with VISE](vice-life-research.md), press **F5** during play or hold **RB / R1** and tap **D-pad Right**. These mods require separate setup. Studio supports live refresh for [17 face sliders](vice-life-research.md#face-edits-and-outfit-checks). After **Surprise me**, turn the character around to check for hidden layers.

</div>

<div markdown="1">

### Local preview · Fitting room

Want to play Lucia as Mandy? Stable 0.3.1 includes the controls for DeathWeaver’s separate **Mandy Love** mod. The [Mods Manager from source](mods-manager.md#getting-the-manager) adds installation help, save backups and an [outfit gallery](mods-manager.md#three-photo-albums).

In the regular Life preview, [try nine outfits](vice-life.md#see-your-outfit-in-the-world) with the character still in view. Back up your main story saves before changing looks. The game can autosave clothing changes.

The preview runner saves [Photo Mode shots](mods-manager.md#photo-mode-in-the-source-preview) as local PNGs in `%LOCALAPPDATA%\ViceVisor\Photos`. Use **Choose file** in the gallery to add a shot to an album.

</div>

</section>

## Find the hitch or build a ride

<section class="pair" markdown="1">

<div markdown="1">

<a href="f9-fps-frame-times.png"><img class="telemetry" src="f9-fps-frame-times.png" width="384" height="826" loading="lazy" alt="Open the full F9 sample with frame times, 1% lows and memory readings"></a>

### F9 · Why does 60 FPS feel rough?

Tap **F9** twice. The [frame-time graph](vice-visor.md) shows slow frames that the average hides. Time two drives and compare the 1% lows. Use the [FPS and stutter guide](gta-6-fps-larp-vodka-americas-launcher.md) for traffic drops, a flat 30 FPS, VRAM limits, DLSS, FSR and XeSS.

[Auto RAM Assist](ram-assist-explained.md) keeps repeated file reads in spare RAM. The optional [Dual GPU preview](dual-gpu.md) times texture work on a second card, including the copy cost. Neither adds VRAM. No gameplay FPS gain has been established.

</div>

<div markdown="1">

<a href="visor-garage.png"><img src="visor-garage.png" width="952" height="637" loading="lazy" alt="Open the F10 Garage preview showing a silver and blue Elegy"></a>

### F10 · Take the long way home

Stable 0.3.1 includes [12 movie-inspired presets](garage.md). Dial in the paint and acceleration, then save up to 32 builds. The preview’s [performance bars](garage.md#read-the-performance-bars) compare vehicle classes. Use F9 for actual driving speed.

The stable [spawner](spawn.md) has **269 models**, including 16 animals. The [preview catalog](catalog.md) has **285**, including 205 vehicles and 32 animals. Try [Animal Storm](animal-storm.md) or browse the 14 builds in [Midnight Customs and Dream Garage](midnight.md).

**In the preview**, choose **Vehicle → Acceleration → [Smooth 2-1x](garage.md#when-a-bike-sounds-stuck-in-gear)** to ease from 2× to 1× between 22 and 56 mph (36–90 km/h). The upcoming [Movie bikes menu](garage.md#movie-cars-and-night-rides) puts the Manchez, Sanchez and Enduro supermotos first. They start at **Sport 2x** and request **Street tires (test)**. The game may keep the original tires.

</div>

</section>

*Menu previews use sample readings and simulated game replies. The pixel mascot and skyline are original Vice Visor artwork. Illustrated car scenes are AI-generated concept art.*

## Install stable on Windows x64

1. Set up Americas Launcher with your own game files. Launch VODKA once, close it and back up your saves. Story controls need offline build **1.0.2.1**.
2. Get [ViceHook 0.9.0](https://github.com/0x000NULL/vicehook/releases/tag/v0.9.0) separately, [verify its hash](install.md#verify-vicehook-090) and follow the [installation guide](install.md) to place its DLL.
3. Download the [release’s source ZIP](https://github.com/jthmz/Vice-Visor/releases/latest), extract it and run **Install Vice Visor.cmd**. The installer fetches the signed runner and plugin.
4. Open **Vice Visor** from your desktop. Press **F9** for readings and **F10** for the menu.

[Backups and rollback](install.md#roll-back) · [Controller shortcuts](vice-visor.md#controller-shortcuts) · [Source on GitHub](https://github.com/jthmz/Vice-Visor)

## Common questions

### Can I use the GTA 6 FPS counter without the trainer?

Yes. The Vice Visor runner provides the overlay. The one-click setup checks for ViceHook. With the runner alone you can leave RAM Assist off and skip the story plugin.

### Can I use RAM as VRAM to get more FPS?

No. If the GPU is busy, try a lower render resolution. If you’re over budget, test a shorter draw distance. [RAM Assist](ram-assist-explained.md) targets repeated file reads.

### Will this work on any LARP build?

The menus and cache live in this VODKA fork. Use its `vodka.exe`. Dropping the plugin into another runner won’t install those features.

### Why isn’t Life showing in F10?

Stable 0.3.1 predates Life. [Build and install a matching preview](desktop-updates.md#play-a-local-preview) and open it from the dashboard. A launcher upgrade alone leaves your game version in place.

### F9 works but F10 Spawn is offline. What’s missing?

Check the [plugin status messages](spawn.md#why-is-the-f10-spawn-menu-missing-or-offline), the game build and both files under `mods`.

### Is Vice Visor an official PC release?

No. It is an independent community project for offline story mode with no affiliation with Rockstar Games or Take-Two. Supply your own game files.

## More from the project

[Smart cache for repeat drives](smart-cache.md) · [RAM cache research](ram-assist-research.md) · [Replay a session CSV](recorder.md) · [Play your music in Vice Radio](vice-radio.md)

<script type="application/ld+json">
{"@context":"https://schema.org","@type":"SoftwareApplication","name":"Vice Visor","applicationCategory":"GameApplication","operatingSystem":"Windows 10, Windows 11","softwareVersion":"0.3.1","description":"FPS overlay, stutter diagnostics, RAM cache and offline story mode trainer for Grand Theft Auto VI on VODKA, LARP and Americas Launcher.","url":"https://vice-visor.lovable.app/","sameAs":"https://github.com/jthmz/Vice-Visor","downloadUrl":"https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.3.1","license":"https://github.com/jthmz/Vice-Visor/blob/main/LICENSE","author":{"@type":"Person","name":"Joe Martin","url":"https://github.com/jthmz"},"offers":{"@type":"Offer","price":"0","priceCurrency":"USD"}}
</script>
