# Vice Visor development board

Check [signed Windows releases](https://github.com/jthmz/Vice-Visor/releases/latest) for regular Play. Checked items below describe work completed in the named build or test. The [street test](https://jthmz.github.io/Vice-Visor/street-test/) shows development footage.

## Vice Life

- [x] **Vice Visor 0.4.1** adds guided home tours and return directions to regular **F10 → Life**. [Dedicated Vice Life](vice-life.md) adds separate saves, Side gigs, live job progress and Starter address. The [3D wardrobe](vice-life-wardrobe.md) requires a separate editor.
- [x] [Walk back through the front door](https://jthmz.github.io/Vice-Visor/street-test/#door). Two jobs took Luca from $450 to $1,250. Buying Sunset Courts saved a $50 balance and an address in an existing shared lobby. The purchase and return used separate game-save copies with the same Life wallet.
- [x] [Nova's first home](https://jthmz.github.io/Vice-Visor/street-test/#nova). In one session on a fresh Life profile we chose a violet portrait, earned $800, cancelled a free tour, bought the address and followed the guide home. A free meal raised Food from 62 to 100. The clip shows the doorway walks.
- [x] After a normal shutdown and a rebuild, we walked Nova from the park back into Vice City Heights Apartments. **At your entrance** changed to **Welcome home**. The Life profile matched byte for byte with two jobs, $50 and both saved locations.
- [ ] Try a locked door. Private interiors, furnishing and household stories remain open.
- [x] Added [waterfront bridge directions and swimming checks](https://github.com/jthmz/Vice-Visor/commit/fbbd03e657592c85908aa1721679dba6f3ae546f) after **READY** appeared in the water. The original payout was collected on the dock.
- [x] Repeated Foot courier on the new build. At 100 m we tried to collect while swimming. The shift stayed active at $450. Back on foot we collected once and saved $770.
- [x] Walked the Rivo Bridge route from the eastern waterfront. The guide showed both road hints, the westbound crossing, the 150 m and 50 m exit notices, then a northwest bearing. We waited for the drawbridge to lower. Walking away from the path briefly showed the ordinary compass.
- [ ] Check first-load faces, missing pieces, undo, saved looks and random outfits for both leads. Verify controller input stays in the editor near parked vehicles. Finish hair, nails and wardrobe previews with cleared image rights.

## Electric garage

- [x] [Watch the Light Bee X and Ultra Bee](https://jthmz.github.io/Vice-Visor/street-test/#bees) in the private [Windows fitting bay](e-moto.md). Each has its own fit, wheels, paint, sound and name card. The [public Garage presets](https://github.com/jthmz/Vice-Visor-EMoto) use stock bikes. The Surron models require separate licenses.
- [x] [Download the Volta 72 model (GLB)](https://github.com/jthmz/Vice-Visor-EMoto/blob/main/tools/electric/volta-72.glb?raw=true) or [watch the first fit and burnout](https://jthmz.github.io/Vice-Visor/street-test/#volta). Open the model in Blender. To ride it, [make a pack](https://github.com/jthmz/Vice-Visor-EMoto/blob/main/tools/electric/README.md#make-an-optional-bike-pack) for a compatible Windows lab with its own Volta slot.
- [x] [Separate rolling runs](https://jthmz.github.io/Vice-Visor/street-test/#bikes) showed 101.5 mph on the Ultra Bee and 88.0 mph on the Light Bee X, with rider and road contact confirmed. The builds and tunes differed. F9 timed a later Ultra Bee start at 2.02 seconds to 60 mph.
- [ ] Repeat both starts and rolling runs with matched settings and route. Check F9 against the logs. The recorded peaks don't establish top speeds.
- [x] [Two low-speed S-turns](https://jthmz.github.io/Vice-Visor/art/bee-steering.html) in build 708452e. Both bikes reversed direction under full left and right stick input. All 24 moving readings showed road contact and a ground plane. Parked contact before mounting is a separate check.
- [ ] Recheck the stock bike flashing through after traffic passes and the brief rider offset at speed. Verify tire contact, steering lock, rear wheel spin, shadows on slopes and stock appearance after dismount.
- [x] Reduced rear travel under the Volta rider and stabilized the handlebars. [Compare the updated fit](https://jthmz.github.io/Vice-Visor/street-test/#fit) to the [first spin](https://jthmz.github.io/Vice-Visor/street-test/#volta).
- [ ] Check hands, footrests, saddle and suspension for both leads, each rim size and both paint options during a ride.
- [ ] Test **[Electric + street](e-moto.md#motor-sound)** on both measured bikes in the private lab. Check the stock motor, horn, dialogue and passing traffic together. **Whine only** mutes the rest of the game.
- [ ] Repeat the [FAN-E 72V cruise](https://jthmz.github.io/Vice-Visor/street-test/#fan-e) with the wider deck through a turn and over a curb. The 67.4 mph clip shows the narrow deck.

## After midnight

- [x] We reviewed Leonida Menu’s version notes and player-facing labels. Vice Visor covers selected travel, garage and wardrobe features on Windows. Full parity and a dedicated cemetery menu in Leonida remain unverified.
- [x] **Vice Visor 0.4.1** · [F10 → World → Night cases](night-cases.md) has four original investigations. Follow six clues in **Missing in Grayson**, mark sightings for this session, preview an hour or open travel. Each case has three personal endings. Editing an observation reopens the case. Community leads can't guarantee encounters or award collectibles.
- [x] Opened the Grayson clues on the controller, marked one and returned from travel without jumping. All four cases accepted their clock and weather settings in a Windows test. Cleared the weather override afterwards.
- [ ] Check all four cases at the reported places. Record any differences between the reports and a live encounter.
- [ ] Recheck [on-foot Teleport](spawn.md#teleport) with manual and automatic markers, eight queued stops, Return and blocked landings. Vehicles stay behind. Automatic story-objective detection still lacks a verified source.

## Garage and wildlife

- [ ] Recheck repeated spawns in crowded places, vehicle spacing, alarms, tracker behavior, movie paint and street tires. Compare [Garage](garage.md) part summaries with fitted parts and F9 readings.
- [ ] Check every [wildlife spawn](animal-storm.md) on screen, including the polar bear and mixed groups. Verify Photo Mode captures the same custom bike seen in play.

## Delivery

- [x] Restored **Update source** downloads for dashboard 1.2.2. In 1.2.3, **Check VODKA** compares the installed engine with the [upstream release](desktop-updates.md#is-my-vodka-version-current). The installed downloader unpacked 1,425 files from [the corrected snapshot](https://github.com/jthmz/Vice-Visor/commit/e63f88b46d9eafc08a2d01ace7497250fcee9893) with no website films. [CI checks source archive limits and notices](https://github.com/jthmz/Vice-Visor/actions/workflows/source-archive.yml).
- [ ] Repeat [first-time setup](install.md), the guided tour, runtime repair and the optional NVIDIA profile. Check VODKA version discovery and source builds separately from [signed game and dashboard updates](desktop-updates.md). Verify rollback and preserve player graphics choices.
- [ ] Benchmark [dual-GPU mode](dual-gpu.md) on two cards. Retest DualSense buttons, lights and sound on Windows hardware. A native PS5 build and cross-platform saves remain unavailable.
- [ ] Verify the [Lucia / Mandy switch](mods-manager.md#switch-between-lucia-and-mandy) in the 1.2.4 launcher preview. Test first setup, a save in each story, switching back after an update and returning to Lucia if Mandy’s copy is damaged.
- [ ] Exercise [standalone Mandy removal](mods-manager.md#updates-repair-and-removal) and the LarpCity path with isolated saves.
- [ ] Refresh [player footage and vertical cuts](demo-shoot.md) with clean rides. Label Blender renders and measured game footage separately. Keep the Lovable player site and the public project links in sync.
