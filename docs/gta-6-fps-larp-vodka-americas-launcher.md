# GTA 6 FPS tweaks for LARP, VODKA and Americas Launcher

**Start with the symptom.** A rock-steady 30 FPS, a sharp drop around traffic and one ugly hitch at a bridge call for different tests. Open **F9 twice** from hidden in [Vice Visor](../README.md), wait for **Live Insight** to settle and choose the closest match.

[Windows install](install.md) · [FPS cap](#stuck-at-30-or-40-fps) · [GPU settings](#gpu-busy-and-low-fps) · [Traffic](#fps-drops-in-traffic) · [VRAM](#over-vram-budget) · [Stutter](#stutter-when-driving-fast) · [Launcher settings](#where-are-my-americas-launcher-and-larp-settings)

![Vice Visor GTA 6 FPS tweaks for LARP, VODKA and Americas Launcher, with a silver coupe on the coast](art/gta-6-fps-larp-vodka-americas-launcher.jpg)

**By [Joe Martin](https://github.com/jthmz)** · Windows x64 · Grand Theft Auto VI offline story mode

This guide uses the **Vice Visor build of VODKA**, a Windows fork of the LARP compatibility layer. Americas Launcher points to your game. Vice Visor supplies the runner that draws F9 and F10. You bring your own game files. A stock runner or different LARP fork can have different controls.

The pictures show the actual menus running on test data. The numbers below explain the controls and give you comparisons to run on your own PC. There's no universal best preset.

## A one-minute check before you change anything

1. Pick a street where the game feels rough. Remember the car, camera, time of day and direction. Leave frame generation and the frame cap where they are.
2. Press **F9 twice** from hidden and drive for about a minute. Note **FPS**, **1% low**, the message under **Live Insight** and the **VRAM budget**. If one corner hitches, remember where.
3. Open **F10 → P** for Performance. Record the current value. Press **Enter**, choose with the arrows and press **Enter** to save. **Esc** cancels an edit. Follow the row's timing. If you see **next start**, relaunch before judging it.
4. Get back to the start. Once the scenery settles, cycle F9 through **hidden** to clear the timing history. Open it again and measure the same minute. Hiding F9 clears its samples while the game's RAM cache stays warm.

**What counts as a win?** If the hitch gets smaller on repeated tests and you're happy with the picture, keep that change. If the number went up but the corner still feels bad, restore the old value and try a different cause. An **A → B → A** comparison can catch a second pass that got smoother just because the game had seen the area before.

## Stuck at 30 or 40 FPS

Check **F10 → P → Frame-rate cap** before touching textures. A steady **33.3 ms** per frame corresponds to 30 FPS. **25.0 ms** corresponds to 40 FPS. If the game holds the same value facing both an empty wall and a crowded intersection, a cap is worth checking.

| Target | Time per game frame |
| ---: | ---: |
| 20 FPS | 50.0 ms |
| 30 FPS | 33.3 ms |
| 40 FPS | 25.0 ms |
| 60 FPS | 16.7 ms |

The menu offers 20, 30, 40 and 60 alongside title behavior. If you find a 30 FPS cap, try 60 and check again. That gives the game a higher target. Your hardware and the scene still determine how close you get. Watch for a locked row or **next start**.

**What does `60 (120)` mean in F9?** The large number is the rate of game frames over roughly the last second. The optional number in parentheses estimates how many frames are being presented per second with generation active. In this example the game is producing about 60 of its own frames per second. Keep generation steady between tests and compare the first number.

## GPU busy and low FPS

![F10 Performance rows for the frame-rate cap, upscaler, upscaler mode, frame generation and texture detail](f10-performance.png)

**GPU busy** is a reading of how much time the graphics queue is occupied. **VRAM budget** is how much graphics memory the game is using against the current Windows budget. The GPU can be busy every moment with lots of memory still available.

### DLSS, FSR and XeSS settings

Start with **F10 → P → Upscaler**. The supported options depend on your hardware, installed runtimes and game profile. **Game Default (TAAU)** uses the game's scaling. For an adjustable **Upscaler mode**, choose a supported DLSS, FSR or XeSS path.

The easiest test is to keep the same output size and reduce the size of the picture the GPU draws before upscaling it. Try **Quality → Balanced**, or **Balanced → Performance**. Check your actual starting point. This build can already default to Performance.

| At 1920 × 1080 output | Example internal size | What to look for |
| --- | ---: | --- |
| Quality | 1280 × 720 | A reference for detail in fencing and lettering |
| Balanced | 1120 × 624 | A smaller rendering workload with the same output size |
| Performance | 960 × 544 | A larger cut in pixels, useful for testing a busy GPU |
| Ultra Performance | 640 × 368 | A short diagnostic test if you're already on Performance |

These are [the renderer's rounded sizes](../crates/larp-gpu/src/dlss.rs) for this example. It aligns to 16-pixel tiles. Verify the **Render** line in F9 when available. It shows internal size followed by output size. A change that didn't take effect tells you little about performance.

**Check a moving shot.** Drive past overhead cables, fences and lettering at the same speed. If fine detail breaks up and the slow frames barely change, switch the mode back. Then check the CPU and traffic readings. If you're happy with performance already, you can also try the test in reverse to see how much detail you can recover.

**Why can't I find Resolution in F10?** Output resolution is chosen before the game starts. Use the launcher's resolution control if it provides one. A direct VODKA launch can use `LARP_RESOLUTION`. Upscaler mode changes the internal render size and can usually apply after a renderer reset. Follow the timing shown beside the setting.

## FPS drops in traffic

A processor can have plenty of spare cores while the game waits on one busy thread. Look at **busiest thread** alongside total PC usage and the GPU estimate. A quiet GPU and one thread near its limit are a good reason to leave your image quality alone for the next test.

![F10 Drive tab with traffic and pedestrian density set to 50% using the Light preset](f10-drive-traffic.png)

1. With the supported story build, choose **F10 → Drive → Street profile → Light**. This asks for 50% traffic and 50% crowds.
2. Drive several blocks. Vehicles already on the road can remain. Compare the same intersection after new traffic has had a chance to arrive.
3. If Light helps, try changing **Traffic density** or **Crowd density** separately. If a long view down the avenue still hurts, try **Draw distance scale** at 90% instead of 100% in a separate pass. Look for objects appearing later in the distance.

**To get your original streets back**, use **Restore** in the street profile before exiting. The two density values are saved, while the restore point expires when you quit. Restore draw distance separately if you changed it.

If the message is **CPU busy**, save your work and pause an unrelated heavy background job for the comparison. With **CPU + GPU busy**, test either traffic or upscaling alone so you can tell which one helped.

## Over VRAM budget

The blue bar measures the current budget Windows makes available to the game. That limit can be lower than the capacity printed on your graphics card. Try these separately.

1. **Shorten the view.** Lower **Draw distance scale** one step. Look down the same street and compare VRAM and frame times after the scene settles.
2. **Test texture detail.** Return the view distance to its old value. Try **F10 → P → Texture detail → 1 level down**. Move through the area to give new textures time to stream in. Compare surface detail on a nearby wall or car.
3. **Check the trade.** If the warning clears but road markings turn blurry or the same hitch remains, decide which change is worth keeping. Return to **full** if the texture test costs too much detail.

Extra system RAM cannot increase physical VRAM. [RAM Assist](ram-assist-explained.md) can reuse completed file reads. **+ guard** changes placement for eligible new buffer copies under pressure. It can slow frames when the GPU has to fetch data over PCIe. Test it separately and keep plain Auto for the first cache comparison.

## Stutter when driving fast

**The counter says 60 FPS, but the car seems to catch for a moment.** The counter averages about a second. A single long frame can hide among dozens of quick ones. The detailed panel gives you three ways to look at the same drive.

| F9 reading | How far it looks back | What it tells you |
| --- | --- | --- |
| **FPS** and milliseconds | About a second | How fast the game is producing frames right now |
| **1% low** | Up to about a minute, after 100 intervals | How slowly the worst 1% of game frames arrived, on average |
| **Frame times** and **File misses** | Up to 120 frames | Whether a particular slow frame lined up with a file cache miss |

At 60 FPS, 120 frames cover about **two seconds**. A hitch can roll off the graph and still pull down the 1% low. The [F9 sampler](../crates/larp-gpu/src/overlay/perf.rs) averages the longest 1% of game-frame intervals and converts that time to FPS. If those frames averaged 25 ms, you'd see 40 FPS for the low. Generated frames are excluded.

### One bad corner, three possible explanations

- **Compiling** appears on the first approach. Wait until it clears and pass the same corner again before changing graphics settings.
- **One busy thread** appears every time the intersection fills. Try the [Light traffic test](#fps-drops-in-traffic).
- **Spikes with misses** rises when you come back across the bridge. Use **F10 → R → auto** and check the repeat visit. Look for data being reused and a change in frame times. A cache miss can finish several frames later, so a pair of aligned spikes is only a clue.

**No clear limit** or **Partial data** means the readings don't isolate one cause. Stick to a single change and repeat the same section. **Low free RAM** is a reason to check what else is running before increasing a preset.

[Read a detailed F9 example](../README.md#read-the-corner-that-felt-bad) · [Compare a cold and warm drive](../README.md#the-two-lap-test)

## How much RAM should I use for GTA 6?

RAM Assist needs **16 GiB of available physical memory** and **16 GiB of Windows commit headroom** to switch on. Those are two checks on the same PC. A machine with 16 GiB installed usually won't qualify. You can still use F9 and the graphics tweaks.

For this test, leave your usual graphics settings in place. Play once with RAM Assist **off**. Then choose **auto** under **F10 → R**, relaunch and repeat. Visit the same area twice in each session. On the second pass, check these three numbers together.

| What F9 shows | What I'd do |
| --- | --- |
| File cache still has space and reuse is high | Keep Auto. A bigger ceiling probably won't change what fits. |
| The bar is full and the road feels smooth | Keep playing. A full cache can be doing its job. |
| A fixed preset fills and **Advice** suggests a larger one | Test one step up on the same drive, then compare the slow frames. |
| The ceiling falls as another app begins a big job | Check available RAM and Windows commit headroom. Auto can give space back. |
| Little reuse on a long one-way trip | Turn around. The game may simply have asked for fresh data the whole way out. |

A 128 GiB preset allows up to 125 GiB for file results, with 3 GiB for other pools. Selecting it doesn't reserve a giant block at launch. For the full breakdown, see [Joe's 512 GB workstation experiment](../README.md#what-do-you-do-with-512-gb-of-ram-after-work), [Auto explained](ram-assist-explained.md#how-auto-chooses-a-limit) and [Smart cache](smart-cache.md).

## Where are my Americas Launcher and LARP settings?

Use **Win + R** to open a folder on Windows. The paths below describe the standard Americas Launcher layout. Check them before replacing files or reinstalling anything. You can make the performance changes in F10 without editing JSON by hand.

| Location | What to look for |
| --- | --- |
| `%LOCALAPPDATA%\AmericasLauncher` | `config.json` holds the configured game path. The shortcut reads `GameExe` and uses `GameFolder` for a relative path. |
| `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release` | `vodka.exe` must be the Vice Visor build for these screens. The optional story plugin and ViceHook go in the adjacent `mods` folder. |
| `%LOCALAPPDATA%\larp\data` | Open your game’s folder to find `settings.ini`. Favorites and saved Garage builds live under `ram-assist`. |
| `%LOCALAPPDATA%\AmericasLauncher\logs` | Look here for `game.log` after a launcher session. Keep a copy before the next test if you want to compare logs. |
| `%LOCALAPPDATA%\ViceVisor\logs` | Check `updates.log` for the desktop shortcut's update status. |

### Why is my F10 setting locked or ignored?

- **Environment** means the runner received an override. Check the launch configuration for that row. Examples include `LARP_FRAME_RATE`, `LARP_UPSCALER`, `LARP_UPSCALER_SCALE`, `LARP_DRAW_SCALE` and `LARP_PANEL_SCALE`. A launcher can supply its own values. Changing a saved value won't override a setting forced at launch.
- **Next start** means the edit has to wait for a new session. Close the game and start the same runner again.
- **Different menu** means you should check which runner opened. A stock update or another launcher profile can point back to the original VODKA executable. Check the [installation guide](install.md) first.
- **Spawn offline with working FPS stats** means you can keep using performance tools. [Story controls](spawn.md#why-is-the-f10-spawn-menu-missing-or-offline) have their own plugin, runtime and game build requirements.

The **Vice Visor** shortcut checks for signed stable updates before launch. Pressing Play in Americas Launcher or starting `vodka.exe` directly skips that updater. [Pause, check or roll back a stable update](desktop-updates.md#pause-recover-or-check-manually).

## Keep the tweak that survives a second test

Copy this short comparison into a private note. Test one scene, put the original setting back and see if the problem returns. If you share results, include your CPU, GPU, RAM, build number and both passes. Leave personal paths, account details, full logs and game files out.

| Same street and camera | Original | Change | Original again |
| --- | --- | --- | --- |
| Setting and value | | | |
| Output and internal render size | | | |
| Frame cap and generation | | | |
| Game FPS and 1% low | | | |
| Live Insight and VRAM used / budget | | | |
| First pass and repeat hitch | | | |
| Picture detail you gained or lost | | | |

Want a closer comparison? Open [RAM Assist Lab](../tools/ram-assist-lab.html) locally and load a log on each side. The [benchmark guide](vice-visor.md) explains how to isolate part of a drive. You can do all of the tests on this page without setting up a route.

[**Back to Vice Visor**](../README.md) · [Install on Windows](install.md) · [Latest stable release](https://github.com/jthmz/Vice-Visor/releases/latest) · [Check the setting definitions](../crates/larp-game/src/settings.rs) · [How Live Insight chooses a suggestion](../crates/larp-gpu/src/overlay/perf/sampler/insights.rs)
