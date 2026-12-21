# Vice Visor development board

## Build status · December 16, 2026

| Area | Where it stands | What you can check |
| --- | --- | --- |
| Windows | [Vice Visor 0.4.4](https://github.com/jthmz/Vice-Visor/releases/latest) and dashboard 1.2.6 | Regular Play uses VODKA 0.7.6. [Studio](desktop-updates.md#studio-updates) stays on its own 0.7.3 build. |
| VODKA engine | **Tested in game** · [0.7.6](https://github.com/skuza-oss/vodka/releases/tag/v0.7.6) | On [ba533a4](https://github.com/jthmz/Vice-Visor/commit/ba533a4819bbeb92cc14c3cdeced517b7cc6009d), replayed controller input opened F10 and F9. DLSS 2× and both bike rides were confirmed. Separate 0.7.6 tests covered Jason’s wardrobe and [Mandy on a fresh profile](mods-manager.md#switch-between-lucia-and-mandy). Some random looks still miss pieces. [How the next release gets tested](desktop-updates.md#is-my-vodka-version-current). |
| Character switch | **Live** on registered wardrobe installs | [Choose Lucia or Mandy](mods-manager.md#switch-between-lucia-and-mandy). New Mandy profiles start in a complete outfit. Each story keeps its own saves. The wardrobe itself is a separate setup. |
| Vice Life | **Tested in game** · [Nova’s first evening](https://jthmz.github.io/Vice-Visor/street-test/#nova) | Two paid jobs, purchase, street entry and a repeat visit after restart. The destination is a shared lobby. Private rooms and furniture are pending. |
| [E-Moto](e-moto.md) | **Included in 0.4.4** | **F10 → Spawn → E-Moto** serves regular Play and Mandy mode. Pick Light Bee X, Ultra Bee, Volta 72 or Ember MX. Ride one at a time. |
| Light Bee X and Ultra Bee | **Earlier lab results** | Both mounted, moved, dismounted and restored the original bike on 0.7.6 in a separate copy. Keep checking ignition flicker, parked bike visibility and gas-engine bleed. [Earlier sound measurements](https://jthmz.github.io/Vice-Visor/street-test/#street-sound). |
| Ember MX | **Earlier lab results** · [Ember MX renders and credits](https://github.com/jthmz/Vice-Visor-EMoto/tree/main/tools/electric/ember) | An original [VARG MX](https://starkfuture.com/products/stark-varg) study. [Vice Visor 0.4.4](https://gtavicevisor.com/#download) includes the converted bike. [See both bikes in game](https://jthmz.github.io/Vice-Visor/street-test/#ember). On [e393896](https://github.com/jthmz/Vice-Visor/commit/e393896e05effa6b2fa0be3d25285462a7e71ab8) the Ultra rejected a curb, then spawned on level concrete. Both bikes passed 9 of 9 settled road checks. Slopes and longer rides need testing. |
| Community | **Live** · [Player site](https://gtavicevisor.com/) and [Community Pulse](https://jthmz.github.io/Vice-Visor/pulse/) | The launcher, site and GitHub open one report. Repository visitors are dated figures. Live check-ins and regions are off. |
| Hardware | **Pending** | A two-card benchmark and a physical DualSense feedback pass are still needed. Windows controller support is separate from a native PS5 build. There is no console release. |

### Which update button?

- **Updates → Check for updates** checks the signed Vice Visor pair for regular Play. Play can update it automatically. The dashboard has its own signed update.
- **Updates → Check VODKA** looks up the newest upstream release. It leaves the installed files alone.
- **Updates → Advanced → Update source → Build** compiles the selected Vice Visor snapshot into a separate test folder. It does not merge upstream changes or replace your working Play installation.

Check [signed Windows releases](https://github.com/jthmz/Vice-Visor/releases/latest) for regular Play. Checked items below describe work completed in the named build or test. The [street test](https://jthmz.github.io/Vice-Visor/street-test/) shows development footage.

## Launcher and F10 development

These two walkthroughs are design targets. Test each on a fresh Windows setup and an existing profile before checking it off. See [current controls](spawn.md) for what's playable today.

### First priority · Desktop to Play

- [ ] **Find my game.** Start the [installer](install.md), review detected games or browse to an existing folder. Show the version and compatibility before importing settings. An unsupported copy stays untouched and gets a clear next step.
- [ ] **Get ready.** List missing runtime files, verify downloads and offer the NVIDIA profile separately. Interrupt a download and retry. Only missing or damaged files should need work.
- [ ] **Choose a story and Play.** Show the active character, save location and latest backup beside Play. Switch Lucia → Mandy → Lucia, save in each story and check that both outfits, progress and graphics settings survive.
- [ ] **Understand updates.** Show Installed, Available signed update, Upstream VODKA and Local test build side by side. Check upstream, build a test copy and prove Play still opens the signed version. Explain what each button changes before it runs.
- [ ] **Recover.** On a test copy, interrupt an update, run guided repair, then roll back. Launch the last working runner and plugin together and verify both sets of saves.

### First priority · From any F10 page

The [F10 comparison](f10-coverage.md) covers all 15 reference sections. It separates what the Windows branch implements from open gaps and in-game checks. Start with the [Mandy and Jason shortcuts](mods-manager.md#change-clothes-in-mandy-mode), [story guests](spawn.md#story-guests-and-character-switching) and [objective travel](spawn.md#current-objective).

- [ ] **Find it again.** Search for “clothes” or “bike” from any page, open the result, pin it and return with Back. Reopen from Recents or Favorites after restarting.
- [ ] **Play from the couch.** Complete the same steps with a keyboard, Xbox pad and DualSense. Check large text, a focus marker visible without color, matching prompts and no input leaking into play.
- [ ] **Try on a look.** Start from the current character. Preview one piece, turn and zoom, then cancel. Confirm a full outfit and undo it. Restore only what Vice Visor changed. Mark session-only items and verify Jason's clothes in Mandy mode.
- [ ] **Build a ride.** Choose a [base vehicle](catalog.md), preview a named configuration and compare its paint, wheels and equipment after spawning. The development catalog counts 327 bases. Leonida Menu v0.7 describes 6,377 configurations, including variants. Track each verified combination separately.
- [ ] **Hear and feel the change.** Compare electric sound and handling presets on the same route. Check steering and wheel contact, listen for traffic and voices, then restore the original sound and handling independently.
- [ ] **Go where I mean.** Keep waypoint, automatic marker and Return distinct. Offer a story objective only when a verified destination exists. Check for blocked landings and explain when a manual pin is needed.

### Later · Direct a scene

- [ ] Select nearby characters individually or as a group, preview outfits and poses, place props, save and reload the scene. Undo must leave bystanders and pre-existing objects alone.
- [ ] Extend our original [Night cases](night-cases.md) with an optional cemetery investigation. Let players skip flashing effects and leave at any step. Restore the previous clock and weather on exit.

**Design references and credits.** We compared labels and notes from the supplied PS5 editions of **Leonida Menu v0.5b** and **v0.7** with the Windows source. A label alone cannot establish behavior or availability. The v0.5b notes credit OpenVI-CE GTA6-StringsDatabase, ahmed605 and ViceViewerVI for part names. We couldn't verify a dedicated cemetery menu from those materials. Our Next objective feature watches changes to the active GPS route.

## Vice Life

- [x] **Vice Visor 0.4.1** introduced guided home tours and return directions to regular **F10 → Life**. [Dedicated Vice Life](vice-life.md) adds separate saves, Side gigs, live job progress and Starter address. The [3D wardrobe](vice-life-wardrobe.md) requires a separate editor.
- [x] [Walk back through the front door](https://jthmz.github.io/Vice-Visor/street-test/#door). Two jobs took Luca from $450 to $1,250. Buying Sunset Courts saved a $50 balance and an address in an existing shared lobby. The purchase and return used separate game-save copies with the same Life wallet.
- [x] [Nova's first home](https://jthmz.github.io/Vice-Visor/street-test/#nova). In one session on a fresh Life profile we chose a violet portrait, earned $800, cancelled a free tour, bought the address and followed the guide home. A free meal raised Food from 62 to 100. The clip shows the doorway walks.
- [x] After a normal shutdown and a rebuild, we walked Nova from the park back into Vice City Heights Apartments. **At your entrance** changed to **Welcome home**. The Life profile matched byte for byte with two jobs, $50 and both saved locations.
- [ ] Try a locked door. Private interiors, furnishing and household stories remain open.
- [x] Added [waterfront bridge directions and swimming checks](https://github.com/jthmz/Vice-Visor/commit/fbbd03e657592c85908aa1721679dba6f3ae546f) after **READY** appeared in the water. The original payout was collected on the dock.
- [x] Repeated Foot courier on the new build. At 100 m we tried to collect while swimming. The shift stayed active at $450. Back on foot we collected once and saved $770.
- [x] Walked the Rivo Bridge route from the eastern waterfront. The guide showed both road hints, the westbound crossing, the 150 m and 50 m exit notices, then a northwest bearing. We waited for the drawbridge to lower. Walking away from the path briefly showed the ordinary compass.
- [ ] Check first-load faces, missing pieces, undo, saved looks and random outfits for both leads. Verify controller input stays in the editor near parked vehicles. Finish hair, nails and wardrobe previews with cleared image rights.

## Electric garage

- [x] **Local Photo Studio test** on `6d678dc` confirmed Light Bee X, Ultra Bee, Volta 72 and Ember MX each appeared in Photo Studio after opening the pause menu.
- [ ] Repeat the Photo Studio check in the signed package. Compare each saved image with the bike seen in play, then resume riding.
- [x] [Watch the Light Bee X and Ultra Bee](https://jthmz.github.io/Vice-Visor/street-test/#bees) in earlier Windows tests. Both [converted models](e-moto.md#model-credits) ship inside the 0.4.4 runner. The separate [Garage presets](https://github.com/jthmz/Vice-Visor-EMoto) tune stock bikes.
- [x] [Watch the first Volta 72 fit and burnout](https://jthmz.github.io/Vice-Visor/street-test/#volta). To ride it, choose **F10 → Spawn → E-Moto → Volta 72**. [See the studio render, measurements and credits](https://github.com/jthmz/Vice-Visor-EMoto/tree/main/tools/electric).
- [x] [Separate rolling runs](https://jthmz.github.io/Vice-Visor/street-test/#bikes) showed 101.5 mph on the Ultra Bee and 88.0 mph on the Light Bee X, with rider and road contact confirmed. The builds and tunes differed. F9 timed a later Ultra Bee start at 2.02 seconds to 60 mph.
- [ ] Repeat both starts and rolling runs with matched settings and route. Check F9 against the logs. The recorded peaks don't establish top speeds.
- [x] [Two low-speed S-turns](https://jthmz.github.io/Vice-Visor/art/bee-steering.html) in build 708452e. Both bikes reversed direction under full left and right stick input. All 24 moving readings showed road contact and a ground plane. Parked contact before mounting is a separate check.
- [ ] Recheck [getting on and off a stopped bike](e-moto.md#if-the-original-is-still-showing) with the 0.4.2 changes. Compare a fixed camera with passing traffic, then check **Restore original** on foot. Check the brief rider offset at speed, tire contact, steering lock, rear wheel spin and shadows on slopes.
- [x] Reduced rear travel under the Volta rider and stabilized the handlebars. [Compare the updated fit](https://jthmz.github.io/Vice-Visor/street-test/#fit) to the [first spin](https://jthmz.github.io/Vice-Visor/street-test/#volta).
- [x] [Volta 72 rider weight](e-moto.md#rider-weight-on-the-volta) in 0.4.2. In a separate development run the frame rose 61.05 mm in 512 ms on dismount and settled to within 1 mm of the loaded position by 428 ms on remount.
- [ ] Check hands, footrests, saddle and suspension for both leads, each rim size and both paint options during a ride.
- [x] In the [earlier matched sound test](https://jthmz.github.io/Vice-Visor/street-test/#street-sound) on the Light Bee X and Ultra Bee, the horn and nearby voices remained audible.
- [x] Repeated both 0.4.2 [startup filter](e-moto.md#motor-sound) checks. The first sampled filter flag came about 268 ms after the first stereo reading on Light Bee X and 173 ms on Ultra Bee. The global mute stayed off.
- [ ] Keep the street audible through frame hitches and close the remaining gaps when getting back on either bike.
- [ ] Repeat the [FAN-E 72V cruise](https://jthmz.github.io/Vice-Visor/street-test/#fan-e) with the wider deck through a turn and over a curb. The 67.4 mph clip shows the narrow deck.

## After midnight

- [x] **Vice Visor 0.4.1** · [F10 → World → Night cases](night-cases.md) has four original investigations. Follow six clues in **Missing in Grayson**, mark sightings for this session, preview an hour or open travel. Each case has three personal endings. Editing an observation reopens the case. Community leads can't guarantee encounters or award collectibles.
- [x] Opened the Grayson clues on the controller, marked one and returned from travel without jumping. All four cases accepted their clock and weather settings in a Windows test. Cleared the weather override afterwards.
- [ ] Check all four cases at the reported places. Record any differences between the reports and a live encounter.
- [ ] Recheck [on-foot Teleport](spawn.md#teleport) with manual and automatic markers, eight queued stops, Return and blocked landings. Verify Current and Next objective against a moving GPS destination, a stacked road and a route with no endpoint. Vehicles stay behind.

## Garage and wildlife

- [ ] Recheck repeated spawns in crowded places, vehicle spacing, alarms, tracker behavior, movie paint and street tires. Compare [Garage](garage.md) part summaries with fitted parts and F9 readings.
- [ ] Check every [wildlife spawn](animal-storm.md) on screen, including the polar bear and mixed groups.

## Delivery

- [x] Restored **Update source** downloads for dashboard 1.2.2. In 1.2.3, **Check VODKA** compares the installed engine with the [upstream release](desktop-updates.md#is-my-vodka-version-current). The installed downloader unpacked 1,425 files from [the corrected snapshot](https://github.com/jthmz/Vice-Visor/commit/e63f88b46d9eafc08a2d01ace7497250fcee9893) with no website films. [CI checks source archive limits and notices](https://github.com/jthmz/Vice-Visor/actions/workflows/source-archive.yml).
- [ ] Repeat [first-time setup](install.md), the guided tour, runtime repair and the optional NVIDIA profile. Check VODKA version discovery and source builds separately from [signed game and dashboard updates](desktop-updates.md). Verify rollback and preserve player graphics choices.
- [ ] Benchmark [dual-GPU mode](dual-gpu.md) on two cards. Retest DualSense buttons, lights and sound on Windows hardware. A native PS5 build and cross-platform saves remain unavailable.
- [x] Launcher **1.2.4** introduced Mods Manager in the signed download and a [Lucia / Mandy switch](mods-manager.md#switch-between-lucia-and-mandy) for private Play setups with the registered wardrobe.
- [x] Dashboard **1.2.5** distinguishes the installed engine from a signed update offer. [Advanced](desktop-updates.md#signed-updates-and-local-builds) identifies the version in a separate test build.
- [ ] Verify the full two-story update and recovery flow with a save in each story, switching after a signed update and returning to Lucia if Mandy’s copy is damaged.
- [ ] Exercise [standalone Mandy removal](mods-manager.md#updates-repair-and-removal) and the LarpCity path with isolated saves.
- [ ] Refresh [player footage and vertical cuts](demo-shoot.md) with clean rides. Label Blender renders and measured game footage separately. Keep the Lovable player site and the public project links in sync.
