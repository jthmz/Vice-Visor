<img align="right" src="docs/vice-visor-icon.png" alt="Vice Visor sunset icon" width="104">

# Vice Visor · GTA 6 vehicle spawner, FPS overlay and RAM Assist for VODKA

**Vice Visor** is an unofficial **Grand Theft Auto VI** (GTA 6) offline story mode trainer and performance monitor by [Joe Martin](https://github.com/jthmz). Built on VODKA for Windows x64, it brings a vehicle, NPC and prop spawner to **F10** and a live FPS, RAM and VRAM overlay to **F9**.

**Find your ride.** Press **F10 → Movie cars** for a silver and blue Elegy, open **Vehicles → Motorcycles** for 17 bikes or try **Wildlife** for alligators and panthers. The [spawn catalog](docs/catalog.md) has 205 vehicles, 16 animals, 12 civilian NPCs and 12 props.

**[Install on Windows](docs/install.md)** · [Latest stable release](https://github.com/jthmz/Vice-Visor/releases/latest) · [Personal Garage](docs/garage.md) · [Experimental Smart cache](docs/smart-cache.md)

![The Vice Visor Garage with a silver and blue Skyline-inspired Elegy and 11 other movie builds](docs/visor-movies.png)

*The Garage renderer shows an original class illustration with your chosen finishes. Movie-inspired builds use existing game models and parts. The screenshot comes from an offline test.*

**Build a car before you spawn it.** Highlight a vehicle in Spawn and press **V** to try two-tone paint, tint, underglow and rims. Save up to **32 builds** and recall the last spawn with **Q** while F10 is open. **G** takes you straight to the Garage. Choose **Visor theme** to preview Coast, Sunset, Lagoon or Midnight.

**[Build on Windows](#build-this-fork)** · [Install the spawner](docs/spawn.md#install-the-story-plugin) · [Show FPS and VRAM](docs/vice-visor.md#how-to-show-fps-ram-and-vram-in-game) · [Set up Auto](docs/ram-assist-explained.md#how-auto-chooses-a-limit) · [Desktop shortcut and updates](docs/desktop-updates.md)

**Compatibility.** The optional story plugin targets **story build 1.0.2.1** with [ViceHook 0.9.0](https://github.com/0x000NULL/vicehook/releases/tag/v0.9.0). Bring your own game files. The performance tools work without the story plugin. This project targets offline play only and has no affiliation with Rockstar Games or Take-Two.

## GTA 6 story mode menu and hotkeys

![F10 with the Spawn menu, keyboard shortcuts and vehicle placement controls](docs/visor-menu.png)

*Renderer preview from the offline menu test with a simulated plugin connection.*

| Try this | In the game |
| --- | --- |
| **Spawn your ride** | Stand on foot with open ground ahead. Choose **Spawn → Vehicles → Sports & supercars → Banshee**. Press Enter or A again to confirm. |
| **Make it yours** | Use **Vehicle** to customize the car you are driving. Choose **G → Save current vehicle** to save the supported parts. |
| **Set the scene** | **World** offers six weather choices, automatic weather, a clock and a shortcut to traffic controls. **Player** has movement rates and appearance cleanup. |
| **Play as Mandy** | With the separate [Mandy Love](https://github.com/UnrisenWeaver/mandy-love-vodka) mod installed, **Player → Play Lucia as** switches between Lucia and Mandy, picks one of Mandy's nine outfits and chooses whose wardrobe she wears. |
| **Chase the rumors** | Open the [Leonida sightings board](tools/leonida-sightings.html) for the UFO, the Ghost Lady, the Skunk Ape and more. It shows where guides agree, tracks what you have seen and exports your saved places as an F10 checklist. |
| **Tour Leonida** | **Spawn → Leonida road trips** has a shelf for each of the state's six regions. **Set the scene** changes the clock and weather together, then pick a ride that suits it. Try **Leonida Keys** for golden hour and a Manana. |
| **Pin a favorite** | Use **F / Y** on a model for Spawn favorites or a Performance setting for **Home → Favorites**. |
| **Use spare RAM** | **F10 → R** jumps to RAM assist. Press Enter, choose **auto** with the arrows and press Enter again. The limit adjusts as other apps come and go. |
| **Watch it work** | **F9** shows the live cache, reuse speed, game memory, PC RAM and VRAM budget. Press again for detail, then once more to hide. |
| **Change the streets** | **F10 → Drive → Street profile** switches between Quiet, Light, Normal and Rush hour. Restore your earlier settings before exiting. |
| **Time a route** | **F10 → End → Start run**. Close the menu, drive, then reopen it to mark a split and finish. No files required. |
| **Check a hitch** | **F9 twice** from hidden shows frame times and cache misses with Auto or a 16–128 GiB preset. |

[**Your first drive**](docs/vice-visor.md) · [**Offline route planner**](tools/route-planner.html) · [**Compare timed runs**](tools/ram-assist-lab.html) · [**Try the cache simulator**](tools/second-lap.html) · [**Sightings board**](tools/leonida-sightings.html)

The optional timer accepts saved places from Kerosene and WorldSmith. All five HTML tools run locally. Download the raw files or open them from your clone.

## Common questions

**How do I spawn a car?** In a clear area, stand on foot and press **F10 → Spawn → Vehicles**. Pick a category and model, then confirm. [See all 245 models](crates/larp-hle/src/settings/menu/spawn/catalog.rs) or [troubleshoot a disconnected plugin](docs/spawn.md).

**How do I get the Skyline look?** Open **F10 → Spawn → Movie cars → Skyline / Silver Rush**. It pairs the Elegy with Harbor Grey, Harbor Blue, underglow and racing rims. [See all 12 designs](docs/garage.md#movie-cars-and-night-rides).

**What is a Leonida road trip?** A shortcut for dressing wherever you already are. Each of the six regions pairs one time-and-weather scene with five to seven models from the same catalog. [See the six trips](docs/spawn.md#leonida-road-trips). Nothing moves you there, so drive over first.

**Can I use just the FPS counter?** Yes. Build the runner and press **F9** for FPS, frame time and memory. You can skip the spawner, benchmarks and RAM Assist.

**Does spare RAM give me more VRAM?** Physical VRAM stays fixed. RAM Assist can serve repeat requests from a file cache in system memory. [See the measurements and limitations](docs/ram-assist-research.md).

## What do you do with 512 GB of RAM after work?

My PC has **512 GB of system RAM** and an **RTX 4090 with 24 GB of VRAM**. That's a lot of memory sitting around while I drive past the same block for the fifth time.

So I built RAM Assist around a simple question. **If we already did the work to read and unpack that street, why do it again?**

Imagine taking the long way around the waterfront. The first time through, VODKA reads the files it needs and decodes the assets. Keep driving and the renderer can replace those textures with whatever comes next. Turn around, come back over the bridge, and the game might ask for those exact blocks again. If they're still in the RAM cache, VODKA can copy the finished bytes straight from there.

That's the bet behind this project. **The second lap is where it gets interesting.**

> [!IMPORTANT]
> Your 24 GB card stays a 24 GB card. The extra memory holds reusable data on the CPU side. The GPU still needs to receive and render it. A larger cache can save repeated reads and decompression, but it can't make a GPU-bound frame render faster.

## New to all this? Take a test drive

[**Read the plain-English guide**](docs/ram-assist-explained.md) to follow a hotel sign from the SSD to your screen. Then download [**The second lap**](tools/second-lap.html) and open the HTML file in a browser. Move the slider, change the preset and try turning around. The little colored strips show which requests the cache could answer in a simplified model.

One surprising result came from testing the actual cache logic with a made-up route. With room for 13 of 20 pieces, driving the same loop again gave **zero hits**. Turning around gave **13 hits**. A different rule for keeping new pieces helped on the loop and hurt after changing neighborhoods. [See the results on both routes](docs/ram-assist-research.md#the-route-order-experiment). You can now try [Smart cache](docs/smart-cache.md) under **F10 → R**. Its results depend on the route. Auto stays available.

## How much RAM should I give it?

**[Try the Auto budget calculator](tools/auto-budget.html)**. Open it locally and choose a 512 GiB workstation or a 128 GiB PC. Try opening a video editor while the game is running. The example shows how much room Auto would give back.

Open **F10 → Performance → RAM assist** in a build of this fork. Press **Enter**, choose with the arrow keys and press **Enter** to save. Choose **off** or **default** to return to standard VODKA behavior.

| Preset | Extra file cache | When I'd try it |
| --- | ---: | --- |
| **cache** | Off | Try the expanded 3 GiB base cache on its own. |
| **auto** | 0–125 GiB | Give the game flexibility when browsers, editors or other apps also need RAM. |
| **16 GiB** | 13 GiB | Start here. Drive a familiar route and check the counters. |
| **32 GiB** | 29 GiB | The 16 GiB cache fills and you regularly revisit the same areas. |
| **64 GiB** | 61 GiB | You have a workstation with plenty of headroom and a long route to test. |
| **128 GiB** | 125 GiB | You built a machine like mine and want to find out where the returns stop. |

**Why does 128 show 125?** Every enabled mode leaves up to 2 GiB for the regular decoded zlib cache and 1 GiB for reusable streaming pages. The file counter shows the rest. Choosing 128 GiB does **not** immediately allocate 128 GiB. The cache fills as you play, and a workload that uses 6 GiB can stay at 6 GiB.

**How Auto thinks about a big workstation.** Imagine 512 GiB installed and 440 GiB available, with plenty of Windows commit headroom. Auto sets aside a quarter of the machine in its calculation, then allows half the remaining headroom for file results, up to 125 GiB. Here it hits that ceiling. If you open a huge project, Auto can lower the limit and retire old entries. The setting stays on Auto. [Work through a smaller example and see the safeguards](docs/ram-assist-explained.md#how-auto-chooses-a-limit).

Each size also has a **+ guard** version. Guard lets eligible new buffer copies stay in system RAM sooner as VRAM fills. It lowers their placement threshold by 10% of the GPU memory budget, capped at 2 GiB. It leaves existing GPU resources alone. Reads across PCIe can cost frame time, so **try plain 16 GiB before enabling Guard**.

## The two-lap test

1. **Pick a repeatable route.** Use the same save, camera, resolution, upscaler and frame generation settings. Drive it twice with RAM Assist off. Check frame times in **F9**.
2. **Repeat with 16 GiB.** Restart between comparisons to clear the session cache. Use lap one to warm it and lap two to look for repeatable changes in frame times.
3. **Read the F10 counters.** Highlight RAM assist. Here's an illustrative example.

```text
Files 8192/13312 MiB | 35% hits | 6120 MiB reused this run
```

**Files** shows how much file payload is retained against its current ceiling. **Hits** counts the share of eligible file requests served from the session cache. **Reused** adds up those bytes across the run, so the same block can count more than once.

In this example there's still 5 GiB of space. Moving to 128 GiB wouldn't help this route fit any better. If the cache is full and a larger preset improves repeat visits, that's a reason to keep the larger preset.

**What has actually been tested?** The automated stress test retained 4 GiB across 1,024 synthetic blocks, sampled every 4 KiB page on readback and verified the retained payload counter returned to zero after switching off. Tests also exercise the menu, cache eviction and failed reads. On a 512 GB workstation, the [full capacity test](docs/ram-assist-research.md#capacity-test-on-a-512-gb-workstation) also filled the 128 GiB preset’s entire **125 GiB file cache**, checked 8,000 synthetic blocks and stepped down to zero. That test excludes the two base pools. Gameplay FPS gains remain unverified. If you publish a comparison, include both laps, frame times, hit rate and cache occupancy.

## Watch your memory while you play

![F9 sample with the mint file cache, purple PC RAM and blue VRAM bars](docs/visor-memory.png)

*Sample readings from the renderer test. Your machine supplies the live numbers.*

Press **F9 once** from hidden. The **mint bar** shows how much file data Vice Visor is holding right now. The graph below it shows how quickly the game is reusing that data. A full bar and a flat graph can both be correct when you stand still. Move back through a busy area to see if reuse picks up. The graph scales to the highest recent rate.

The cache is part of the game process. The **purple bar** covers the whole PC, including the game. The **blue bar** compares graphics memory in use with the current Windows GPU budget. Adding those numbers together would count some memory twice. Spare PC RAM can reduce repeat work but cannot expand the memory chips on the graphics card.

## Did the game hitch when the cache missed?

Press **F9 twice** from hidden with Auto or a 16–128 GiB preset selected. Below the memory bars, the **Frame times** and **File misses** graphs cover the same intervals. Both scroll right to left and hold up to 120 frames.

```text
File misses          27 / 120f
Spikes with misses      2 of 5
Advice              Try 32 GiB
```

In this example, five frames took more than 1.5 times the recent median. Two of those frames also saw a cache miss. That coincidence is a clue. Storage is asynchronous, so a miss can affect a later frame, and unrelated work can stall a frame too.

For a fixed preset the last line is a suggestion. It never changes your settings. Auto shows its current file limit there instead. After at least 30 seconds and 256 eligible reads, the fixed-size advisor looks for **blocks that were evicted and then requested again**. It suggests moving up one size only when the file cache is at least 90% full, those repeat misses are frequent and Windows reports enough headroom. A busy first visit alone won't earn an upgrade.

After two minutes of light use with successful hits and no detected repeat misses, the advisor can suggest a smaller preset. It keeps only a bounded sample of recent evictions. Treat the advice as a reason to try a comparison, and let frame times decide.

## Put two laps side by side

**[RAM Assist Lab](tools/ram-assist-lab.html)** is a single offline HTML file. Download the raw file from GitHub and open it in a browser, or open it directly from your clone. Try **Load demo** for a synthetic example. There's no server, account or package installation.

1. Save a copy of `game.log` after each run. AmericasLauncher users can look in `%LOCALAPPDATA%\AmericasLauncher\logs`.
2. Open the baseline in **A** and the comparison in **B**. Choose the same stretch in both. For timed runs, select a completed route on each side. You can open the same log twice to compare laps. The table shows each leg, elapsed times and the difference at the finish. Compare the median, P95, P99 or longest interval alongside sampled VRAM use, file occupancy and reuse.
3. Changed settings while driving? Load that log in **A** alone, choose **Split A at last change** and switch between adjacent periods. Use this for exploration. A later stretch can benefit from a warm cache or simply be an easier scene.
4. **Export timing CSV** for relative times and frame statistics. Raw paths and log lines stay out of the export. Keep the original logs private.

The Lab summarizes the timing windows VODKA prints. Its P99 row is the median of window P99s. For a whole-run percentile or generated-frame analysis, see the [research and repeatable test plan](docs/ram-assist-research.md).

**My favorite question for a 512 GB rig** is whether 16 GiB and 128 GiB give you the same second lap. If the smaller cache already holds the route, the useful answer might be to leave the other 112 GiB free.

## Build this fork

Use Windows x64, rustup, Visual Studio C++ Build Tools, the Windows SDK and the DirectX Shader Compiler. The repository pins the Rust toolchain.

```powershell
git clone https://github.com/jthmz/Vice-Visor.git
Set-Location Vice-Visor
cargo build --locked --release -p larp --bin vodka
.\target\release\vodka.exe config
```

Use the runtime setup in the [original VODKA guide](UPSTREAM.md#quick-start) with your own game files. **Launch the executable you built here.** Installing a stock upstream release can replace the Vice Visor build. The executable keeps its original `vodka.exe` name so existing launchers, settings and saves keep their usual paths.

If you use the Windows Americas Launcher setup with the story plugin, the optional [desktop shortcut](docs/desktop-updates.md) checks for signed stable updates before starting the game. A source commit alone does not trigger an update.

<details>
<summary><strong>Under the hood · What gets cached, and when does it let go?</strong></summary>

The [file cache](crates/larp-hle/src/modules/dstorage/asset_cache.rs) handles eligible plain, zlib and BCPack reads from read-only files. Results are keyed by file generation, offset, sizes and decoding options. Reopening a file gives it a new identity. Memory inputs bypass the file cache.

Requests use 64 independently locked groups and a second-chance eviction policy. Eligible sizes range from 4 KiB to 16 MiB. The system skips an insertion if it cannot make space within a bounded amount of work. Existing readers can finish using a block even when the cache releases its copy.

The extra cache requires both available physical RAM and Windows commit headroom to reach 16 GiB before activation. It limits growth as those margins shrink. Below 12 GiB, background cleanup starts releasing retained file data. Lowering the preset also triggers cleanup. Metadata, in-flight buffers and the rest of the game use memory beyond the preset. The original page and zlib pools shrink through normal reuse.

Manual `LARP_ARENA_KEEP` and `LARP_INFLATE_CACHE_MB` settings retain priority. A manual zlib limit keeps ordinary zlib reads on the original cache path. The log records `RAM assist archive stats` while the file cache is running.

</details>

<details>
<summary><strong>Run the automated tests</strong></summary>

With Node.js and the Rust build tools installed, run `./scripts/check-ram-assist.ps1`. Add `-LabOnly` for the Lab, route planner and teaching model checks alone. The optional `-Stress` flag requires sufficient physical RAM and commit headroom and verifies that the 4 GiB allocation actually ran.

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

**Joe Martin ([@jthmz](https://github.com/jthmz))** created Vice Visor and its high-memory presets. **skuza** and the [VODKA contributors](https://github.com/skuza-oss/vodka) built the compatibility layer this work extends. See the [original credits](UPSTREAM.md) and [GPL license](LICENSE).

Saved-place support follows the formats used by [Kerosene by ACDevkit](https://github.com/ACDevkit/Kerosene) and [worldsmith by worldsmithh](https://git.gtahub.st/WorldSmith/WorldSmithTrainerVI) ([attribution notice](third-party/worldsmith/NOTICE.md)). [Menyoo DX12 by joeplenty](https://github.com/joeplenty/menyoo-dx12) inspired the menu layout. Vice Visor uses VODKA's own settings and input system. The original trainer binaries and artwork are excluded.

The optional story plugin uses [ViceHook by Ethan Aldrich](https://github.com/0x000NULL/vicehook/tree/v0.9.0) and a curated subset of its model and part identifiers. [SDK attribution and licenses](docs/spawn.md#for-contributors).

Based on [VODKA v0.7.0](https://github.com/skuza-oss/vodka/tree/ad61e45734ef790fe2de3f16e425eb566e48fc2d). This fork also fixes two local HLSL names that conflict with the DXC `matrix` type. No game files, personal settings, saves or proprietary runtime binaries are included.
