# Vice Visor · GTA 6 FPS tools, Garage and Vice Life for VODKA

[![Visit the Vice Visor player site · One-eyed pixel mascot and chrome lettering above a neon sunset skyline](docs/art/vice-visor-arcade.png)](https://gtavicevisor.com/)

**[Download the latest stable build](https://github.com/jthmz/Vice-Visor/releases/latest)** · [Windows setup](#install-with-americas-launcher-on-windows) · [Try F9 and F10 in your browser](https://gtavicevisor.com/#tools) · [Get the dashboard](#the-vice-visor-launcher) · [Create a resident](#vice-life-studio) · [FPS and stutter guide](docs/gta-6-fps-larp-vodka-americas-launcher.md)

**Press <kbd>F9</kbd> twice at the corner that always stutters.** See which frames took too long. Open <kbd>F10</kbd> to adjust traffic or put spare RAM to work on the drive back. In **Vice Life**, that same street could be where you buy your first place.

Vice Visor is [Joe Martin’s](https://github.com/jthmz) free, open source performance toolkit and trainer for **Grand Theft Auto VI offline story mode** on Windows x64. It runs inside a custom build of **VODKA**, the Windows fork of **LARP**, using your **Americas Launcher** setup and your own game files.

[Windows street test](https://jthmz.github.io/Vice-Visor/street-test/) · [Community Pulse](https://jthmz.github.io/Vice-Visor/pulse/) · [Quick controls](#gta-6-story-mode-menu-and-hotkeys) · [Auto RAM Assist](#how-much-ram-should-i-give-it) · [Dream Garage](#after-hours-in-the-garage) · [E-Moto](#electric-division) · [Dual GPU](#two-graphics-cards-in-one-pc) · [Mods Manager](#install-mandy-love) · [Credits and coffee](#credits)

> **[Vice Visor 0.4.4 for Windows](https://github.com/jthmz/Vice-Visor/releases/latest)** · Press **F10** or hold **Menu / Options** for 0.6 seconds. Try [E-Moto](docs/e-moto.md), [Night cases](docs/night-cases.md) or a [free home tour](docs/vice-life.md#find-your-place). The full wardrobe and dedicated Vice Life world need separate setup.

**Four electric bikes, one menu.** Open **F10 → Spawn → E-Moto** for the **Surron Light Bee X**, **Ultra Bee**, **Volta 72** and **Ember MX**. All four models ship inside the game runner for regular Play and [Mandy mode](docs/mods-manager.md#switch-between-lucia-and-mandy). Already playing? Close VODKA and choose [Updates → Check for updates](docs/desktop-updates.md). Reopen the shortcut after the dashboard update finishes.

## Street test · Two jobs, one home and a pair of electric bikes

[![Vice Visor PC street test. Open the 20-second sequence of gameplay stills and measurements](docs/art/street-test.jpg)](https://jthmz.github.io/Vice-Visor/street-test/#highlights)

**[Watch the 20-second highlights](https://jthmz.github.io/Vice-Visor/street-test/#highlights)** · [MP4 · 2.8 MB](https://jthmz.github.io/Vice-Visor/art/street-test.mp4) · [Looping GIF · 1.1 MB](docs/art/street-test.gif)

These highlights combine real gameplay stills with measurements from separate Windows development tests. The bike readings come from an earlier build than the ride pictures. The edit skips time between scenes.

**[Watch Nova come home · 15 seconds](https://jthmz.github.io/Vice-Visor/street-test/#nova)** · We started fresh, cancelled a tour for free and bought the address on the second try. Follow Nova through the glass doors four times in the same session. On the fourth crossing, Vice Life welcomed us home. The lobby stays shared.

In a dedicated Vice Life development build, one [market delivery](docs/art/street-test-work.csv) and a [Foot courier shift](docs/art/street-test-courier.csv) took Luca Sol's wallet from **$450 to $1,250**. After walking in, out and back through the same glass doors, we reviewed the price and bought the address at the **$1,200 Sunset Courts** tier. The saved Life balance was **$50**.

**[Watch the walk home at 30 fps](https://jthmz.github.io/Vice-Visor/street-test/#door)** · [Return after purchase](https://jthmz.github.io/Vice-Visor/art/sunset-return.mp4) · [Original entrance](https://jthmz.github.io/Vice-Visor/art/sunset-walk.mp4) · [Looping GIF](docs/art/sunset-walk.gif)

The clip shows the entry before purchase at its original pace. The outfit differs because we used a separate copy of an earlier story save at that address, keeping Luca's Life profile and earned balance. Vice Life saved the entrance and a spot inside the existing lobby. The building stays shared in the story world.

**[Ride along at 67.4 mph on the FAN-E](https://jthmz.github.io/Vice-Visor/street-test/#fan-e)** · [Speed replay](https://jthmz.github.io/Vice-Visor/art/fan-e-72v.mp4) · [42 readings](docs/art/fan-e-72v.csv)

Joe rode the standing scooter with the experimental 72V assist. The replay pairs real game frames with recorded speeds. It shows the stock footboard. The larger deck is still in development.

During the [interactive market run](https://jthmz.github.io/Vice-Visor/street-test/#frames), the RTX 4090 PC logged a median **39.1 host FPS** across [44 reports](docs/art/street-test-frames.csv). DLSS frame generation was set to 2×. The host count excludes generated frames. On a machine with 512 GB of RAM the [archive cache](docs/art/street-test-cache.csv) held **18.5 GiB** at its last reading. The [graphics memory budget](docs/art/street-test-vram.csv) stayed separate.

### Electric Division

**One-press ride · VODKA 0.8.1 test branch**

Stand on foot facing clear, level pavement. Open **F10 → Spawn → E-Moto**, highlight a bike and press **A / Cross / Enter** once. Keep it in view while Vice Visor checks the model and seat. The menu closes when you’re aboard. Press **F9** for speed.

**Switch or tune** · Dismount before picking another bike. **Switch & ride** restores the previous bike to stock. For [optional tuning](docs/e-moto.md#wheels-paint-and-motor-sound), highlight the bike and press **RT / R2 / V**.

**Public release 0.4.4** · If the row says **Ride & tune**, choose **Spawn parked → Ride this bike → Confirm & mount**. Dismount and choose **Restore original** before switching. [Full ride guide](docs/e-moto.md#ride-in-regular-play-or-mandy-mode)

<p align="center">
  <a href="https://jthmz.github.io/Vice-Visor/street-test/#ember"><img width="38%" src="docs/art/emoto-lineup.jpg" alt="Watch the electric lineup · 24 seconds"></a>
  <a href="https://jthmz.github.io/Vice-Visor/street-test/#bees"><img width="38%" src="docs/art/bee-duel.jpg" alt="Watch Light Bee X vs Ultra Bee · 20 seconds"></a>
</p>

**[Electric lineup · 24 s](https://jthmz.github.io/Vice-Visor/street-test/#ember)** · Ride along with both Bees, Volta 72 and our Ember MX concept in the Windows lab. Solstice appears as a Blender preview at 0:18.

**[Light Bee X vs Ultra Bee · 20 s](https://jthmz.github.io/Vice-Visor/street-test/#bees)** · [Ultra Bee burnout · 6 s](https://jthmz.github.io/Vice-Visor/street-test/#ultra-smoke) · [Compare three fits](https://jthmz.github.io/Vice-Visor/street-test/#fit) ([GIF](docs/art/electric-trio.gif)) · [Two S-turns](https://jthmz.github.io/Vice-Visor/art/bee-steering.html)

The Ultra Bee logged **0–60 mph in 2.02 seconds** on the final start in the [original 10.9-second film](https://jthmz.github.io/Vice-Visor/street-test/#bee-rides). In separate rolling runs the Ultra Bee recorded **101.5 mph** on Sport 2× with Extended CVT and the Light Bee X recorded **88.0 mph** with 10× and CVT off. Different builds, different tunes. [See the test conditions](https://jthmz.github.io/Vice-Visor/street-test/#bikes) and [57 in-game readings](docs/art/bee-rolling-runs.csv). These measurements come from development builds.

**[Volta 72](https://github.com/jthmz/Vice-Visor-EMoto/tree/main/tools/electric)** · See the studio render and measurements, or ride the converted bike from **F10 → Spawn → E-Moto → Volta 72**. Since 0.4.2 the parked bike can sit up to 62 mm higher than it does under the rider. [See the suspension chart](docs/e-moto.md#rider-weight-on-the-volta). [Regular E-Moto presets](https://github.com/jthmz/Vice-Visor-EMoto) work with the game's own motorcycles.

**[See the PC, plots and test conditions](https://jthmz.github.io/Vice-Visor/street-test/)** · [Compare Vice Life setups](docs/vice-life.md) · [Explore E-Moto](docs/e-moto.md) · [Development board](docs/roadmap.md)

**After dark in Grayson** · A missing-pet poster starts a six-clue trail. Open **F10 → World → [Night cases](docs/night-cases.md)** in 0.4.1 or later. Pick your own hour or try the fog at 10 PM. Read all six clues and mark one observation to file your own theory. Across four cases, there are twelve ways to close the notebook.

## Which download do I need?

**Trying the test branch?** [The F10 guide](docs/f10-coverage.md) distinguishes stable features from work in progress. In the matching test build, search for `Mandy 777 crop neon orange` to preview a color or `undo teleport` to retrace a trip.

**For riders** · [Download Vice Visor for Windows](https://gtavicevisor.com/#download) for all four electric bikes in 0.4.4. The runner includes the converted ride packs. [Compare the Light Bee X and Ultra Bee](https://gtavicevisor.com/#bee-showroom) in the web showroom. The separate [E-Moto project](https://github.com/jthmz/Vice-Visor-EMoto) offers stock-bike presets, design notes and creator tools.

| What you want | Where to start |
| --- | --- |
| **Play tonight** | [Install Vice Visor](docs/install.md) for F9, F10, RAM Assist, Dream Garage, Animal Storm, Vice Life and experimental Dual GPU. Setup downloads the compiled game tools. |
| **Update an existing copy** | Close VODKA. In the Windows dashboard choose **Updates → Check for updates** and confirm **Install update** if offered. Use **Advanced** only for developer builds. |
| **Get the dashboard** | The launcher has its own signed update. If your old shortcut skips the dashboard, [install it once](#the-vice-visor-launcher). |
| **Edit a character in 3D on a separate save** | [Set up Vice Life Studio](docs/vice-life-research.md#install-a-local-studio) on VODKA 0.7.3 with separately obtained Modmee and VISE. Create your resident **in the game**. |

**Three version numbers, one Play button.** Vice Visor **0.4.4** uses [VODKA **0.7.6**](https://github.com/skuza-oss/vodka/commit/0f331e0875b1fec4acfb663a098a4d4bd7bc0fdc). Dashboard **1.2.6** updates separately. Close VODKA and reopen the shortcut after the launcher download finishes. Check the Story card before Play if you use the optional character switch. Americas Launcher has its own VODKA build controls, which can overwrite a shared runtime. [Keep the two installations separate](docs/desktop-updates.md#keep-vice-visor-separate-from-americas-launcher-rebuilds).

## Install with Americas Launcher on Windows

You need a working Windows x64 installation of Americas Launcher. The story controls target **offline game build 1.0.2.1**. Launch VODKA once, close it, then back up your saves and any custom runner or plugins.

1. **Check ViceHook.** For the full installer, get [ViceHook 0.9.0](https://github.com/0x000NULL/vicehook/releases/tag/v0.9.0) separately. [Verify the ZIP and DLL](docs/install.md#verify-vicehook-090). Put only `bin\ViceHook.dll` in the `mods` folder beside `vodka.exe`.
2. **Extract the setup ZIP.** In [Latest release → Assets](https://github.com/jthmz/Vice-Visor/releases/latest), download the Vice Visor source ZIP containing `Install Vice Visor.cmd`. The installer fetches the signed runner and story plugin. No Rust toolchain or Git needed.
3. **Double-click `Install Vice Visor.cmd`** as the Windows user who set up Americas Launcher. Setup checks both files against the signed manifest, backs up the previous runner and plugin, and creates the desktop shortcut.
4. **Open Vice Visor** on your desktop and choose **Play Vice Visor**. Load offline story mode and tap **F9** for live readings.

Just here for the FPS counter? [Build the runner](#build-this-fork) for F9, RAM Assist and performance settings without ViceHook or the story plugin.

<details>
<summary><strong>Check prerequisites, locate your files or undo a game update</strong></summary>

In the extracted folder, run this in PowerShell to check your setup before downloading the runner and plugin.

```powershell
& '.\Install Vice Visor.cmd' --check
```

| Item | Default location |
| --- | --- |
| Americas Launcher configuration | `%LOCALAPPDATA%\AmericasLauncher\config.json` |
| Regular runner | `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release\vodka.exe` |
| Story plugin and hook | `mods\ViceVisor.asi` and `mods\ViceHook.dll` beside the runner |
| Story settings | `%LOCALAPPDATA%\larp\data\<title-id>\settings.ini` |
| Dashboard update log | `%LOCALAPPDATA%\ViceVisor\logs\updates.log` |

To restore the previous runner and plugin, close the game and run the following command. Rollback keeps one previous pair and pauses automatic updates.

```powershell
& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --rollback | Out-String
```

[Setup troubleshooting](docs/install.md#if-setup-stops) · [Resume updates](docs/desktop-updates.md#pause-recover-or-check-manually) · [Protect your install from Americas Launcher rebuilds](docs/desktop-updates.md#keep-vice-visor-separate-from-americas-launcher-rebuilds)

</details>

## The Vice Visor launcher

![Windows launcher with Story mode, Vice Life Studio, a sunset villa and a sample 64 GiB memory reading](docs/art/vice-visor-launcher.png)

Click the **Vice Visor logo** at the top left to open the [player website](https://gtavicevisor.com/). You can [try F9 and F10 in your browser](https://gtavicevisor.com/#tools) before starting the game. The demo uses sample readings.

**Want to keep the launcher simple?** Choose **Hide mods** at the bottom. **Show mods** brings it back. To hide just Mandy and keep the other albums, use **Mods Manager → Hide character mod**. [Uninstall is a separate action](docs/mods-manager.md#hide-or-remove-mandy).

**Want to try LarpCity?** Choose **Updates → LarpCity** and select your graphics card. The launcher verifies the [LarpCity team’s Windows 1.3.1 release](https://github.com/larpcity/larp/releases/tag/v1.3.1) and installs a separate copy. Choose **Play Series X** or **Play Series S** there. The first start can take 30–60 minutes to build shaders. Your original Play button keeps using VODKA. [What’s separate and how to switch back](docs/install.md#larpcity-community-edition).

**Already have a dashboard?** Choose **Updates → Check for updates**. Review the version and confirm **Install update**. Reopen the shortcut with VODKA closed to apply a staged dashboard update.

**Upgrading a shortcut from before launcher 1.1.0?** Extract the [latest release ZIP](https://github.com/jthmz/Vice-Visor/releases/latest). Open PowerShell beside `Install Vice Visor.cmd` and install the dashboard once.

```powershell
.\scripts\Install-ViceVisorShortcut.ps1
```

Open the **Vice Visor** desktop shortcut. Look below the name for the launcher version and **AUTO** or **PAUSED**. The **Story mode** card shows the Vice Visor game build. Click its cover to choose your own artwork. [Watch the opening animation](docs/art/vice-visor-opening.gif) or skip it with a click.

### What updates automatically?

- **The dashboard** includes Mods Manager and checks for a signed launcher download in the background. You can close the window. After the download finishes, reopen Vice Visor with VODKA closed. The launcher checks the new copy before and after replacement and restores the old one if startup verification fails.
- **Play Vice Visor** checks the signed release and updates `vodka.exe` and `ViceVisor.asi` together. Choose **Updates → Check for updates** to review an update without playing.
- **Optional editors stay separate.** The 0.4.4 release includes the signed runner, story plugin and dashboard, matching source and notices. It doesn’t install ViceHook, Mandy Love, VISE, Modmee, the full wardrobe or Studio. [Opt-in Studio updates](docs/desktop-updates.md#studio-updates) require a separate Studio package. Dedicated `studio-life` remains a private installation.
- **Local preview** keeps your own build. Saves, game archives and ViceHook stay in place across updates. Starting the game in Americas Launcher skips Vice Visor’s checks.

**Check for a signed dashboard update without starting the game**

```powershell
& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check-launcher | Out-String
```

[How verification and recovery work](docs/desktop-updates.md#dashboard-updates) · [Pause or resume updates](docs/desktop-updates.md#pause-recover-or-check-manually) · [Direct play](docs/desktop-updates.md#the-desktop-dashboard)

<details>
<summary><strong>Runtime files, NVIDIA profile and local builds</strong></summary>

| On the dashboard | What happens |
| --- | --- |
| [Runtime → Install missing](docs/desktop-updates.md#runtime-files-and-nvidia-profile) | Checks the active VODKA folder. Fills gaps from verified local files or publisher downloads. **Include extras** adds Ray Reconstruction and the INT8 accelerator. Custom files stay in place. |
| **Runtime → NVIDIA profile** | Asks before applying VODKA’s persistent shader heap setting for that executable. Windows may ask for administrator approval. |
| [Updates → Advanced → Update source → Build](docs/desktop-updates.md#signed-updates-and-local-builds) | Gets the source and builds a separate test copy. **Choose folder** uses your own checkout. Watch **Activity** for progress and **Open builds** for the result. |

![The Updates panel with source selection, build controls and an activity log](docs/art/vice-visor-builds.png)

</details>

## Vice Life Studio

**Your style. Your life.** On a private installation with **Play Vice Life**, [create your character in the game](docs/vice-life.md#your-first-night-in-vice-life). Leave home with $450, take a market delivery or an underground driving gig, then walk into a place you want to keep. This local profile has its own saves, editor and wallet. Regular Play keeps its own progress.

**Classic Studio starts with $1,450.** Your first place can cost as little as $1,200. Find a room you can get back into, take a courier shift, then invite a friend over. [Vice Life](docs/vice-life.md) tracks your day, needs and job. Its wallet stays separate from the story economy.

Want to try a house right away? Open **F10 → Life** and press **Up** from the first row. [Add Life money](docs/vice-life.md#add-spending-money) lets you review and confirm a deposit of $250 to $1 million for the active resident.

| Choose on the dashboard | What you get | Where it saves |
| --- | --- | --- |
| **Play Vice Life** or **Continue Vice Life** with **Your story** | Dedicated profile with the in-game creator and Side gigs | A separate copy in `studio-life` |
| **Start Vice Life** or **Continue Vice Life** with **Studio** | Experimental Studio with the F5 character editor | A separate copy of your story saves and settings. Progress stays in Studio. |
| **Local preview** on older installs | F10 Life, plus a fitting room if you use [Mandy Love](#install-mandy-love) | Your regular story saves and settings. Back them up first. |
| **Play Vice Visor** with the default Story profile | Since **0.4.0**, regular Play includes **F10 → Life**, a resident portrait, jobs, homes and controller shortcuts. The full 3D wardrobe requires a separate editor. | Your regular story saves and settings. |
| **Play Vice Visor** with **Mandy · Separate saves** | [Mandy Love](docs/mods-manager.md#switch-between-lucia-and-mandy) in a private copy. The full editor stays with Lucia. | A one-time copy of regular settings and saves. Future progress stays separate. |

For a separate 3D editing session, [install Studio](docs/vice-life-research.md#install-a-local-studio) first. It uses **Modmee Character Editor 0.31.21** and **VISE 0.5.2**, two optional native plugins you obtain separately. Read the setup guide and back up your saves before trying them.

**Just changing clothes?** If your **Play Vice Visor** card shows the F5 wardrobe shortcut, open **F10 → Life → Change clothes** and press **Enter**, **A** or **Cross**. You can dress the current character without creating a resident. The [full wardrobe](docs/vice-life-wardrobe.md) also works in Studio. Switch to **Outfits** with **LB/RB** or **Page Up/Page Down** to [save a set or wear it again](docs/vice-life.md#save-and-wear-an-outfit). Regular Play uses your main story saves, so back them up before changing your appearance. The standard update leaves your optional editor setup alone.

**For the full editor**, close F10 and press **F5** or hold **RB / R1** and tap **D-pad Right**. With the original Modmee editor, use this shortcut and select **Clothes**. [See the controller guide](docs/vice-life.md#change-clothes).

### Create your resident in game

<table>
<tr>
<td width="35%" valign="top"><img src="docs/art/vice-life-studio.png" alt="The F10 creator with 3D appearance, name, trait, career and portrait"></td>
<td width="65%" valign="top">

1. Choose **Play Vice Life** for the dedicated profile or **Start Vice Life** for classic Studio. Once you have control, open **F10**. Returning players can use **Life → Edit resident**.
2. On **3D appearance**, select a section in the updated wardrobe or press **F5** to open Modmee. Save the look in the editor and close it. Press **F10** or hold **Menu / Options** to return.
3. The new dedicated creator resumes a first draft on **Name**. Press **Up** to revisit your look or continue down through **Trait** and **Career**. **Portrait** is optional.
4. Choose **Begin life**. Next time, the dashboard can show your resident, day and balance under **Continue Vice Life**.

</td>
</tr>
</table>

The Lucia, Jason and Mandy profiles track separate progress. Choosing a profile leaves the current story character in place. Modmee saves appearance changes separately, so canceling the Life draft won’t undo a 3D edit.

**Face and wardrobe preview.** The 0.4.0 runner lets Modmee request a redraw for 17 face sliders that the earlier build couldn’t refresh. The optional [wardrobe build](docs/vice-life-wardrobe.md) checks for conflicting clothes and can retry missing pieces when you choose **Surprise me** for the whole character. Look at the result from both sides. An item can load and still be hidden by another layer. [Check the face refresh and wardrobe results](docs/vice-life-research.md#face-edits-and-outfit-checks).

### Tour a home and earn your first paycheck

| Find a room | Make it home |
| :---: | :---: |
| ![F10 Homes with Sunset Courts, Marina Lofts and Palma House price tiers](docs/art/vice-life-homes.png) | ![Vice Life menu with work and home activities](docs/art/vice-life-today.png) |

**Vice Visor 0.4.1** introduced a free door check and a [guided return trip](docs/vice-life.md#find-your-place). The [ten 3D appearance shortcuts](docs/vice-life-wardrobe.md) need a separately updated wardrobe.

1. **Pick a door.** Find a room you can enter again. On foot outside, choose **F10 → Life → Homes → Sunset Courts**. Follow the guide in, out and back in through the same entrance within five minutes. Before your first purchase in dedicated Vice Life, **Starter address** can point you to a possible entrance.
2. **Check the price.** Wait for **Door checked**, then reopen the same listing inside. Review the $1,200 purchase and confirm. That leaves $250 in classic Studio or $75 after two market deliveries in dedicated Vice Life. The listings set the price tier for the place you found. A purchase leaves locked doors and story ownership unchanged.
3. **Take a shift.** Choose **Career → Foot courier** and **Start shift** on foot. Walk at least 100 m away, then reopen **Life → Finish shift** on foot. The game measures the distance between your two check-ins. A lap back to the front door pays nothing.

[Tour rules and moving](docs/vice-life.md#find-your-place) · [Careers and home upgrades](docs/vice-life.md#your-first-afternoon) · [Back up your progress](docs/vice-life.md#your-progress)

## Low FPS or stutter? Start here

Open **F9** once for the compact display, twice for the detailed view and a third time to hide it. Give **Live Insight** a few seconds. Change one setting at a time. If F10 says **next start**, restart before comparing.

| What happens in GTA 6 | First check in VODKA |
| --- | --- |
| Holds exactly [30 or 40 FPS](docs/gta-6-fps-larp-vodka-americas-launcher.md#stuck-at-30-or-40-fps) | Look at **F10 → P → Frame-rate cap**. A [locked setting](docs/gta-6-fps-larp-vodka-americas-launcher.md#where-are-my-americas-launcher-and-larp-settings) can come from a launch override. |
| The GPU stays busy on an empty road | Check **F10 → P → Upscaler mode**. With a supported [DLSS, FSR or XeSS](docs/gta-6-fps-larp-vodka-americas-launcher.md#dlss-fsr-and-xess-settings) setup, try Balanced instead of Quality. |
| One thread gets busy at intersections | Try **F10 → Drive → Street profile → Light**. Give new traffic and crowds a few blocks to appear. |
| Over VRAM budget | Lower **F10 → Drive → Draw distance scale** one step. Compare the blue budget bar on the same turn. |
| The first pass hitches while shaders compile | Allow compilation to settle. Pass the storefront again with the same settings. |
| A familiar stretch keeps hitching and the PC has RAM to spare | Try [Auto RAM Assist](#how-much-ram-should-i-give-it). Watch file reuse on the return trip. |

### Read the corner that felt bad

<table>
<tr>
<td width="58%" valign="top">

![Compact F9 showing FPS, 1% low, file cache reuse, PC RAM and VRAM budget](docs/visor-memory.png)

**Mint** shows the file cache. **Purple** counts RAM for the whole PC, including the game. **Blue** compares graphics memory use with the budget Windows gives the game.

In the detailed sample, **67 FPS** looks good until you see a **36 FPS 1% low**. The slowest 1% of game frames averaged about 28 milliseconds each. You could feel that extra wait as the camera turned.

The sample GPU is **98% busy** with VRAM to spare. Try lowering render resolution first. Three of five spikes coincide with cache misses, so check for repeat misses if the corner still stutters.

</td>
<td width="42%" valign="top">

![Detailed F9 GPU busy example with 67 FPS, a 36 FPS 1% low and two aligned graphs](docs/f9-fps-frame-times.png)

</td>
</tr>
</table>

[Read every F9 counter](docs/vice-visor.md) · [FPS tweaks for LARP, VODKA and Americas Launcher](docs/gta-6-fps-larp-vodka-americas-launcher.md) · [Record and replay a session](docs/recorder.md)

## What do you do with 512 GB of RAM after work?

![A coastal highway turns into circuit traces beside a skyline made of memory modules](docs/art/second-lap-ram-assist.jpg)

> My PC has **512 GB of system RAM** and an **RTX 4090 with 24 GB of VRAM**. That's a lot of memory sitting around while I drive past the same block for the fifth time.
>
> So I built RAM Assist around a simple question. **If we already did the work to read and unpack that street, why do it again?**
>
> — Joe Martin, creator of Vice Visor

Think of a neon hotel sign at the far end of a bridge. On the first pass, VODKA reads and unpacks data for that part of town. Turn around. If the game asks for the same pieces again, RAM Assist can hand back the finished bytes from system memory.

**Your 24 GB graphics card stays a 24 GB card.** The GPU still draws the sign. The cache helps when repeated reads or decompression are making you wait. [Follow the sign from SSD to screen](docs/ram-assist-explained.md).

### How much RAM should I give it?

Start with **F10 → R → Enter → auto → Enter**. Auto grows as the game reads files and shrinks its budget when other apps need memory. **0 / 125 GiB** means an empty file cache with room to grow. Choosing that limit doesn’t reserve 125 GiB at startup.

The extra file cache needs **16 GiB of available physical memory** and **16 GiB of Windows commit headroom** to start. The second number is how much more memory Windows can promise applications. Below 12 GiB on either measure, the cache backs off.

<details>
<summary><strong>See the presets, Joe’s 512 GB test and the 125 GiB limit</strong></summary>

![F10 Performance with RAM Assist set to Auto and an empty file cache with a 125 GiB ceiling](docs/f10-auto-ram.png)

| RAM Assist | Extra file cache | When to try it |
| --- | ---: | --- |
| **off** | Off | Get a baseline with standard behavior. |
| **cache** | Off | Try just the two expanded base pools, up to 3 GiB together. |
| **auto** | 0–125 GiB | Let the budget change with Windows memory availability. |
| **smart** | 0–125 GiB | Test a different way to keep frequently reused pieces when the cache fills. Experimental. |
| **16 GiB** | 13 GiB | Start a comparison with a fixed ceiling. |
| **32 GiB** | 29 GiB | You keep losing data you need again at 16 GiB. |
| **64 GiB** | 61 GiB | Your longer drive fills the smaller preset and you have spare memory. |
| **128 GiB** | 125 GiB | Find out where the returns stop on a high-memory workstation. |

**Why the missing 3 GiB?** Enabled modes leave up to 2 GiB for decoded zlib data and 1 GiB for reusable streaming pages. The file counter shows the rest. The game needs memory of its own too.

Imagine a PC with **128 GiB installed** and **96 GiB available**. Assume Windows also has plenty of room to commit more memory. Auto reserves the larger of a quarter of installed RAM or 12 GiB in its calculation. Here that's 32 GiB. Half of the remaining 64 GiB gives you a **32 GiB file target**.

Open a video editor that takes another 24 GiB. The same calculation now gives a **20 GiB target**. Auto can retire old entries in the background. It also accounts for cache data it can give back. On a 512 GiB rig with 440 GiB available and ample commit headroom, the **125 GiB ceiling** kicks in.

**[Try the Auto budget calculator](tools/auto-budget.html)** locally. The sliders let you take memory away from the game without allocating a byte of the simulated cache. [See the calculation and pressure limits](docs/ram-assist-explained.md#how-auto-chooses-a-limit).

The [512 GB workstation capacity test](docs/ram-assist-research.md#capacity-test-on-a-512-gb-workstation) filled the entire **125 GiB** file cache using **8,000 synthetic blocks of 16 MiB**. It sampled a byte on each of **32,768,000 pages**, then stepped down through **125 → 61 → 29 → 13 → 0 GiB**. That checks capacity, readback and cleanup. The test excludes the two base pools and measures no gameplay speedup.

[Smart cache results](docs/smart-cache.md) · [What Guard changes](docs/ram-assist-explained.md) · [Cache research](docs/ram-assist-research.md)

</details>

### The two-lap test

1. Start with **RAM Assist off**. Drive from a bridge to a pier, turn around and come back. Repeat once without quitting. Keep the camera, traffic, weather and frame generation steady.
2. Select **16 GiB** and restart to clear the session cache. Repeat both laps. Compare the first laps with each other, then the second laps.
3. Look for fewer spikes and better **1% lows** on the stretch that felt rough. If the file cache holds 8 GiB against its 13 GiB limit, try a longer drive before raising the ceiling.

[Time a lap](docs/vice-visor.md#start-a-timer-without-making-any-files) · [Compare logs in RAM Assist Lab](tools/ram-assist-lab.html) · [Simulate the second lap](tools/second-lap.html) · [Try the budget calculator](tools/auto-budget.html)

Open the HTML tools from the extracted source folder in your browser. They run locally.

### Two graphics cards in one PC?

**Dual GPU is experimental and starts off.** With VODKA closed, choose **Dual GPU → Test → Save Test** on the dashboard. Choose **Play Vice Visor** and press **F9** twice. With two supported adapters, you can see whether the second GPU handles texture work faster than the CPU once copying time is included. **Test** keeps using the CPU answer. **Auto** can use matching, faster results. Each card keeps its own VRAM.

Studio has separate settings. Use **F10 → R → ↓** inside Studio to change its mode. [Read the comparison and see the single-card display](docs/dual-gpu.md).

## After hours in the Garage

Vice Visor 0.4.0 marks its new vehicles as player-owned, clears the stolen flag and switches off the alarm when the game supports it. The plugin checks for known tracker parts at spawn and again while the kit loads. It keeps the selected vehicle build. If the game rejects the change or returns an unknown part, look in `ViceHook.log` for the outcome. This applies to newly spawned vehicles in both the standard menu and Dream Garage.

![A silver tuner coupe and a coral sport bike in a neon waterfront workshop at sunset](docs/art/after-hours-garage.jpg)

**Build your first ride.** Stand on foot in an open lot. Choose **F10 → G → Movie cars → Skyline / Silver Rush**. Review the placement and confirm. The silver and blue Elegy is a movie-inspired build. Press **F9** in the driver’s seat for live mph and km/h. **Power 5×** is an acceleration setting. Top speed depends on the car.

| Pick a tune | Park a lineup |
| :---: | :---: |
| ![Silver Rush with a 5x power setting, race wheels, blue glow and speed, acceleration and handling bars](docs/art/vehicle-stats.png) | ![Dream Garage preview with three display bays and an open showroom option](docs/midnight/dream-neon.png) |

The [Class Guide](docs/garage.md#read-the-performance-bars) compares acceleration, speed and handling across vehicle classes. **0.4.4** lists 206 base vehicles. Try the [Aisle 5 mobility scooter with NOS Burst](docs/midnight.md#aisle-5--nos), remix a Midnight Customs design or send a build to **Dream Garage**.

**In development after 0.4.4** · Browse [327 vehicle models](docs/catalog.md#find-a-ride) across 24 groups, including helicopters, boats and rail equipment. In Mandy mode, try [Jason’s 12 outfits](docs/mods-manager.md) under **Life → Change clothes**. **Player → [Add story cash](docs/spawn.md#add-story-cash)** can change both carried cash and the BuckMe bank balance. The separate Vice Life wallet stays unchanged.

- **F10 → Spawn → Movie bikes** starts with the Manchez, Sanchez and Enduro supermotos. All three use Sport 2x and request **Street tires (test)**. The game may keep the original tires. In earlier previews, find the [Manchez and Sanchez in Midnight Customs](docs/midnight.md#build-a-supermoto-pair).
- **Since 0.4.1** · [Bike CVT](docs/garage.md#bike-cvt) gives all 17 catalog motorcycles an optional, continuously varying pull. Get on the bike, open **F10 → Vehicle → Bike CVT** and watch **F9** as you roll on the throttle. The assist ends when you get off. It uses the new runner and plugin together.
- **[F10 → Spawn → E-Moto](docs/e-moto.md#ride-in-regular-play-or-mandy-mode)** puts four electric models just below **Movie bikes**. The Light Bee X and Volta 72 use Sanchez handling. The Ultra Bee and Ember MX use the Manchez. [Electric + street](docs/e-moto.md#motor-sound) tries to quiet the stock motor on the two Surrons. **Whine only** mutes all other game sound while you ride.
- **[FAN-E scooter 72V](docs/garage.md#fan-e-scooter-72v)** is an experimental standing scooter tune introduced in 0.4.1. It adds a wider deck and an optional acceleration assist without private models. The 68 mph setting is a target. Check actual speed with F9.
- **F10 → Vehicle → [Inspect this ride](docs/garage.md#power-nitrous-and-shop-parts)** reads fitted parts. Check it before and after a shop visit. **Acceleration** now goes up to an experimental **10×**. That number describes requested power. **F9** measures actual mph and km/h.
- **Vehicle → Nitrous → NOS Burst 5x** gives you a short boost. Tap the gas, release and hold the second press. Watch the three-second countdown and six-second recharge on F9. The same menu offers a separate game kit on 29 catalog-listed rides.
- **[Smooth 2-1x](docs/garage.md#when-a-bike-sounds-stuck-in-gear)** is optional for any vehicle. Choose **F10 → Vehicle → Acceleration** and watch the gold multiplier on **F9**. Boost eases from 2× to 1× between 22 and 56 mph (36–90 km/h). The gears stay the same.

[Save up to 32 builds](docs/garage.md#keep-your-builds) · [Park a three-car lineup](docs/midnight.md#park-the-lineup) · [Shoot a scene](docs/midnight.md#shoot-a-scene) · [Play your music](docs/vice-radio.md)

<details>
<summary><strong>Browse the four F10 palettes and movie builds</strong></summary>

Open **Garage → Visor theme**. Browse to preview the palette, then confirm. Four favorites are shown below. Version 0.4.0 also includes **Carbon**, **Ocean Drive** and **Contrast**. Try Contrast for white text and yellow highlights on black.

| Coast · Silver Rush | Sunset · Solar Flare |
| :---: | :---: |
| ![Coast theme with the silver and blue Elegy](docs/f10-coast.png) | ![Sunset theme with the gold Penumbra FF](docs/f10-sunset.png) |
| **Lagoon · Night Rider** | **Midnight · Ocean Drive** |
| ![Lagoon theme with the Carbon RS sport bike](docs/f10-lagoon.png) | ![Midnight theme with the 1996 Infernus](docs/f10-midnight.png) |

[Browse movie cars and bikes](docs/garage.md#movie-cars-and-night-rides) · [Save your Garage](docs/garage.md#keep-your-builds) · [Install the story plugin](docs/spawn.md#install-the-story-plugin)

</details>

## GTA 6 story mode menu and hotkeys

**Controller connected but holding Menu opens pause?** Check the label above **Play Vice Visor**. **Vice Visor 0.4.0 or later** and **Local Story** open with **Menu ☰ / Options** held for 0.6 seconds or **F10**. The older **0.3.1** release needs **F10** to open the panel. The D-pad, confirm, back and shoulder buttons work inside it. [Compare the update options](docs/desktop-updates.md#signed-updates-and-local-builds).

**DualSense FX** is optional. With the game closed, choose **Controller → DualSense FX → On** for the next launch. Open and close F10 to try the menu lighting and two original chimes. For sound, use one USB DualSense or Edge without a headset. Keep your usual speakers or headphones as Windows defaults. [Check audio and lighting requirements](docs/desktop-updates.md#dualsense-fx).

Use **S**, **G**, **V** and **R** while browsing F10. Hold a controller button for about 0.6 seconds wherever the table says **hold**.

| Action | Keyboard | Xbox / PlayStation |
| --- | --- | --- |
| Open Vice Visor | **F10** | Hold **Menu ☰ / Options** |
| Cycle compact stats, diagnostics and hidden | **F9** | With the menu open, tap **View / Create or Share** |
| Switch tabs | **← / →** | **LB / RB** or **L1 / R1** |
| Select or go back | **Enter / Esc** | **A / B** or **Cross / Circle** |
| Open Spawn or Garage | **S / G** | **X / LT** or **Square / L2** |
| Edit a highlighted vehicle | **V** | **RT / R2** |
| Jump to RAM Assist | **R** | Click the right stick |
| Switch first person | **F7** | With the menu closed, hold **View / Create or Share** |
| Adjust first-person FOV | **F10 → Drive** | With the menu open, click the left stick |

[All controller shortcuts](docs/vice-visor.md#controller-shortcuts) · [Plugin setup and troubleshooting](docs/spawn.md#install-the-story-plugin) · [Leonida road trips](docs/spawn.md#leonida-road-trips)

**Try a wildlife shoot.** The [spawn catalog](docs/catalog.md) has 32 animals in both 0.4.4 and the upcoming 407-model catalog. In a clearing, open **F10 → Spawn → Wildlife**. Press **Up** from the first group to find **Animal Storm**. Among the [seven new one-press presets](docs/animal-storm.md#start-a-preset-in-one-press), **Aftershock** packs three predator rounds into 60 seconds. It opens with **Apex Hour**, swaps in the reptiles of **Swamp Break**, then finishes with the big cats of **Midnight Prowl**. Leave 8 m clear in every direction. **Stop & clear** cancels the whole sequence. If visibility is unconfirmed, [check the area first](docs/spawn.md#what-if-i-hear-the-animal-but-cant-see-it).

**[Photo Mode](docs/mods-manager.md#photo-mode)** saves each successful shot as a dated PNG on your PC. Press **Win + R** and paste `%LOCALAPPDATA%\ViceVisor\Photos` to open the folder. In the [outfit gallery](docs/mods-manager.md#three-photo-albums), **Choose file** opens that folder once it exists.

### Install Mandy Love

Open **Mods Manager → Outfit gallery** to browse nine Mandy examples from Joe’s gameplay and separate albums for your own Lucia and Jason photos. Personal photos stay on your PC.

**Have the full clothes editor?** Save once in your regular story, close VODKA and open dashboard **1.2.6**. On a registered private setup, choose [Switch character](docs/mods-manager.md#switch-between-lucia-and-mandy) below **Play Vice Visor**. Lucia keeps your regular saves and F5 editor. Selecting Mandy for the first time prepares her separate copy and may download the verified native mod. Choose **Close Mods** and check the name and save type above Play.

<details>
<summary><strong>Install Mandy Love on a setup without the full clothes editor</strong></summary>

![Vice Visor Mods with nine outfit choices and the Install Mandy Love button](docs/art/vice-visor-mods.png)

1. Close VODKA. In **Mods Manager → Characters**, check the game build reads **1.0.2.1**. Choose Mandy and an outfit. [Beachwear](docs/mods-manager.md#beachwear) filters the nine choices.
2. Select **Install Mandy Love**. The manager downloads [DeathWeaver’s native plugin](https://github.com/UnrisenWeaver/mandy-love-vodka), verifies its SHA-256 and backs up existing saves. The mod runs on your PC when the game starts.
3. When you see **Installed** and **Enabled**, choose **Play Vice Visor**. Save in a **new slot**, then reload that save once. [Restore Lucia’s wardrobe before removal](docs/mods-manager.md#updates-repair-and-removal).

For [in-game fittings](docs/vice-life.md#see-your-outfit-in-the-world), use **Play Vice Visor** with Mandy installed in the active runtime. In **Life → Create a character → 3D appearance**, press Enter to try, Left to compare, Right to keep and Esc to undo. Keep Mandy separate from Modmee and the full clothes editor.

</details>

[Explore the outfit gallery](docs/mods-manager.md#three-photo-albums) · [Leonida sightings board](tools/leonida-sightings.html) · [Plan a timed drive](tools/route-planner.html)

## Common questions

**The game closed. Why is Play still busy?** Let the game finish closing. The dashboard rechecks while it’s visible. If another launch or update is finishing, wait for it to complete. From dashboard **1.2.2** onward, you can keep the exit message open to copy the log path while you retry. If the entire PC lost power, investigate that first.

**I updated the launcher. Where is Life?** Check the Story mode card for **0.4.0 or later**. Choose **Play Vice Visor → F10 → Life**. If you still see **0.3.1**, close VODKA and use **Updates → Check for updates**. For the optional full editor and separate saves, see [Vice Life Studio](#vice-life-studio).

**F9 works, but Spawn says offline.** Check the game version and both files in the runner’s `mods` folder. A stock VODKA runner has a different F10 menu. [Read the plugin status messages](docs/spawn.md#why-is-the-f10-spawn-menu-missing-or-offline).

**Does this work with every LARP build?** The Vice Visor runner draws the overlays and manages the cache. Copying the plugin alone to another runner won’t add those features.

**Where can I report a problem?** [Open an issue](https://github.com/jthmz/Vice-Visor/issues/new/choose) with the game build, launcher version, play button, steps to reproduce and a short log excerpt. Remove personal paths first. [Contributor guide](CONTRIBUTING.md).

## Build this fork

Close VODKA first. Use Windows x64, rustup, Visual Studio C++ Build Tools, the Windows SDK and the DirectX Shader Compiler. The repository pins the Rust toolchain.

**From the dashboard**, choose [Updates → Advanced → Update source → Build](docs/desktop-updates.md#signed-updates-and-local-builds). Use **Choose folder** for a trusted local checkout. **Open builds** shows the separate test copy. [Studio setup](docs/vice-life-research.md#install-a-local-studio) still requires a matching VODKA 0.7.3 build.

**From PowerShell**, build the runner with the following commands.

```powershell
git clone https://github.com/jthmz/Vice-Visor.git
Set-Location Vice-Visor
cargo build --locked --release -p larp --bin vodka
.\target\release\vodka.exe config
```

Follow the [VODKA runtime guide](UPSTREAM.md#quick-start) and use your own game files. For preview story features, [build the plugin](docs/spawn.md#install-the-story-plugin) from the **same checkout**. Keep the runner, matching shaders, verified runtime files, ViceHook and plugin together in a [separate preview](docs/desktop-updates.md#play-a-local-preview). Back up story saves before opening a shared preview.

<details>
<summary><strong>Run the Windows checks</strong></summary>

The [contributor guide](CONTRIBUTING.md#make-a-change) covers the runtime checks. Use Node.js and the Rust toolchain for RAM Assist. The launcher packaging check reads the locally built dashboard and its embedded public key without signing a release.

```powershell
.\scripts\check-ram-assist.ps1
.\scripts\Test-ViceVisorInstall.ps1
.\scripts\Test-ViceVisorMods.ps1
.\scripts\Test-ViceVisorUpdates.ps1
.\scripts\Install-ViceVisorShortcut.ps1 -BuildOnly
.\scripts\Test-ViceVisorLauncherPackage.ps1
```

[RAM cache tests](docs/ram-assist-research.md) · [How the renderer refresh works](docs/vice-life-research.md#face-edits-and-outfit-checks) · [Signed release process](docs/desktop-updates.md#publish-a-stable-update)

</details>

## Credits

**Joe Martin ([@jthmz](https://github.com/jthmz))** created Vice Visor, its high-memory presets and the earlier [Joe Dash experiment](https://github.com/jthmz/larp-arc-offload#credits-and-license) behind Dual GPU. Thanks to everyone who built the layers underneath.

[![Buy Joe a coffee on PayPal](docs/art/buy-joe-a-coffee.svg)](https://www.paypal.com/donate/?hosted_button_id=P9R2QD2ZAKKN6)

Tips support development and testing. All features are free.

| Project and people | What Vice Visor builds on |
| --- | --- |
| [LarpCity and LARP contributors](https://github.com/larpcity/larp), **skuza** and the [VODKA team](https://github.com/skuza-oss/vodka) | The Windows compatibility layer, texture conversion, runtime catalog, profile command, settings and game input. [Original credits](UPSTREAM.md) · [GPL license](LICENSE) |
| [Tequila by Xmarc / recompdev](https://github.com/recompdev/tequila), OceanDrive, DarlingLucia, rison1337 and the [contributors named in the changelog](CHANGELOG.md) | Scheduling, hitch diagnostics, graphics work and upstream fixes. [VI-Ultrawide by outcome](crates/larp-ultrawide/CREDITS.txt) powers ultrawide support. |
| [ViceHook by Ethan Aldrich](https://github.com/0x000NULL/vicehook/tree/v0.9.0) and [ScriptHook VI NativeDB](https://github.com/modpapi/scripthook-vi) | Runtime integration, SDK wrappers, model and part identifiers. [MIT license](third-party/vicehook/LICENSE) · [NativeDB attribution and CC BY 4.0 notice](third-party/vicehook/NOTICE.md) |
| [Kerosene by ACDevkit and contributors](https://github.com/ACDevkit/Kerosene) | Saved-place format, catalog labels, wildlife names, model-specific part IDs and [vehicle tracker research](https://kerosene.gg/research/vehicles/trackers/). [MIT license](third-party/kerosene/LICENSE) |
| [GTADB.ORG and contributors](https://map.gtadb.org) | The Windows preview’s [city directory](docs/spawn.md#nearby-places) uses adapted map positions via Kerosene. [Attribution and changes](third-party/kerosene/NOTICE.md) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| [VISE 0.5.2](https://github.com/letilav0/VISE/tree/v0.5.2), Copyright (c) 2026 letilav0 | Jason’s 48 clothing choices use the VISE wardrobe catalog derived from Kerosene. [Catalog credits](third-party/vise/NOTICE.md) · [VISE MIT license](third-party/vise/LICENSE) · [Kerosene MIT license](third-party/kerosene/LICENSE) |
| [worldsmith by worldsmithh](https://git.gtahub.st/WorldSmith/WorldSmithTrainerVI) and [Menyoo DX12 by joeplenty](https://github.com/joeplenty/menyoo-dx12) | Saved-place compatibility and menu inspiration respectively. [WorldSmith attribution](third-party/worldsmith/NOTICE.md) |
| [Mandy Love by DeathWeaver](https://github.com/UnrisenWeaver/mandy-love-vodka) and [Protagonist Swap by Sweet-Victory](https://github.com/Sweet-Victory/protagonist-swap-mod) | The separate character swap mod behind the manager’s controls. [License and upstream credits](https://github.com/UnrisenWeaver/mandy-love-vodka/tree/e72b195ef71d8f527fcd70b20117cdd44d3de22b#licence-and-credits) |
| [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor), [VISE by letilav0 and contributors](https://github.com/letilav0/VISE), KLVS and Z-ROX | Studio’s optional editor and script extender, research and item tables. [Versions and licenses](docs/vice-life-research.md#credits) · [Wardrobe changes and notices](docs/vice-life-wardrobe.md#credit-and-source) |
| [MAXAPACITY](https://www.youtube.com/@MAXAPACITY), Joe Martin, Vice Visor contributors and [tevy](https://tevy.dev/models/dirt-bike) | The Light Bee X and Ultra Bee adapt MAXAPACITY’s procedural models. Volta 72 and Ember MX feature original bodywork with running gear adapted from tevy’s Dirt Bike v1 ([CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)). [E-Moto credits](docs/e-moto.md#model-credits) |
| Microsoft, SDL contributors, NVIDIA, AMD, Intel, [sdli1995](https://github.com/sdli1995/dlssg_for_sm86) and [dashdogy](https://github.com/dashdogy/MFG-Unlocker) | Separately sourced runtime files, including the INT8 accelerator and MFG-Unlocker. [Publisher links and checksums](scripts/get-runtimes.ps1) |

[Kerosene](https://github.com/ACDevkit/Kerosene) and [savegarage.dev](https://savegarage.dev/) also inspired our planning for cross-save workflows. Vice Visor 0.4.4 supports local Windows play. It does not convert or sync saves between platforms, or run on PS5.

Vice Visor’s pixel mascot and skyline are original artwork. The illustrated car scenes are AI-generated concept art. Interface examples use sample readings and simulated game responses. No general gameplay FPS gain has been established.

Vice Visor is an independent community project for offline story mode. It has no affiliation with Rockstar Games or Take-Two. Game files, saves and proprietary runtime binaries are excluded.
