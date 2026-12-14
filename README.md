# Vice Visor · GTA 6 FPS tweaks for LARP, VODKA and Americas Launcher

[![Vice Visor’s one-eyed pixel mascot and chrome lettering above a neon sunset skyline](docs/art/vice-visor-arcade.png)](#the-vice-visor-launcher)

**Why does GTA 6 still stutter when the counter says 60 FPS?** Press <kbd>F9</kbd> twice to see the slow frames. Open <kbd>F10</kbd> to test a fix on the street where it happens.

**[Install on Windows](#install-with-americas-launcher-on-windows)** · [FPS and stutter guide](docs/gta-6-fps-larp-vodka-americas-launcher.md) · [Auto RAM Assist](#how-much-ram-should-i-give-it) · [Vice Life](docs/vice-life.md) · [Mods Manager](#install-mandy-love) · [Garage](#after-hours-in-the-garage) · [Controller](docs/vice-visor.md#controller-shortcuts)

**Vice Visor** is [Joe Martin’s](https://github.com/jthmz) performance toolkit and offline story mode trainer for **Grand Theft Auto VI** on Windows x64. It puts an FPS counter, 1% lows, frame times, VRAM usage and a live RAM cache next to the controls for traffic, crowds, draw distance and upscaling.

Already using **Americas Launcher**? Vice Visor supplies a custom build of **VODKA**, the Windows fork of the **LARP** compatibility layer. It uses your existing launcher layout and your own game files. The settings below live inside this build of VODKA.

[![Buy Joe a coffee on PayPal](docs/art/buy-joe-a-coffee.svg)](https://www.paypal.com/donate/?hosted_button_id=P9R2QD2ZAKKN6)

## Which download do I need?

| I want to… | Where to start |
| --- | --- |
| Play with the signed stable build | [Get the latest release](https://github.com/jthmz/Vice-Visor/releases/latest) and follow [Windows setup](#install-with-americas-launcher-on-windows). Version 0.3.1 includes F9, F10, RAM Assist, Garage and 269 spawn choices, including 16 animals. |
| Install Mandy Love in one click | Add [Vice Visor Mods](#install-mandy-love) to your existing setup from the current source. It works with the stable runner. |
| Check my runtime files, apply the NVIDIA profile or build a preview | Add the [desktop dashboard](#the-vice-visor-launcher) from the current source. |
| Create a resident and buy a home in story mode | Open **F10 → Life** in the development preview with its matching plugin. [Plan your first shift](docs/vice-life.md). |
| See if a second graphics card helps | [Test Dual GPU](docs/dual-gpu.md) in a preview build. It starts off. You can use F9 to compare timings. |
| Try the controller shortcut, Midnight Customs, Dream Garage or Animal Storm | [Build the preview](#build-this-fork) from `main`. Its 285 spawn choices include 32 animals. Use the matching runner and story plugin. |

**Two version numbers matter.** [Vice Visor 0.3.1](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.3.1) is the public signed release. The development version of this fork integrates the runner, shaders and runtime scripts from [VODKA v0.7.3](https://github.com/skuza-oss/vodka/commit/8ae22b02f19c15bf0da60a8f0d4fb076004e88f7). The new dashboard, Vice Life and Dual GPU are outside the 0.3.1 package. Updating the dashboard alone keeps your installed game build in place.

## Low FPS or stutter? Start here

Drive to the block that gives you trouble. Open the detailed overlay and give **Live Insight** a couple of seconds. Pick the row that sounds like your game. Write down your current value before you change it. If the row says **next start**, relaunch before comparing.

| What you see | First thing to try | What to watch |
| --- | --- | --- |
| **GPU busy** even on an empty road | **F10 → P → Upscaler mode**. If you're using Quality with a supported upscaler, try Balanced. | Does frame time fall? Can you still read distant signs? |
| **One busy thread** at a packed junction | **F10 → Drive → Street profile → Light**. Continue a few blocks. | Do 1% lows improve as new cars and people appear? |
| **Over VRAM budget** as you cross town | Lower **F10 → Drive → Draw distance scale** one step. | Compare the blue budget bar and the same turn. |
| A hitch on the first pass, **Compiling** at the top | Wait for compilation to settle. Pass the same storefront again. | Does it still hitch with your settings untouched? |
| Choppy return trips with plenty of free PC memory | **F10 → R → Enter → auto → Enter**. Drive out and back. | Compare repeat hitches and **Reuse rate**. |
| **Low free RAM** with several apps open | Save your work, close an unused app and repeat. | Did the warning clear? Did the hitch change? |

**[Read the full GTA 6 FPS settings guide →](docs/gta-6-fps-larp-vodka-americas-launcher.md)** It covers a flat 30 or 40 FPS, DLSS / FSR / XeSS, a hot GPU with free VRAM, a quiet GPU in heavy traffic and settings that look locked.

> [!NOTE]
> The illustrated car scenes are AI-generated concept art. The 32-bit mascot and pixel skyline are original Vice Visor art. UI previews use sample readings and simulated plugin responses. No gameplay FPS gain has been established.

## How to show FPS in GTA 6 with F9

From hidden, press **F9 once** for the small display, **twice** for full diagnostics and **a third time** to hide it. The two displays below show different sample moments. Open either image at full size to read the numbers.

<table>
<tr><th width="50%">One press · Keep driving</th><th width="50%">Two presses · Find the hitch</th></tr>
<tr>
<td valign="top">

![Compact F9 showing FPS, 1% low, file cache reuse, PC RAM and VRAM budget](docs/visor-memory.png)

**Mint · File cache**<br>
The bar shows how much data the game has kept. The graph shows how quickly the game is reading it back. A full bar and a flat graph make sense when you're parked.

**Purple · PC RAM**<br>
Windows counts the whole PC here. The game and its cache already contribute to that total. Adding them again would count memory twice.

**Blue · VRAM budget**<br>
The game can have plenty of room for textures while the GPU is busy drawing each frame. Check the GPU line on the detailed panel too.

</td>
<td valign="top">

![Detailed F9 GPU busy example with 67 FPS, a 36 FPS 1% low and two aligned graphs](docs/f9-fps-frame-times.png)

</td>
</tr>
</table>

### Read the corner that felt bad

Look at the detailed sample. **67 FPS** sounds smooth. Over the latest second, frames here average about **15 milliseconds**. The **1% low** is **36 FPS**, about **28 milliseconds**. You can feel that extra wait when the camera swings past the palms.

F9 shows a 1% low after 100 frame intervals. It takes the average duration of the slowest 1% of game frames over roughly the last minute and converts it to FPS. The graphs cover a much shorter window.

- **GPU busy**. The GPU estimate is 98% while VRAM is at 12.9 of 22.8 GiB. There's space left for data, but very little time left for extra rendering work. Try reducing render resolution first.
- **3 of 5 spikes with misses**. Three slow frames coincided with file requests the cache couldn't answer. Two didn't. Reads can finish later, so the graphs alone can't tell us what caused a hitch.

This is why I'd keep the RAM setting steady for that first graphics test. If frame time comes down and one corner still catches, *then* I'd look at file reuse.

**On a TV or a 4K monitor?** Use **F10 → P → Performance overlay size**. Choose 75%, 100%, 125%, 150% or 200%. The panel scales down if it would run off the screen.

## Install with Americas Launcher on Windows

The easiest setup uses a working Americas Launcher installation, your own game files and **offline story build 1.0.2.1** for the story controls. Launch VODKA normally once. Close the game and back up your saves and any custom runner or plugin you want to keep.

1. **Check ViceHook.** The complete installer requires [ViceHook 0.9.0](https://github.com/0x000NULL/vicehook/releases/tag/v0.9.0) separately. Follow the [hash and folder instructions](docs/install.md#verify-vicehook-090) for `bin\ViceHook.dll`. You can skip its trainer.
2. **[Get the latest Vice Visor release](https://github.com/jthmz/Vice-Visor/releases/latest)** and extract the **Vice-Visor-…-source.zip** under **Assets**. For [0.3.1](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.3.1), choose **Vice-Visor-0.3.1-source.zip**.
3. **Double-click Install Vice Visor.cmd** as the Windows user who set up Americas Launcher. Setup checks the game path and runtime, verifies the signed release manifest and both file hashes, backs up the previous pair and creates the shortcut.
4. **Launch Vice Visor from your desktop.** Load story mode. Tap **F9** for readings and **F10** for the menu. Leave the timer alone unless you actually want to time something.

**Only want the performance tools?** [Build the runner](#build-this-fork) and use it with your existing game setup. F9, Performance, RAM Assist and the stopwatch work without the optional story plugin or ViceHook.

<details>
<summary><strong>Check the install first, find your files or roll back</strong></summary>

Run this from PowerShell in the extracted folder to build a temporary helper and check prerequisites before downloading a release.

```powershell
& '.\Install Vice Visor.cmd' --check
```

| What to check | Location |
| --- | --- |
| Americas Launcher game configuration | `%LOCALAPPDATA%\AmericasLauncher\config.json` |
| Default runner | `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release\vodka.exe` |
| [Separate runtime](docs/desktop-updates.md#keep-vice-visor-separate-from-americas-launcher-rebuilds) for regular Play | `%LOCALAPPDATA%\ViceVisor\runtime\vodka.exe` when `vice-visor-local.txt` is beside it |
| [Optional development preview](docs/desktop-updates.md#play-a-local-preview) | `%LOCALAPPDATA%\ViceVisor\preview\vodka.exe` with its own `mods` folder |
| Optional story components beside the runner | `mods\ViceHook.dll` and `mods\ViceVisor.asi` |
| Per-game settings | `%LOCALAPPDATA%\larp\data\<title-id>\settings.ini` |
| Desktop shortcut logs | `%LOCALAPPDATA%\ViceVisor\logs` contains dated sessions and `updates.log` |

Regular **Play** checks for signed stable updates before starting the game. The check is skipped in Studio, in the local preview, when you start a runner directly or press Play in Americas Launcher. Only the regular runner and story plugin update together. The launcher, ViceHook, saves and other mods stay separate.

To restore the previous pair, close the game and run this in PowerShell. Rollback pauses automatic updates. There's one rollback copy.

```powershell
& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --rollback | Out-String
```

[Installation troubleshooting](docs/install.md#if-setup-stops) · [Pause, resume or check for updates](docs/desktop-updates.md#pause-recover-or-check-manually)

</details>

## The Vice Visor launcher

![Windows launcher with Story mode, Vice Life Studio, a sunset villa and a sample 64 GiB memory reading](docs/art/vice-visor-launcher.png)

**From the current source** · Already have a working Vice Visor setup? Extract the [source ZIP](https://github.com/jthmz/Vice-Visor/archive/refs/heads/main.zip) and open PowerShell beside `Install Vice Visor.cmd`. Run `.\scripts\Install-ViceVisorShortcut.ps1` once. Open **Vice Visor** to see saved RAM Assist and Dual GPU settings, check available system RAM or pick a new cover. The opening animation ends after 2.76 seconds and skips on input. **Play** closes the dashboard.

| On the dashboard | What you can do |
| --- | --- |
| **Runtime → Install missing** | Verify the files in the active VODKA folder. Fill gaps from a verified local copy or the publisher. Turn on **Include extras** for Ray Reconstruction and the INT8 accelerator. Custom files stay in place. |
| **Runtime → NVIDIA profile** | Apply VODKA’s per-program shader heap setting. This is a separate persistent driver change. Windows may ask for administrator approval. |
| **Updates → Check for updates** | Look for a signed Vice Visor release without starting the game. If eligible, review the prompt and choose **Install update** or **Cancel**. |
| **Updates → Update source → Build** | Download a snapshot of this fork or use **Choose folder** for a local checkout. A yellow dot means it’s ready to build. Follow the **Activity** log and choose **Open builds** to find the separate test copy. |
| **Story mode** | **Play Vice Visor** checks signed updates for the runner and story plugin. The dashboard itself updates when you reinstall the shortcut from source. |
| **Vice Life** | [Set up Studio](docs/vice-life-research.md#install-a-local-studio) to use **Start Vice Life** on a separate save. Later, **Continue Vice Life** shows your resident’s day and balance. [Create your resident](docs/vice-life.md) in the game with **F10**. |
| **Local preview** | A [developer build](docs/desktop-updates.md#play-a-local-preview) sharing your regular story saves. Back them up first. Without Studio, this button appears as **Play Life preview** in the Vice Life card. |
| **Dual GPU** | While the game is closed, choose **Off**, **Test** or **Auto** for the next preview launch. |
| **Garage / Controller** | Preview the five Dream Garage lineups or look up first person, FOV and menu controls. |
| **Mods Manager → Outfit gallery** | Browse nine included Mandy examples and separate nine-slot albums for Lucia and Jason. Personal photos stay local. |

[Desktop setup and direct play](docs/desktop-updates.md) · [The opening animation](docs/art/vice-visor-opening.gif) · [Credits](#credits)

### Vice Life · Keys to the Coast

**Find a house you can walk into. Walk through the door, choose your room and buy your first place.** In the development preview, open **F10 → Life** between Player and Favorites. Each of the three residents starts with $1,450 in a separate Life wallet.

**Create a life in the world.** [Set up the experimental Studio](docs/vice-life-research.md#install-a-local-studio), then choose **Start Vice Life**. After the story loads, press **F10**. On **3D appearance**, press **F5** for Modmee’s in-game editor. Close it and press **F10** to pick a name, a trait and a first job. Choose **Begin life**. Studio has its own copy of your saves.

![In-game creator with 3D appearance, name, trait, career and portrait](docs/art/vice-life-studio.png)

Already using [Mandy Love](docs/mods-manager.md)? In the regular **Local preview**, open **Life → Create a character → 3D appearance** with Mandy's own outfit enabled. Try nine outfits on the live character. Press Enter to try, Left to compare, Right to keep or Esc to undo.

1. **Start small.** Choose **Career → Foot courier**, then **Start shift** while on foot. Close F10 and get at least 100 meters from where you started. A loop back to the same spot earns nothing.
2. **Collect your pay.** Reopen **Life → Finish shift** on foot. Prefer a car? Night drivers start and finish behind the wheel, at least 450 meters apart.
3. **Pick a door.** Walk inside an accessible home on foot. When **Homes** says **Inside**, select **Sunset Courts** and confirm the $1,200 purchase. Already have an address from the first preview? Use **Move to a new home** for a free transfer. Locked doors stay locked.

Head home for a free meal, invite a friend or put out a garden bench. **Life → Dream Garage** opens your showroom controls for the cars outside. [See the careers, home upgrades and local save file](docs/vice-life.md).

### Two graphics cards in one PC?

With VODKA closed, click **Dual GPU → Test → Save Test** on the dashboard. Start a preview runner, or switch modes in-game with **F10 → R → ↓ → Dual GPU**. Test keeps the CPU’s answer while timing the same texture work on the second card. **F9** includes the time spent sending the data over and getting it back. **Auto** can use the helper after it proves faster and returns matching results. The cards’ memory stays separate.

[See the F9 comparison, Auto rules and first two-card test](docs/dual-gpu.md)

## Install Mandy Love

Want to see the looks first? **Mods Manager → Outfit gallery** includes nine Mandy reference shots from Joe Martin’s gameplay with DeathWeaver’s mod. You can browse them offline before installing Mandy Love. [Add your own photos](docs/mods-manager.md#three-photo-albums) to the Mandy, Lucia and Jason albums. Removing a personal Mandy photo reveals the original example again.

Choose **Mods Manager → Characters** for character switching, outfit selection and automatic save backups. Open **Beachwear** for the leopard bikini, red wrap and pink bikini top. [See the outfit numbers and how to change them in F10](docs/mods-manager.md#beachwear).

![Vice Visor Mods with nine outfit choices and the Install Mandy Love button](docs/art/vice-visor-mods.png)

1. **Open Vice Visor.** If you have an earlier launcher, [refresh the dashboard](#the-vice-visor-launcher) to get the Mods Manager tile.
2. **Close VODKA** and choose **Mods Manager → Characters**. Check that the Xbox build reads **1.0.2.1**. Choose a look or use **Shuffle**.
3. Select **Install Mandy Love**. The manager downloads [DeathWeaver’s separate native plugin](https://github.com/UnrisenWeaver/mandy-love-vodka), checks its SHA-256 and backs up existing saves before installation. The plugin runs on your PC when the game starts.
4. When you see **Installed** and **Enabled**, choose **Play Vice Visor**. Save in a **new slot** and reload that save once for wardrobe support.

Already have Mandy? Your current look appears automatically. Select **Lucia** and **Save changes** to switch back. Follow the [recovery steps before uninstalling](docs/mods-manager.md#updates-repair-and-removal) so Lucia gets her own clothes back.

## VODKA performance settings for busy streets

The quickest test for a rough downtown drive takes one junction, two traffic settings and no saved route.

![F10 Drive with the Light street profile, traffic and crowds at 50%, and draw distance at 100%](docs/f10-drive-traffic.png)

1. Start a few blocks before the intersection. Watch the **busiest thread** and **1% low** as you pass through normally.
2. Open **F10 → Drive → Street profile**. Press **Enter**, choose **Light** with the arrows and confirm. The streets change as the game brings in new vehicles and pedestrians.
3. Head back to the same starting point. Cycle F9 through hidden to clear the frame history. Session cache totals carry on. Check the same approach with the same view.
4. If it feels smoother, try bringing **Crowd density** back up while leaving traffic alone. You might get the sidewalk bustle back and keep the smoother turn.

| Street profile | Traffic | Crowds | Where I'd try it |
| --- | ---: | ---: | --- |
| Quiet | 10% | 25% | A photo by the water |
| Light | 50% | 50% | The intersection that always hitches |
| Normal | 100% | 100% | A familiar baseline |
| Rush hour | 125% | 125% | A deliberate stress test |

**Use Restore before you quit** to get both original density settings back. The profile changes persist, but the restore point only lasts for the session. If the menu reports that live population changes are unavailable, check your game build. You can also pin a setting in Performance with **F** and reach it under **Home → Favorites**.

## What do you do with 512 GB of RAM after work?

![A coastal highway turns into circuit traces beside a skyline made of memory modules](docs/art/second-lap-ram-assist.jpg)

> My PC has **512 GB of system RAM** and an **RTX 4090 with 24 GB of VRAM**. That's a lot of memory sitting around while I drive past the same block for the fifth time.
>
> So I built RAM Assist around a simple question. **If we already did the work to read and unpack that street, why do it again?**
>
> — Joe Martin, creator of Vice Visor

Think about a neon hotel sign at the far end of a bridge. On the first pass the game requests data for that part of town. VODKA reads and unpacks the pieces. By the time you're across the water, the renderer may have made room for something else.

Turn around. If the game asks for the same eligible pieces again, RAM Assist can hand back the finished bytes from system memory. The game still has to send data to the graphics card and draw the scene.

**Your 24 GB card stays a 24 GB card.** A cache can save repeat reads and decompression. It can't make the GPU shade a frame faster. What matters is whether the work it saves was making you wait.

[Follow the sign from the SSD to the screen](docs/ram-assist-explained.md) · [Explore the second lap](tools/second-lap.html) · [Read the research](docs/ram-assist-research.md)

## How much RAM should I give it?

**Start with Auto if you share the PC with a browser, editor or other heavy apps.** Press **F10 → R → Enter**, select **auto** and press **Enter** to save. Pick **off** to go back to standard VODKA behavior.

![F10 Performance with RAM Assist set to Auto and an empty file cache with a 125 GiB ceiling](docs/f10-auto-ram.png)

See **0.00 / 125.0 GiB**? That's a fresh, empty cache with room to grow on a machine with a lot of spare memory. It hasn't grabbed 125 GiB. If the drive needs 6 GiB, the cache can stay around 6 GiB.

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

**Still waiting for RAM?** RAM Assist needs **16 GiB of available physical memory** and **16 GiB of Windows commit headroom** to switch on. Those are two checks on the same PC. A machine with 16 GiB installed usually won't qualify. You can still use F9 and the graphics tweaks.

**Why the missing 3 GiB?** Enabled modes leave up to 2 GiB for decoded zlib data and 1 GiB for reusable streaming pages. The file counter shows the rest. The game needs memory of its own too.

### What happens when you open a giant project mid-game?

Imagine a PC with **128 GiB installed** and **96 GiB available**. Assume Windows also has plenty of room to commit more memory. Auto reserves the larger of a quarter of installed RAM or 12 GiB in its calculation. Here that's 32 GiB. Half of the remaining 64 GiB gives you a **32 GiB file target**.

Open a video editor that takes another 24 GiB. The same calculation now gives a **20 GiB target**. Auto can retire old entries in the background. It also accounts for cache data it can give back. On a 512 GiB rig with 440 GiB available and ample commit headroom, the **125 GiB ceiling** kicks in.

**[Try the Auto budget calculator](tools/auto-budget.html)** locally. The sliders let you take memory away from the game without allocating a byte of the simulated cache. [See the calculation and pressure limits](docs/ram-assist-explained.md#how-auto-chooses-a-limit).

<details>
<summary><strong>Should I use + Guard when VRAM fills up?</strong></summary>

Try plain Auto or 16 GiB first. The **+ guard** variants for cache, Auto and the fixed sizes let eligible new buffer copies stay in system RAM sooner as VRAM fills. Guard lowers their placement threshold by 10% of the GPU memory budget, capped at 2 GiB. Existing GPU resources stay put.

The graphics card may have to read data across PCIe. That can cost frame time. Check the same scene with Guard off and on before you keep it. Smart leaves Guard off.

</details>

## Why a U-turn beat a second lap

Take a loop past 20 different blocks. You can keep 13. Which way do you go on lap two?

| Requests on the second lap | Auto hits | Smart hits |
| --- | ---: | ---: |
| Drive forward again, 13 slots | **0 / 20** | **13 / 20** |
| Make a U-turn, 13 slots | **13 / 20** | **6 / 20** |
| Drive forward again, 20 slots | **20 / 20** | **20 / 20** |

On the loop, putting the first few blocks back can push out the very pieces you’re about to need. Turn around and the most recent scenery is waiting for you. **Smart** gives familiar blocks a better chance to stick around once space gets tight. It won the forward repeat and lost the U-turn.

These are [synthetic requests through the real cache code](docs/smart-cache.md#what-the-test-showed). One hit means one request was answered from memory. It doesn't translate into a particular number of FPS. Smart also changed from 13 hits on lap two to 12 on lap three and 5 on lap four.

### Can Vice Visor really hold 125 GiB?

The [512 GB workstation capacity test](docs/ram-assist-research.md#capacity-test-on-a-512-gb-workstation) filled the entire **125 GiB** file cache using **8,000 synthetic blocks of 16 MiB**. It sampled a byte on each of **32,768,000 pages**, then stepped down through **125 → 61 → 29 → 13 → 0 GiB**. That checks capacity, readback and cleanup. The test excludes the two base pools and measures no gameplay speedup.

The question I'd ask on a big rig is whether **16 GiB and 128 GiB give you the same second lap**. If the smaller cache already holds the drive, you might as well leave those other 112 GiB free.

## The two-lap test

**Take the same exit twice.** Use a familiar save and keep weather, vehicle, camera, upscaler and frame generation steady. Start with RAM Assist off. After the first drive, repeat it without quitting. Save your observations for both passes.

**Now try a fixed preset.** Select 16 GiB, restart the game to get a fresh session cache, and make both drives again. Compare first passes with first passes and second passes with second passes. Restarting the game clears its session cache. Windows can still have files in memory.

**Read the counters.** Highlight **RAM assist** in F10. Here's an example.

```text
Files 8192/13312 MiB | 35% hits | 6120 MiB reused this run
```

- **Files** means 8 GiB held against a 13 GiB ceiling. There's still 5 GiB to spare.
- **Hits** means 35% of eligible requests were answered by this cache. A tiny request and a big one each count once.
- **Reused** adds up bytes served across the run. A block you use three times can contribute three times.

Would you try 128 GiB here? I'd keep driving on 16. That snapshot gives me no reason to raise the ceiling yet. The cache splits work across 64 groups, so an individual group can still fill early. I'd check repeat misses next.

### Did the game hitch when the cache missed?

With a file cache active, open detailed **F9**. The **Frame times** and **File misses** graphs cover the same intervals, up to 120 frames. A spike takes more than 1.5 times the recent median frame time. Look for repeats in the same place.

**Live Insight** at the top suggests a performance check. **Advice** below the graphs deals specifically with the file cache. Auto and Smart show the current limit. A fixed preset can suggest moving one step up or down without changing anything for you.

<details>
<summary><strong>When would Vice Visor suggest 32 GiB?</strong></summary>

Give it at least 30 seconds and 256 eligible reads. It looks for data the cache had to throw away and then needed again. The cache must be at least 90% full, those repeat misses must be frequent and Windows must report enough spare memory. First visits alone won't earn an upgrade.

After two minutes of light use with successful hits and no detected repeat misses, the advisor can suggest a smaller preset. It remembers a limited sample of recent evictions. Use the suggestion to pick the next test and let frame times decide.

</details>

## Put two laps side by side

These four performance tools run locally. Download the raw file or open it from your extracted source folder. GitHub's file viewer shows the code.

| Open in your browser | What you can try |
| --- | --- |
| [RAM Assist Lab](tools/ram-assist-lab.html) | Press **Load demo** to see a synthetic comparison, then try your own logs. |
| [Auto budget calculator](tools/auto-budget.html) | Explore what happens when another app starts using memory. |
| [The second lap](tools/second-lap.html) | Watch a simplified cache fill, evict data and answer repeat requests. |
| [Route planner](tools/route-planner.html) | Save places for an optional timed run. You can also start the stopwatch with no files. |

1. Keep one log per session. The Vice Visor shortcut saves dated logs under `%LOCALAPPDATA%\ViceVisor\logs`. If you started through Americas Launcher, look under `%LOCALAPPDATA%\AmericasLauncher\logs` and copy `game.log` after each session.
2. In the Lab, put the baseline in **A** and the change in **B**. Select the same stretch. For a single log, try **Split A at last change**. A later stretch could be easier or already warmed up.
3. Compare frame times, sampled VRAM, file occupancy and reuse. The Lab summarizes the timing windows VODKA logs. Its P99 row is the median of window P99 values. [See the test plan](docs/ram-assist-research.md) for whole-run percentiles.
4. Use **Export timing CSV** for relative times and frame statistics without raw paths or log lines. Keep your original logs private.

**Want splits?** Use **F10 → End → Start run**. Close the menu, drive, then reopen it to mark a split and finish. The [manual timer](docs/vice-visor.md#start-a-timer-without-making-any-files) includes time in menus. Saved places from Kerosene and WorldSmith are optional.

## After hours in the Garage

![Silver Rush with a 5x power setting, race wheels, blue glow and speed, acceleration and handling bars](docs/art/vehicle-stats.png)

The preview’s [Class Guide](docs/garage.md#read-the-performance-bars) gives all **205 vehicles** five-segment estimates for speed, acceleration and handling by vehicle class. **Power** shows your actual build setting. Press **F9** behind the wheel to see live mph and km/h.

### Midnight Customs and Dream Garage · development preview

Press **F10 → G**. Take the **Violet Hour** Itali RSX into Midnight Customs. Try **Remix this build** until the colors click. Send it to the center bay, then pick a classic and a bike to flank it. The display goes into the lot where you're standing, so bring some space.

![Dream Garage preview with three display bays and an open showroom option](docs/midnight/dream-neon.png)

[Build a lineup](docs/midnight.md) · [Try Animal Storm](docs/animal-storm.md) · [Set up a shoot](docs/midnight.md#shoot-a-scene) · [Play your music](docs/vice-radio.md) · [Replay a performance recording](docs/recorder.md)

*The screenshot uses simulated game replies. In a separate [in-game test](docs/midnight.md), the Neon coast lineup filled all three bays and cleared successfully. Placement depends on the space around you.*

### Movie cars

![A silver tuner coupe and a coral sport bike in a neon waterfront workshop at sunset](docs/art/after-hours-garage.jpg)

*Concept art from the Vice Visor workshop. The menus below show the actual interface with a simulated story plugin.*

Once you're happy with the drive, give yourself a reason to take the long way home. Press **F10 → G → Movie cars**. Start with **Skyline / Silver Rush**, the silver and blue Elegy with Harbor Grey paint, deep Met Blue trim and blue underglow.

![F10 Movie cars showing the silver and blue Elegy and the collection of 12 builds](docs/visor-movies.png)

All 12 movie builds, including both motorcycles, start with **Acceleration → Quick 5x** and **Headlights → On**. Check **Power**, **Rims** and **Lights** in the F10 preview before you spawn. Leave the Elegy parked, hop in when you're ready and tap **F9**. The speed in **mph and km/h** comes from the game. **Power 5x** is the acceleration setting. [Compare the same car at 1x, 2x and 5x](docs/garage.md#how-to-check-your-acceleration-with-f9).

**Missing tires on an old build?** [Spawn a fresh copy](docs/garage.md#why-did-my-tires-disappear). Vice Visor now keeps the vehicle's factory wheel positions and skips the old numbered wheel sets. You can still choose **Rims**.

**Make it yours.** Highlight a vehicle in Spawn and press **V** to open the studio. Try two-tone paint, tint, neon and lights. Save **32 personal builds** per game profile. To remember the supported parts on a car you're driving, choose **Garage → Save current vehicle**.

The 12 movie-inspired builds use models and parts already in the game. The studio draws a class illustration in the colors you chose. The real body shape, visible paint surfaces and available parts depend on the model. There are no replica decals or licensed car downloads.

### F10 palettes

Open **Garage → Visor theme**. Browse to preview the palette, then confirm. Four favorites are shown below. The development preview also includes **Carbon**, **Ocean Drive** and **Contrast**. Try Contrast for white text and yellow highlights on black.

| Coast · Silver Rush | Sunset · Solar Flare |
| :---: | :---: |
| ![Coast theme with the silver and blue Elegy](docs/f10-coast.png) | ![Sunset theme with the gold Penumbra FF](docs/f10-sunset.png) |
| **Lagoon · Night Rider** | **Midnight · Ocean Drive** |
| ![Lagoon theme with the Carbon RS sport bike](docs/f10-lagoon.png) | ![Midnight theme with the 1996 Infernus](docs/f10-midnight.png) |

[Browse all 12 movie builds](docs/garage.md#movie-cars-and-night-rides) · [Save your Garage](docs/garage.md#keep-your-builds) · [Install the story plugin](docs/spawn.md#install-the-story-plugin)

## GTA 6 story mode menu and hotkeys

**Playing on a controller?** In the development preview, hold **Menu ☰** on Xbox or **Options** on PlayStation for about **0.6 seconds** to open Vice Visor. Click the **left stick** for the first-person FOV slider. With the overlay closed, hold **View** or **Create / Share** to toggle first person. [See the controller shortcuts for Garage, Spawn and live stats](docs/vice-visor.md#controller-shortcuts).

The **development preview** offers **285 models** across **205 vehicles** including **17 motorcycles**, **32 animals**, **36 civilian NPCs** and **12 props**. Use the [spawn catalog](docs/catalog.md) to find a ride, a Florida panther or a flamingo.

**Animal Storm** · Open **F10 → Spawn → Wildlife**, then press **Up** from the first group. Try **Checkout crew** for a cat and a Chihuahua, or take **Bird parade** outdoors. Review the mix and confirm one timed wave. **Stop & clear** ends it early. [See the six mixes, timer and cleanup controls](docs/animal-storm.md). This feature needs the matching preview runner and story plugin. The pair appeared together in our outdoor test. Leave room around you for larger waves.

**Casting a street scene?** Open **F10 → Spawn → Civilian NPCs**. Try **Shuffle look** in [Women's looks or Men's looks](docs/catalog.md#civilian-npcs) for a pick from 24 new civilian models. Check the pick and placement before you confirm.

| Motorcycles | Wildlife |
| :---: | :---: |
| ![Sunset theme in the F10 motorcycle catalog](docs/visor-motorcycles.png) | ![F10 wildlife placement preview for an alligator](docs/visor-wildlife.png) |

**First spawn** · Stand on foot in a clear, level spot. Face the open space. Select **F10 → Spawn → Vehicles → Sports & supercars → Banshee**. Check the proposed placement and seat. Confirm once more to send the request. The character's direction can differ from the camera. The game can decline a model.

**Polar bears** · In the preview, open **F10 → Spawn → Wildlife → Wild mammals → Polar bear**. Your old favorite automatically selects the new model. For all [32 animals](docs/catalog.md#wildlife), Vice Visor waits for the model to load before asking the game to create it. If F10 says **Visibility unconfirmed**, [check the area](docs/spawn.md#what-if-i-hear-the-animal-but-cant-see-it) before trying again.

| While F10 is open | What happens |
| --- | --- |
| **Left / Right** or shoulder buttons | Change tabs while browsing. Use **Up / Down** to move, **Enter / A** to select and **Esc / B** to back out. |
| **P** · **R** | Open Performance or jump directly to RAM Assist. |
| **F / Y** · **Home** | Pin a setting and open Favorites. Pinned models have a separate list in Spawn. |
| **S / X** · **V** | Open [Spawn](docs/spawn.md) or edit a highlighted vehicle in the studio. |
| **G** · **Q** | Open Garage or immediately repeat the last vehicle spawn while browsing. Get out and check the space before using Q. |
| **Vehicle** | Repair, wash or customize the vehicle you're driving. An owned car may keep changes. |
| **World** | Set the hour and weather or choose a Leonida scene. |
| **Player** | Toggle [God Mode](docs/spawn.md#god-mode-health-and-armor), restore health or armor, drop a health kit, [refill ammo or preview four weapon sets](docs/spawn.md#ammo-and-weapon-sets). |
| **Life** | In the development preview, [create your portrait, work a shift or buy a home](docs/vice-life.md). |
| **End** | Open Benchmark for the optional stopwatch. |

### Leonida after dark

Open **F10 → World → Leonida scene → Vice City neon** for a clear night at 10 PM. Or try the Keys just before sunset. Set the same scene before each drive to keep lighting and weather consistent when you compare frame times. The [desktop shortcut](docs/desktop-updates.md) updates the runner and story plugin together.

- **[Leonida road trips](docs/spawn.md#leonida-road-trips)** give each of six regions a time, weather and a choice of five to seven rides. Drive over first. **Spawn → Leonida road trips → Leonida Keys → Set the scene** brings golden hour to your current spot. Try the Manana. You can also use **World → Match my clock** to set the hour from your PC.
- **[Leonida sightings board](tools/leonida-sightings.html)** collects reports of the UFO, Ghost Lady, Skunk Ape and more. Check where the guides disagree, log your own finds and export saved places as an F10 checklist. The reports are unverified. Open `tools/leonida-sightings.html` from the extracted source ZIP. The desktop updater leaves this optional browser tool separate.
- **[Player → Play Lucia as](docs/spawn.md#play-as-mandy-in-place-of-lucia)** switches between Lucia and Mandy after [installing Mandy Love](#install-mandy-love). Use **Mandy's outfit** for one of nine looks. The in-game menu and desktop manager share the same settings.

## Common questions

### Can I use the GTA 6 FPS counter without the trainer?

Yes. The [Vice Visor runner](#build-this-fork) provides the overlay. You can leave RAM Assist off, skip ViceHook and never open Spawn. The complete Windows installer checks for ViceHook because it installs the story plugin as well.

### Will this work on any LARP build?

The menus and cache live in this VODKA fork. Use its `vodka.exe`. Dropping the plugin into another runner won't install the performance features. [Check the launcher paths and locked settings](docs/gta-6-fps-larp-vodka-americas-launcher.md#where-are-my-americas-launcher-and-larp-settings).

### Can I use RAM as VRAM to get more FPS?

The graphics card keeps the same physical VRAM. If the GPU is busy, try a lower render resolution. If you're over budget, test a shorter draw distance or coarser textures. If the game keeps reading and decoding the same files, that's the case RAM Assist is designed to help.

### Is Vice Visor an official PC release?

This is an independent community project for offline story mode. Supply your own game files. Vice Visor has no affiliation with Rockstar Games or Take-Two. The [original project notes](UPSTREAM.md) cover platform requirements.

### F9 works but F10 Spawn is offline. What's missing?

Check the [plugin status messages](docs/spawn.md#why-is-the-f10-spawn-menu-missing-or-offline), game build and both files under `mods`. If you see the stock settings panel instead of Vice Visor, check which `vodka.exe` the launcher started.

## Build this fork

Use Windows x64, rustup, Visual Studio C++ Build Tools, the Windows SDK and the DirectX Shader Compiler. The repository pins the Rust toolchain.

```powershell
git clone https://github.com/jthmz/Vice-Visor.git
Set-Location Vice-Visor
cargo build --locked --release -p larp --bin vodka
.\target\release\vodka.exe config
```

Use the runtime setup in the [original VODKA guide](UPSTREAM.md#quick-start) with your own game files. **Launch the executable you built here.** Installing a stock upstream release can replace the Vice Visor build. The executable keeps its original `vodka.exe` name so existing launchers, settings and saves keep their usual paths.

For preview story features, [build the story plugin](docs/spawn.md#install-the-story-plugin) from the **same checkout**. Keep the runner, matching shaders, runtime dependencies, ViceHook and plugin in a separate working folder. The [desktop build tools](docs/desktop-updates.md#signed-updates-and-local-builds) can build a test copy without changing the active installation. You can keep a [separately installed preview](docs/desktop-updates.md#play-a-local-preview) alongside the signed setup and choose which one to launch.

<details>
<summary><strong>Under the hood · What gets cached, and when does it let go?</strong></summary>

The [file cache](crates/larp-hle/src/modules/dstorage/asset_cache.rs) handles eligible plain, zlib and BCPack reads from read-only files. Results are keyed by file generation, offset, sizes and decoding options. Reopening a file gives it a new identity. Memory inputs bypass the file cache.

Requests use 64 independently locked groups and a second-chance eviction policy. Eligible sizes range from 4 KiB to 16 MiB. The system skips an insertion if it cannot make space within a bounded amount of work. Existing readers can finish using a block even when the cache releases its copy.

The extra cache requires both available physical RAM and Windows commit headroom to reach 16 GiB before activation. It limits growth as those margins shrink. Below 12 GiB, background cleanup starts releasing retained file data. Lowering the preset also triggers cleanup. Metadata, in-flight buffers and the rest of the game use memory beyond the preset. The original page and zlib pools shrink through normal reuse.

Manual `LARP_ARENA_KEEP` and `LARP_INFLATE_CACHE_MB` settings retain priority. A manual zlib limit keeps ordinary zlib reads on the original cache path. The log records `RAM assist archive stats` while the file cache is running.

</details>

<details>
<summary><strong>Run the automated tests</strong></summary>

With Node.js and the Rust build tools installed, run `./scripts/check-ram-assist.ps1`. Add `-LabOnly` to check the offline browser tools. The optional `-Stress` flag requires sufficient physical RAM and commit headroom and verifies that the 4 GiB allocation actually ran.

On Windows, run `.\scripts\Test-ViceVisorMods.ps1` to exercise the manager in temporary folders. The tests simulate downloads and check backups, character settings, repair, update and removal. The setup and updater suites are `.\scripts\Test-ViceVisorInstall.ps1` and `.\scripts\Test-ViceVisorUpdates.ps1`.

For Rust-only checks, use the following command.

```powershell
cargo test --locked --lib -p larp-game -p larp-gpu -p larp-hle -- ram_assist settings:: cardmem:: pager:: modules::dstorage:: shadow::host_ram_floor ownedslab:: overlay:: population:: gameinput::tests::
```

To repeat the optional 4 GiB test on a host with at least 64 GiB of available RAM and commit headroom, run the following in a fresh PowerShell session. Look for the `4 GiB retained` line to confirm the large allocation ran.

```powershell
$env:LARP_TEST_4GIB = '1'
try {
    cargo test --locked --lib -p larp-hle -- asset_cache:: --nocapture
} finally {
    Remove-Item Env:LARP_TEST_4GIB
}
```

</details>

## Credits

If Vice Visor made your ride smoother, [buy Joe a coffee on PayPal](https://www.paypal.com/donate/?hosted_button_id=P9R2QD2ZAKKN6). Tips help fund development and testing. All features are free.

**Joe Martin ([@jthmz](https://github.com/jthmz))** created Vice Visor, its high-memory presets and the earlier [Joe Dash experiment](https://github.com/jthmz/larp-arc-offload#credits-and-license) behind Dual GPU. Thanks to everyone who built the layers underneath.

| Project and people | What Vice Visor builds on |
| --- | --- |
| [LarpCity and LARP contributors](https://github.com/larpcity/larp), **skuza** and the [VODKA team](https://github.com/skuza-oss/vodka) | The Windows compatibility layer, texture conversion, runtime catalog, profile command, settings and game input. [Original credits](UPSTREAM.md) · [GPL license](LICENSE) |
| [Tequila by Xmarc / recompdev](https://github.com/recompdev/tequila), OceanDrive, DarlingLucia, rison1337 and the [contributors named in the changelog](CHANGELOG.md) | Scheduling, hitch diagnostics, graphics work and upstream fixes. [VI-Ultrawide by outcome](crates/larp-ultrawide/CREDITS.txt) powers ultrawide support. |
| [ViceHook by Ethan Aldrich](https://github.com/0x000NULL/vicehook/tree/v0.9.0) and [ScriptHook VI NativeDB](https://github.com/modpapi/scripthook-vi) | Runtime integration, SDK wrappers, model and part identifiers. [MIT license](third-party/vicehook/LICENSE) · [NativeDB attribution and CC BY 4.0 notice](third-party/vicehook/NOTICE.md) |
| [Kerosene by ACDevkit and contributors](https://github.com/ACDevkit/Kerosene) | Saved-place format, catalog labels, wildlife names and model-specific part IDs. [MIT license](third-party/kerosene/LICENSE) |
| [worldsmith by worldsmithh](https://git.gtahub.st/WorldSmith/WorldSmithTrainerVI) and [Menyoo DX12 by joeplenty](https://github.com/joeplenty/menyoo-dx12) | Saved-place compatibility and menu inspiration respectively. [WorldSmith attribution](third-party/worldsmith/NOTICE.md) |
| [Mandy Love by DeathWeaver](https://github.com/UnrisenWeaver/mandy-love-vodka) and [Protagonist Swap by Sweet-Victory](https://github.com/Sweet-Victory/protagonist-swap-mod) | The separate character swap mod behind the manager’s controls. [License and upstream credits](https://github.com/UnrisenWeaver/mandy-love-vodka/tree/e72b195ef71d8f527fcd70b20117cdd44d3de22b#licence-and-credits) |
| [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor) and [VISE](https://github.com/letilav0/VISE) | Optional in-game 3D editor and script extender for Studio. [Versions, licenses and contributor acknowledgments](docs/vice-life-research.md) |
| Microsoft, SDL contributors, NVIDIA, AMD, Intel, [sdli1995](https://github.com/sdli1995/dlssg_for_sm86) and [dashdogy](https://github.com/dashdogy/MFG-Unlocker) | Separately sourced runtime files, including the INT8 accelerator and MFG-Unlocker. [Publisher links and checksums](scripts/get-runtimes.ps1) |

The launcher reads the existing Americas Launcher configuration and can reuse matching runtime files. The pixel mascot, dashboard and gallery are Vice Visor artwork. Your custom cover and outfit photos stay on your PC.

The development build integrates the runner, shaders and runtime scripts from [skuza-oss/vodka v0.7.3 at `8ae22b0`](https://github.com/skuza-oss/vodka/commit/8ae22b02f19c15bf0da60a8f0d4fb076004e88f7) with Vice Visor’s local fixes and story features. No game files, personal settings, saves or proprietary runtime binaries are included.
