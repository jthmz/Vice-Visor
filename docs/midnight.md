# Midnight Customs and Dream Garage

**Local development preview for offline story play.** These images come from the F10 renderer with simulated game replies. In a separate outdoor story test, Neon coast filled three bays and cleared them again. Parking still depends on nearby traffic and objects. Use the matching Windows runner and story plugin.

## Design a ride

![Midnight Customs showing Violet Hour](midnight/midnight.png)

1. Press **F10**, then **G**. On a [controller](vice-visor.md#controller-shortcuts), hold **Menu ☰** or **Options** until Vice Visor opens, then press **LT / L2**. Choose **Midnight Customs** and open one of 14 designs. To start from a different vehicle, highlight a model in **Spawn** and press **V** or **RT / R2**.
2. Try **Finish kits**. Use **Left / Right** to preview a new look. **Enter / A** accepts it into your draft. **Esc / B** puts the previous colors back. On motorcycles, kits and remixes keep the bike's fittings.
3. Choose **Remix this build** for a fresh color combination. Roll again with the arrows. The acceleration and headlight settings stay put.
4. Choose **Add to Garage** to keep a build in a regular slot. **Send to Dream Garage** saves an independent copy in the left, center or right display bay. These are separate saves. Editing one leaves the other alone.

![Biscayne Blue applied to an Itali RSX in the finish preview](midnight/midnight-kit.png)

The F10 drawings use vehicle silhouettes, paint samples and stylized reflections. The game decides which surfaces actually take paint and which parts fit. There are no imported body kits or decals. The S and A grades mean **Quick 5x** and **Sport 2x** acceleration. They describe the tune. Use **F9** in the driver's seat to see actual speed. [Compare acceleration settings](garage.md#how-to-check-your-acceleration-with-f9).

## Build a supermoto pair

At the bottom of **Midnight Customs**, try **Manchez / Supermoto** in navy and gold or **Sanchez / Supermoto** in blue and silver. Both use raised front guards, handguards, dropped mirrors and custom seats. The Manchez adds custom bars and Streamlines graphics. The Sanchez has padded bars and its Signature graphic. These are styling packages with 5× acceleration. Both keep the original tires and wheel positions.

To start from stock, highlight either dirt bike in **Spawn → Vehicles → Motorcycles**, press **V** and switch **Body kit** to **Supermoto**. This lets you keep the standard power setting and pick your own colors.

## Park the lineup

![Dream Garage with all three bays parked in the simulated session](midnight/dream-live.png)

**F10 → G → Dream Garage** opens a three-bay plan. Pick a bay for an individual change, or use **Choose lineup** to replace all three together. Review before you confirm.

| Lineup | Left | Center | Right |
| --- | --- | --- | --- |
| Neon coast | Violet Hour | Fire Escape | Blue Note |
| Ocean Drive | Radio Crush | Cafe Racer | Palm Reader |
| Burnout club | Night Ferry | Sun King | High Voltage |
| The night shift | Pink Noise | Ice Machine | Biscayne Blue |
| Supermoto club | Manchez / Supermoto | Blue Note | Sanchez / Supermoto |

- On foot, face a flat, empty lot at least 16 m wide. Check for walls, traffic and obstacles. **Open showroom** places the line 8 m ahead of you, with 6.25 m between centers. There's no loading screen or separate interior.
- Confirm once more and stay still. The plugin parks one ride at a time. If the game declines a step, the sequence stops. Inspect the lot, then reopen to fill the empty bays.
- Walk around your display. To keep a car out, drive it more than 4 m from its spot and wait for that bay to show empty. Sitting in a car and getting out in the same spot leaves it on display.
- **Clear display** targets empty, stationary display vehicles. If removal takes a few frames, Vice Visor checks the lineup again after a tenth of a second. Occupied or protected cars may stay. Check the lot and try again if needed. Clear the display before changing a parked lineup or reloading the plugin. Once reloaded, the plugin loses the old display handles.
- Back up `ram-assist/dream-garage.txt` alongside `ram-assist/garage.txt` with the game closed. The first file remembers three designs, not their location. If the file looks damaged or another program changed it, the menu refuses to overwrite it.

## Shoot a scene

**F10 → World** has three shortcuts. Each one shows a plan first. **Esc / B** backs out. Confirmed steps run in order, so earlier changes can remain if a later step fails.

| Pick | What happens |
| --- | --- |
| Vice Director | Six hour and weather combinations. Try Golden causeway at 18:00 or Milk glass for fog at 06:00. You operate the camera. Use Weather → Automatic to clear the override. |
| Wildcard | Roll a scene with a matching Midnight Customs vehicle. Browse the other options before confirming. Changes the hour and weather first, then places one vehicle 8 m ahead. Stand on foot. |
| World Builder | Choose Beach break, Last flight or Closing time, or pin three props in Spawn using F / Y. The first three pinned props become your set. Leave 5 m open left, ahead and right. Stand still until all three arrive. Normal props have no undo action. |

For a different kind of shoot, [put a flamingo in the frame](animal-storm.md). Choose **Bird parade**, four animals and open ground.

## Two tools for the second screen

[**Vice Radio**](vice-radio.md) plays the music you choose from disk in a local browser tab. [**Session replay**](recorder.md) follows RAM, GPU load, power and temperature through a recorded session. It starts with a labeled example. Recording real data is a separate, opt-in step.
