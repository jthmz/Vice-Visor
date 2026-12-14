# Dual GPU in Vice Visor

**Experimental · Windows development preview · Off by default**

The [current launcher](desktop-updates.md#install-the-shortcut) can save a mode for the next regular preview launch. The texture work and the F9 comparison require the [development runner](../README.md#build-this-fork). Signed Vice Visor 0.3.1 predates Dual GPU. Choose **Play Life preview** or **Local preview** for a [shared-settings preview](desktop-updates.md#play-a-local-preview). Studio copies the settings once at setup. Once in Studio, use **F10 → R → ↓** to change its own mode.

The main card still draws the game. When the game reads a texture, it sometimes has to rearrange small blocks of pixels into straight rows. The main card already handles many of those jobs. A second card can try some of the work that would otherwise fall to the CPU. The catch is travel time. Sending the blocks to another card and copying the answer back can take longer than doing the work locally.

## Choose a mode on the dashboard

![Vice Visor Dual GPU settings with Off, Test and Auto choices](art/vice-visor-dual.png)

With VODKA closed, click **Dual GPU** at the bottom right of the launcher. Choose **Test → Save Test** for a first comparison. **Auto → Save Auto** lets the helper take qualifying jobs. **Off → Save Off** restores the normal path. The save button is disabled when the selected mode matches your existing setting.

You can save a preference on a one-card PC. A comparison needs two supported adapters. If the launcher cannot find your settings, start VODKA once and exit to create the game profile. The launcher writes the `dual_gpu` setting to that profile. While VODKA is open, use the menu below instead.

## Try it in a few minutes

1. Start the preview runner. Leave the other graphics and RAM settings alone so you can compare the same scene.
2. Press **F10**, then **R**, then **↓** once. Check that **Dual GPU** shows **Test**. To change it, press **Enter**, choose a mode and confirm. The in-game change takes effect immediately.
3. Close F10 and press **F9** twice from hidden. Drive into a new part of town. Repeated trips can reuse cached files and give the sampler less work.
4. Compare the two bars. Shorter means less time. **GPU + copy** includes the trip to the helper and back. **Tests** counts timed comparisons across jobs. **GPU jobs** counts only results actually used in the game.
5. If you see a win, choose **Auto**. A mode change starts a fresh comparison. Repeat the drive and watch the frame-time graph and 1% lows. Switch to **Off** whenever you wish.

![F10 with the Dual GPU row selected immediately below RAM assist](art/f10-dual-gpu.png)

| With a comparison | With one eligible graphics card |
| --- | --- |
| ![F9 showing a slower example secondary GPU and the CPU retained](art/f9-dual-test.png) | ![F9 with one GPU detected and no transfer timings](art/f9-dual-single.png) |

These previews use sample data. In the left example, **54 µs** on the CPU beats **4.44 ms** on the helper. One millisecond is 1,000 microseconds. The game uses the CPU result and the GPU job count stays at zero.

[See the compact F9 example](art/f9-dual-compact.png) · [See the mascot’s four status expressions](art/visor-expressions.png)

## How Auto decides

- **Off** leaves the current streaming path alone. The two cards keep separate VRAM. This feature cannot pool memory, generate frames or make a second card draw half the screen.
- **Test** uses the CPU’s answer in play. An independent worker receives a copy of one eligible texture level and compares all visible bytes with the CPU reference. Unsupported layouts, small jobs, a busy queue or a single GPU keep ordinary streaming.
- **Auto** first checks the same output. The first dispatch warms the device. For each matching layout, upload size, format and row pitch, the helper must win at least **six of seven** timed pairs. Its middle time must be at least **15% faster**, its slowest time must be no worse than the CPU’s, and every sample must be under **4 ms**. Only qualifying jobs can use the helper.
- After approval, a **4 ms** spike or two consecutive jobs at least as slow as the CPU reference retires that class. A byte mismatch disables the helper for the session. The mode is saved, but the test results are always local to the current run.

The sampler is limited to one outstanding comparison, at least 150 ms between submissions and 64 job classes. Eligible visible payloads range from 64 KiB through 4 MiB. The driver can still stall, and extra copying and measuring cost time. A faster texture conversion is only useful if your own drive also feels better.

## Why it might stay idle

| F9 message | What it means |
| --- | --- |
| **One GPU** | No different supported local adapter was found. Software and remote adapters are excluded. |
| **GPU detile off** | The existing `LARP_GPU_DETILE=0` or `off` override disables GPU conversion. |
| **Waiting / Sampling** | Matching streamed textures have not appeared often enough. Menus, parked cars and cache hits may provide very little work. |
| **CPU retained** | The last completed comparison favored the normal path. |
| **GPU faster** | Test found a win. It continues to use CPU output. |
| **GPU active** | Auto has approved at least one class. Check **GPU jobs** for actual use. |
| **Mismatch / No helper** | The worker could not verify data or the device. Ordinary streaming continues. |

## For testers with two adapters

Run this from a Windows source checkout. The first command only probes adapters. The second requires two supported hardware devices and compares real dispatches against CPU bytes with both render assignments.

```powershell
cargo test --locked -p larp-gpu --lib -- dual_gpu::tests::live_adapter_probe --ignored --exact --nocapture
cargo test --locked -p larp-gpu --lib -- arc_compute::tests::real_secondary_matches_cpu_on_each_render_adapter --ignored --exact --nocapture
```

The starting point was Joe Martin’s [Joe Dash / larp-arc-offload](https://github.com/jthmz/larp-arc-offload/tree/9ab5f7363a70aa1d73db7fc6c84dda2f4e017442), based on LarpCity’s CPU texture code under GPL-3.0-or-later. In its [older RTX 4070 and Arc A380 test on PCIe Gen3 ×1](https://github.com/jthmz/larp-arc-offload/blob/main/benchmarks/rtx4070-a380-gen3x1.csv), the CPU won all 25 cases. Those results explain the conservative default. This port needs separate measurements on your current hardware.

[Launcher guide](desktop-updates.md) · [Understand RAM Assist](ram-assist-explained.md) · [All project credits](../README.md#credits)
