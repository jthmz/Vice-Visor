# Midnight Customs and Dream Garage

**Midnight Customs and Dream Garage are available from Vice Visor 0.4.0 onward.** These images come from the F10 renderer with simulated game replies. In a separate outdoor story test, Neon coast filled three bays and cleared them again. Parking still depends on nearby traffic and objects. Use the matching Windows runner and story plugin.

## Design a ride

![Midnight Customs showing Violet Hour](midnight/midnight.png)

1. Press **F10**, then **G**. On a [controller](vice-visor.md#controller-shortcuts), hold **Menu ☰** or **Options** until Vice Visor opens, then press **LT / L2**. Choose **Midnight Customs** and open one of 15 designs in 0.4.4, including Aisle 5 for the Boomazoom. To start from a different vehicle, highlight a model in **Spawn** and press **V** or **RT / R2**.
2. Try **Finish kits**. Use **Left / Right** to preview a new look. **Enter / A** accepts it into your draft. **Esc / B** puts the previous colors back. On motorcycles, kits and remixes keep the bike's fittings.
3. Choose **Remix this build** for a fresh color combination. Roll again with the arrows. The acceleration and headlight settings stay put.
4. Choose **Add to Garage** to keep a build in a regular slot. **Send to Dream Garage** saves an independent copy in the left, center or right display bay. These are separate saves. Editing one leaves the other alone.

![Biscayne Blue applied to an Itali RSX in the finish preview](midnight/midnight-kit.png)

The F10 drawings use vehicle silhouettes, paint samples and stylized reflections. The game decides which surfaces actually take paint and which parts fit. There are no imported body kits or decals. The S and A grades mean **Quick 5x** and **Sport 2x** acceleration. They describe the tune. Use **F9** in the driver's seat to see actual speed. [Compare acceleration settings](garage.md#how-to-check-your-acceleration-with-f9).

## Aisle 5 / NOS

**Regular Play 0.4.4** · Choose **F10 → Garage → Midnight Customs → Aisle 5 / NOS**. Look for the violet and gold Boomazoom with the blue bottle in the Garage illustration. On an existing Boomazoom, **Vehicle → Nitrous → NOS Burst 5x** selects the same road tune.

**Upcoming shortcuts** · Choose **F10 → Garage → Rocket scooter** for the same build. Press **Up** twice from the first Garage row, then review the spot and confirm **Ride now** or **Park only**. Already driving a stock Boomazoom? Choose **Vehicle → Add NOS** to replace its acceleration tune. **Vehicle → NOS options → Reset power 1x** clears the boost.

**Upcoming build** · Aisle 5 adds thrust from your measured speed with no fixed top speed. Watch F9 to see how much speed you gain on each run.

| To do this | Use the accelerator (RT on Xbox, R2 on PlayStation) |
| --- | --- |
| Build speed | Close F10, get rolling on a clear straight and hold full throttle. Slopes, turns and drag affect your speed. |
| Hit NOS | Let go, tap the gas, release and press again within 0.4 seconds. Hold at least 75% on that second press for up to three seconds. Easing below 75% or braking ends the burst. |
| Keep accelerating | Stay on the gas through the six-second recharge for ordinary drive assist. Once F9 shows **NOS READY**, release and repeat the tap to start another burst. |
| Slow down | Release the gas or brake. Select **Normal 1x** to switch the tune off. |

**Earlier Windows test.** The previous tune held **55.0 mph** on the gas alone. From a rolling start at **47.5 mph**, NOS reached **80.0 mph** and measured **79.8 mph** one second into recharge. Those figures describe the earlier tune. The updated assist still needs a measured run.

**F9** shows measured speed and a six-segment gauge that drains during boost and refills during recharge. The tune never drives for you. The scooter has no compatible shop kit, so the bottle is Garage artwork. Changing **Acceleration** to a different power setting replaces the entire scooter tune.

For a factory scooter, use **Spawn → Vehicles → Bicycles & scooters → Boomazoom scooter**. Press **V** or **RT / R2** on its row to build your own version.

**Upcoming rocket modes** · Jets start off. Sit on level ground and choose **F10 → Vehicle → [Road rockets](garage.md#boomazoom-road-rockets)** for Street or Grip, or **[Arm jets](garage.md#boomazoom-rocket-flight)** for flight. Either choice pauses NOS. Close F10, release the gas and press past 65% for thrust. Both modes can keep adding forward speed. Regular Play 0.4.4 supports road boost only.

**After a bump or crash**, let the wheels settle. If you’re still seated, held gas can restart thrust. Step off and the pods stay on that scooter with thrust off. Remount, release the gas fully and press again. To remove the pods and restore NOS, land and choose **Road rockets → Off / resume tune** or **Rocket flight → Off / Cut jets** from Vehicle.

## Build a supermoto pair

In **Midnight Customs**, try **Manchez / Supermoto** in navy and gold or **Sanchez / Supermoto** in blue and silver. Both use raised front guards, handguards, dropped mirrors and custom seats. The Manchez adds custom bars and Streamlines graphics. The Sanchez has padded bars and its Signature graphic.

Road rubber is part of the look. For a real-world reference, [Suzuki’s DR-Z4SM](https://suzukicycles.com/SuperMoto/2026/DR-Z4SM) has 17-inch wheels and sport tires. Since 0.4.1, both presets start at **Sport 2×** and request **Street tires (test)**. The game keeps the original wheel dimensions and positions. Existing saves keep their settings.

The [Movie bikes](garage.md#movie-cars-and-night-rides) menu adds the same setup to **Manchez / Night Shift**, **Sanchez / Dust Devil** and **Enduro / Sun Chaser**. The Enduro uses its own custom mudguards and handlebars.

**Street tires (test)** is just below **Body kit**. Switch it on for the next spawn. It returns the rims to Factory. Choosing custom rims disables the tire request. Turn the switch off and spawn again for stock tires.

The Manchez lists a tire and tread shared with the Carbon RS. The Sanchez and Enduro catalogs lack that pair. Vice Visor checks the original parts and their slots, then checks again after the game has had time to fit the pair. If the game reports only a partial change, the plugin tries to restore the affected parts. Search for **Vice Visor / street tires** in `ViceHook.log` for the result. Check both wheels from the side and behind in daylight. A listed part alone cannot confirm visible tread or a change in grip.

To start from stock, highlight a dirt bike in **Spawn → Vehicles → Motorcycles**, press **V** and switch **Body kit** to **Supermoto**. Choose the tires separately. For a gentler launch into cruising speed, try [Smooth acceleration](garage.md#when-a-bike-sounds-stuck-in-gear).

## Park the lineup

![Dream Garage with all three bays parked in the simulated session](midnight/dream-live.png)

**F10 → G → Dream Garage** opens a three-bay plan. Pick a bay for an individual change, or use **Choose lineup** to replace all three together. Review before you confirm.

If the game declines a street tire request, Dream Garage can still fill the other bays. F10 shows a warning when the lineup finishes. Other placement and part failures still pause the lineup.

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
