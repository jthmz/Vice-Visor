# Smart cache for repeat drives

**Smart** is an experimental choice under **F10 → R → RAM assist**. It uses the same changing memory budget as [Auto](ram-assist-explained.md#how-auto-chooses-a-limit) and leaves Guard off. Your existing setting stays selected until you choose a different one.

Imagine driving through a neighborhood, taking a long stretch of highway, then returning to the same neighborhood. If the cache fills up, highway scenery can push out blocks you need on the return trip. Smart tries to keep more of that neighborhood in RAM.

## How it decides what to keep

As long as there is room, Smart accepts the same completed reads as Auto. When a block would displace something else, Smart usually remembers just the block’s identity. If that block comes up again while its identity is still remembered, it gets a chance to replace older data. One out of every eight unfamiliar blocks also gets that chance so the cache can adapt to a new area.

The game still receives each requested block. Smart issues no additional file reads. It changes which completed results are retained for later. The GPU’s physical memory stays the same.

## What the test showed

The [Rust test](../crates/larp-hle/src/modules/dstorage/asset_cache.rs) repeatedly requests 20 different 4 KiB blocks from one cache lane. The first lap starts empty. These are second-lap cache hits out of 20 requests.

| Test | Auto | Smart |
| --- | ---: | ---: |
| Repeat in the same order, room for 13 blocks | 0 | 13 |
| Turn back and read in reverse, room for 13 | 13 | 6 |
| Repeat in the same order, room for all 20 | 20 | 20 |

On the forward loop, Smart had 12 hits on the third lap and 5 on the fourth. It changes which blocks it retains as the drive continues. Auto came out ahead on the U-turn because it already held the most recent stretch of road.

These synthetic counts cannot predict your FPS. Real drives mix block sizes and access patterns across 64 lanes. For a fair comparison, start a fresh session with each preset and repeat the same drive. Press **F9 twice** from hidden to check frame times and cache misses. If your cache has plenty of room or you often double back, Auto is a good starting point.

## Memory and privacy

The history holds at most 512 identities in each of 64 lanes. Entries describe a file opening, byte range, sizes and decoding options. No paths or file handles are saved. The history stays in memory, resets when the preset changes and clears on lanes trimmed under memory pressure. Reopening a file gives it a new identity. A history collision can forget a prediction but cannot substitute another block’s bytes.
