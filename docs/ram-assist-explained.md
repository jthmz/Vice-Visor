# GTA 6 RAM Assist guide for VODKA players

Vice Visor can cache repeated file reads in spare system RAM while you play Grand Theft Auto VI offline. Press **F10 → R** to choose a cache mode and **F9** to see how much memory the game is actually using. You need the [Vice Visor runner](../README.md#build-this-fork). The story plugin is optional.

**Joe Martin · Vice Visor** · [Back to the project](../README.md) · [Interactive example](../tools/second-lap.html) · [Measure a run](../tools/ram-assist-lab.html)

## Can I turn spare RAM into more VRAM?

No. Your graphics card keeps the same physical memory. Spare RAM can help the game spend less time finding and preparing the same data on repeated visits. Whether that changes your frame times depends on what was slowing the game down.

**Choose [Auto](#how-auto-chooses-a-limit)** if other apps need memory while you play. For a repeatable comparison, try the fixed **16 GiB** preset. Keep your usual graphics settings. Take a familiar route, turn around and come back. Then try a loop in the same direction. Those two trips can give very different answers about the same amount of memory.

## Follow one hotel sign through the computer

You turn a corner and there's a hotel with a red sign. To draw it, the game may need pieces of a texture, the sign's shape and other information. We’ll follow one piece. A file request doesn't tell RAM Assist that the piece happens to belong to a hotel.

1. **Storage is where the game lives.** Your SSD keeps files after the PC shuts down. The game asks for specific bytes. Windows might already have some of them in memory. Otherwise they may need to come from storage.
2. **The CPU prepares the piece.** Some files are packed to take up less space. They need unpacking before use. Think of opening a compressed folder. Some pieces arrive ready to use.
3. **System RAM can hold a spare copy.** RAM Assist can save the finished result of an eligible request. A cache is simply a collection of things kept nearby because they might be needed again.
4. **The graphics card draws the scene.** VRAM is the graphics card's own high-speed working memory. Data the card needs still has to be accessible to it. Keeping a copy in system RAM doesn't make the card faster at lighting, reflections or drawing pixels.
5. **You come back.** If the game still has the sign, it may never ask RAM Assist for anything. If it asks for the same piece and RAM Assist still has it, that's a **hit**. If the piece is missing, that's a **miss**. The game uses its usual read path and can store the result for later.

An identical view can produce different requests. Opening the file again, asking for a slightly different range or using different decoding options can all prevent a match. Being strict here helps avoid returning the wrong bytes.

## Why a full cache can give you zero hits

Imagine a shelf with room for three folders. You need A, B, C, D and E in that order. After the first trip, the shelf holds C, D and E.

| Return trip | What happens | Hits |
| --- | --- | ---: |
| E → D → C → B → A | The first three folders are waiting for you. | 3 of 5 |
| A → B → C → D → E | A displaces C. B displaces D. Getting C back displaces E. The shelf stays one step behind you. | 0 of 5 |

The amount of memory didn't change. The **order** did. This is why comparing only how many gigabytes the cache uses can be misleading.

Try it in [The second lap](../tools/second-lap.html). Download the raw HTML file, open it locally and leave the route at 20 GiB. Change **Same loop twice** to **Turn around and retrace**. With the 16 GiB preset, the model moves from 0 to 13 hits in 20 steps. The example assumes evenly sized pieces and a perfect distribution. Your game can behave differently.

## What the settings mean

A GiB is 1,024 MiB. The memory menu uses those units consistently. A preset is a spending limit. Picking 128 GiB does not immediately spend 128 GiB.

| F10 choice | What it does | When to try it |
| --- | --- | --- |
| Off or default | Use the original VODKA behavior. | Start here for a baseline or return here if the game feels worse. |
| Cache | Expand two existing areas. One holds up to 2 GiB of unpacked zlib data. The other keeps up to 1 GiB of reusable working space. | Find out what those two changes alone can do. |
| Auto | Adjust the extra file limit between 0 and 125 GiB while the game runs. | Other apps come and go, or you want to avoid picking a fixed size. |
| 16 GiB | Keep the two areas above and add up to 13 GiB of file results. | First test for a machine with lots of spare RAM. |
| 32 GiB | Up to 29 GiB of file results. | The smaller cache fills and the game asks for things it recently had to throw out. |
| 64 GiB | Up to 61 GiB of file results. | Long sessions that show repeated demand beyond 29 GiB. |
| 128 GiB | Up to 125 GiB of file results. | High-memory workstations where a smaller size has already shown a limitation. |

The game, Windows and other programs still need their own memory. The file cache starts when Windows reports enough free physical memory and enough room to promise memory to applications. That second measure is called **commit headroom**. Both must reach 16 GiB to start. If either falls below 12 GiB, the cache backs off. A gap between those thresholds helps avoid repeated on/off switching.

### How Auto chooses a limit

Open the [interactive example](../tools/auto-budget.html) locally to try different amounts of RAM without allocating them.

Press **F10**, then **R**. Press **Enter**, use the arrow keys to choose **auto**, then press **Enter** again. The setting is saved immediately. You can return to the same menu to pick a fixed limit or turn it off. The gauge shows the active limit while you browse choices. It updates after you confirm.

Picture a 128 GiB machine running a game and several other apps. Assume Windows reports 96 GiB available and at least as much commit headroom.

1. **Keep room for other work.** Auto sets aside a quarter of physical RAM in its calculation, with a minimum of 12 GiB. Here that leaves 96 − 32 = 64 GiB.
2. **Offer half the remaining space to the file cache.** That gives a 32 GiB file limit. Nothing fills it until the game actually reads eligible files.
3. **Avoid counting the same memory twice.** After the cache fills, Windows might report 64 GiB available. Auto adds the 32 GiB already held back into its calculation, so it still sees 96 GiB to work with.
4. **Respond to another app.** If a video editor now uses 24 GiB more, availability drops to 40 GiB. The new target is (40 + 32 − 32) ÷ 2 = **20 GiB**. Cleanup can free about 12 GiB of cached data. Readers already using an entry can finish first. When the editor closes, the limit can grow again.

The background worker uses the smaller of available physical RAM and Windows commit headroom. It checks roughly four times a second, caps the estimate at physical RAM, rounds the file limit down to whole GiB and stops at 125 GiB. A one-step increase needs an extra 256 MiB of margin so a small fluctuation won't keep changing the limit. A failed reading or less than 12 GiB of headroom stops new file retention. Cleanup takes time, so usage may briefly exceed the limit.

This is a budget for retained file data. Windows can still page memory, and the game, cache metadata, in-flight reads and base pools have their own costs. A higher limit only helps if a later request can use something the smaller cache would have discarded.

### Is Guard better?

Guard changes a different decision. When the graphics card's memory budget is getting crowded, some new copies can stay in ordinary RAM earlier. The connection between the graphics card and regular RAM can be slower than the card’s own memory. Try Guard separately so that you know which setting made the difference.

If you see a reserve of 2,048 MiB, that is a margin used to make a decision. It does **not** mean the game freed 2 GiB. Existing graphics resources stay where they are until the game releases them.

## How to read the F9 memory overlay

From a hidden overlay, press **F9** for the compact view, **F9 again** for diagnostics and **F9 a third time** to hide it. Use **F10 → R** to change the mode. You can also find it under Performance.

![F9 with illustrative readings for a 512 GiB machine](visor-memory.png)

- **File cache** measures payload held now against the effective file limit. The two base pools are separate. Off and cache-only modes have no extra file budget.
- **Session hits** counts the share of eligible lookups that found a saved result. **Files reused** adds up completed copies. Both totals continue across preset changes until exit. The full display's **Base reused** measures decoded zlib bytes returned by the regular cache, which can also work with RAM Assist off.
- **Reuse rate** shows file data served in MiB per second. The chart holds up to 120 samples, about 30 seconds at normal refresh. It rescales to the highest recent rate and starts fresh after a preset change or hiding the display. A dash means there is no measurement yet.
- **PC RAM** covers the whole system. **Game private RAM** is the game process's private memory currently in physical RAM. Its resident cache pages are included. If Windows can only report memory promised to the process, the label changes to **Game commit**.
- **VRAM budget** compares current graphics memory use with the budget Windows assigned to the game. That budget can change. It can be smaller than the amount printed on the graphics card's box.

### Why does the file cache say Off or Waiting for RAM?

**Off** is expected with the default, off, cache and cache + guard settings. To retain file results, choose **auto** or a 16–128 GiB preset with **F10 → R** and press **Enter** to save.

**Waiting for RAM** means the file cache currently has no usable budget. Even a high-memory PC can run low on Windows commit headroom. Auto can also leave the remaining space for other apps. The limit is checked again in the background.

**The meter is full but the graph is flat.** The meter counts bytes kept. The graph counts bytes served each second. Stop somewhere and the game may ask for nothing new. Drive back through the same streets and check the graph again. For a useful comparison, [check frame times on two drives](vice-visor.md#compare-two-drives).

### What do the counters mean?

Here’s a fictional example of the F10 status line and full F9 diagnostics.

| What you see | How to read it |
| --- | --- |
| Files 8192/13312 MiB | About 8 GiB of 13 GiB is occupied. There’s room to grow. |
| 35% hits | About 35 of every 100 eligible requests were served by this file cache. This says nothing about the other parts of the frame. |
| 6120 MiB reused | The amount served from the file cache during this run. Reusing the same 1 MiB piece ten times adds 10 MiB. |
| Spikes with misses 2 of 5 | Two of the five unusually slow frames also had a miss. A miss can finish later, and something else can cause a hitch. |
| Try 32 GiB | The advisor saw signs that recently discarded data was wanted again. Treat this as an invitation to compare two sizes. |

**Frame time** is how long a frame takes. Lower is usually better. Evenly spaced frames every 16.7 milliseconds work out to about 60 per second. A single 100 ms gap can feel like a freeze even with a healthy average.

**P99** describes the slow end. Sort 100 frame times from fastest to slowest. Look near the 99th one. The Lab receives summaries of small groups of frames and shows the middle P99 across those groups. The longest interval is useful for spotting an isolated hitch that this middle value can hide.

**Frame generation** can add pictures between the game's own frames. The log measures the game's present intervals. A monitor’s displayed frame rate can be different. Keep frame generation the same in both runs.

## A test you can do after dinner

1. Pick a route you can repeat in about two minutes. Start from the same save and leave the resolution and graphics settings alone.
2. Select **Cache**. Restart VODKA, drive the route twice and keep the log before the next launch. The first lap gives the cache a chance to fill.
3. Repeat with **16 GiB**. This isolates the added file space because both choices already have the two expanded areas.
4. Open [RAM Assist Lab](../tools/ram-assist-lab.html) locally. Put the two logs in A and B. Compare the same stretch on lap two. A negative change in milliseconds means B was quicker for that measure. A dash means there wasn't enough information.
5. Repeat the pair in the opposite order. A background download, traffic change or warm Windows file cache can affect one run. If the results keep disagreeing, say so.

If everything feels the same, keep the smaller setting. If hits are frequent but the game still stutters, the next question is what the slow frames are waiting for. If nearly every request is new, extra space alone has little to reuse. For deeper testing, see the [research notes and comparison worksheet](ram-assist-research.md).
