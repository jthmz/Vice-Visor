# When will another 100 GiB help?

**VODKA RAM Assist · Joe Martin** · [Project](../README.md) · [Offline Lab](../tools/ram-assist-lab.html)

A cache earns its space when the game asks for the same data again, the cache still has it, and skipping the original work helps a frame finish sooner. Each of those conditions can fail independently. This is how to tell which one failed.

## What ships in this fork

| Stage | Work on a miss | Work remaining on a hit |
| --- | --- | --- |
| Read-only file request | Find and read the requested bytes. Windows may already have them. | Match file generation, offset, sizes and decoding options. |
| Decode | Produce the requested plain, zlib or BCPack result. | Copy the retained result into the destination. |
| GPU use | Place, transfer and consume resources as needed. | The same GPU work can still be necessary. |

See the [file cache implementation](../crates/larp-hle/src/modules/dstorage/asset_cache.rs), [request path](../crates/larp-hle/src/modules/dstorage.rs) and [memory policy](../crates/larp-gpu/src/cardmem.rs). The file cache keeps results within a session. File identities change on reopen. Two visually identical views can produce different requests.

**A capacity example.** Suppose a route touches 20 GiB of eligible, equally sized blocks in order, then repeats in the same order. A 13 GiB file cache cannot hold the whole loop. Early reads on lap two can evict the later blocks before the game reaches them. A 29 GiB cache could hold this set if distribution and headroom permit. A 125 GiB cache adds little to that particular loop. This is a thought experiment. Real requests are uneven, the cache has 64 independent groups, and the game may retain some assets itself.

## Engineering precedents and limits

### The operating system already does part of the job

[Windows file caching](https://learn.microsoft.com/en-us/windows/win32/fileio/file-caching) can satisfy repeated buffered reads from system memory. Treat each reported MiB of reuse as **payload copied from RAM Assist**. A hit cannot tell us how many bytes the SSD would have read. For compressed requests, skipping repeated decode work is another possible benefit. For cheap plain reads, extra lookup, copying and retention can cost more than they save.

[Windows memory status](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/ns-sysinfoapi-memorystatusex) gives separate estimates for available physical memory and the amount the process can still commit. The file cache watches both. Its 16 GiB start and 12 GiB backoff levels are conservative project choices. They cannot guarantee memory availability between samples. File payload, allocator overhead, in-flight reads, the game and other applications all compete for memory.

### Engines keep more than one kind of cache

[Unity’s virtual texturing system](https://docs.unity3d.com/es/2021.1/Manual/svt-cache-management.html) stores groups of tiles on the CPU side and uses separate GPU caches. [Unreal Engine’s virtual texture pools](https://dev.epicgames.com/documentation/en-us/unreal-engine/virtual-texture-memory-pools-in-unreal-engine) expose residency and the consequences of cycling through too many pages. Both illustrate why capacity and reuse need separate measurements. VODKA sees requests at the file layer. It has no reliable way here to identify visible tiles, texture formats or what the camera will need next.

[IBM’s ARC research](https://www.usenix.org/legacy/event/fast03/tech/megiddo.html) explores the tradeoff between recently accessed and frequently reused items. This implementation uses second-chance eviction with a bounded sample of evicted identities for advice. It does not implement ARC. A repeat miss is evidence of a possible capacity issue. The sample can miss events, and resizing can change which entries survive.

### Guard tests a different hypothesis

Windows reports a changing process budget and current usage through [DXGI](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/ns-dxgi1_4-dxgi_query_video_memory_info). [Microsoft’s residency guidance](https://learn.microsoft.com/en-us/windows/win32/direct3d12/residency) explains why other applications and focus changes can alter that budget. Compare each usage observation to its own budget. Dividing the two independent maxima can hide a brief period of pressure.

[AMD’s D3D12 upload analysis](https://gpuopen.com/learn/using-d3d12-heap-type-gpu-upload/) explains the cost of transfers between system and local graphics memory. Guard moves the decision point for eligible new copies. A 2 GiB reserve shown in the report is a policy margin. It says nothing about the number of bytes actually moved or saved. Test Guard on its own after testing the plain cache.

## A comparison other players can repeat

1. **Choose one question.** Compare Off with plain 16 GiB first. To isolate the extra file cache from the expanded base pools, compare Cache with plain 16 GiB. To test Guard, compare the same size with and without Guard.
2. **Record conditions.** Keep the same build, GPU driver, save, route, direction, camera, resolution, upscaler, frame generation, frame cap and foreground state. Record unusual traffic, pauses or weather changes. Preload shaders consistently.
3. **Pair the runs.** Start a fresh game process per run. Drive one warm-up lap and one measured lap. Save the log before restarting. Repeat at least three pairs as a starting point. Randomize which preset goes first within each pair. Windows may still have warm files after a restart. This adapts the [NIST guidance on blocking](https://www.itl.nist.gov/div898/handbook/pri/section3/pri332.htm) to keep comparisons close in time and reduce order effects.
4. **Measure the same stretch.** In the Lab, choose matching time ranges and check the window counts. If the laps start at different offsets, trim copies of the logs to the relevant period or align the exported timing rows externally. The 500-draw filter is a heuristic. It can reject legitimate gameplay and include menus.
5. **Report every pair.** Write down B minus A in milliseconds for window P99, the longest interval, file occupancy, hit rate and GPU budget use. Compare the direction and size of the differences to the variation between repeat runs. Repeat with a second route before recommending a preset. Report mixed results as mixed.

| Pair | Order | Measured stretch | A / B windows | A / B window P99 | B − A | A / B file hit rate | A / B peak budget use | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | | | | | | | | |
| 2 | | | | | | | | |
| 3 | | | | | | | | |

A split inside one log helps explore a setting change. The Lab removes the first timing window after each transition because it can include frames from both sides. Both periods still share cache history. A split cannot establish a causal effect.

## Reading the numbers

- **Window P99** is the median of the 99th percentiles printed by VODKA for the selected windows. Each window has equal weight. A short hitch may disappear from this statistic. Check the longest interval and inspect individual windows.
- **File hit rate** uses the change in hits divided by the change in eligible requests between the first and last retained counter samples. The first and last partial intervals are outside that measurement. No requests, missing reports or a detected reset produce a dash. Memory and archive statistics cover the time span including gaps where the draw filter excluded timing windows.
- **Peak occupancy** is the highest sampled ratio of retained payload to the active ceiling. The ceiling can shrink when host memory is tight. A peak near 100% on its own cannot justify a larger preset.
- **Application timing** can differ from what reaches the screen. For frame-level percentiles, collect individual intervals and distinguish generated frames from rendered ones using [Intel PresentMon’s metrics](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md). Preserve the capture settings alongside the results.
- **Causality** requires a trace. Use [PIX Win32 file I/O timings](https://learn.microsoft.com/en-us/windows/pix/timing-captures/win32-fileio) to inspect offsets, durations and overlapping work. VODKA implements its own storage compatibility path with file reads. [Native DirectStorage timings](https://learn.microsoft.com/en-us/windows/pix/timing-captures/directstorage) describe queues, submission and completion when native events actually exist. A miss and a slow frame in F9 can coincide even when the read completed off the critical path.

## What would change the design?

| Repeated observation | Next experiment |
| --- | --- |
| High reuse, flat frame times | Compare CPU decode time, GPU busy time and queued work. Keep the smaller preset if the gain is within run-to-run variation. |
| Many plain hits, slower frames | Split plain and compressed request accounting, then compare a decode-only policy. |
| Full cache, repeat misses, spare host memory | Move up one step. Check whether the same route now has fewer repeat misses and lower tail times. |
| Full cache, almost no repeats | Test an admission policy that waits for a second request before retaining large blocks. |
| Budget pressure and slow frames coincide | Test Guard separately. Compare frame times and budget use at identical visual settings. |
| Different results by route | Keep the setting optional. Publish both routes and all pairs. |

The new experiments in this table are proposals. The current implementation does not automatically tune presets or predict where a player will drive.

## Reproduction and privacy

Run the [focused checks](../scripts/check-ram-assist.ps1) before sharing changes. The optional 4 GiB stress run checks cache behavior with synthetic data. It does not validate a full 128 GiB fill, correct rendering on every GPU or an FPS improvement.

Use the offline comparison tool on your own computer. Its CSV contains relative seconds, labels and timing statistics. Review it before publishing. Raw game logs can contain file paths and hardware details. Keep them, captures, saves and game content out of public issues.
