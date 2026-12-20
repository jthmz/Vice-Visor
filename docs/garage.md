# Your first Vice Visor Garage build

Starting with 0.4.0, [try Midnight Customs and park a three-car lineup in Dream Garage](midnight.md).

**Try the silver and blue Elegy first.** Stand on foot in a clear, level spot in offline story mode. Open **F10 → Spawn → Movie cars → Skyline / Silver Rush**. Highlight **Spawn this build** and press **Enter / A** twice. The second press confirms the placement. You can also open **F10 → G → Movie cars**.

![Silver Rush in the Vice Visor Garage](visor-garage.png)

*F10 preview with a simulated connection. The illustration shows your paint choices. The model determines which panels can use them.*

**Parking side by side.** Stay on foot in an open lot. Highlight **Spawn this build** and confirm once. Pick a side with **Left / Right** and a distance with **Up / Down**, then confirm again. The plugin checks up to five spaces before giving up. The adjustment lasts for one spawn. Dream Garage keeps its three fixed bays. [Read the parking checks and loading messages](spawn.md#parking-several-vehicles).

**Why can a stripe be a different color?** The body, secondary paint and livery are separate parts. For example, Silver Rush requests Harbor Grey and Met Blue on the Elegy. Its Twin Stripe wrap runs across the hood and roof. A blue secondary paint request alone cannot guarantee blue stripes.

The story plugin fits the trim first, then applies paint and cleans the new car. On the next script update it writes a single inspection to `ViceHook.log` beside the plugin. Search for **Vice Visor / paint** and the request number to compare the installed materials, reported RGB values and livery. **Unreported** means the sampled parts did not expose a value. A successful request only confirms the part was accepted. Inspect the car in daylight to judge the finish.

## Read the performance bars

The **Class Guide** covers all 206 base vehicles in 0.4.4. Five segments compare typical speed, acceleration and handling for a vehicle class. Two models in the same class can share a rating. Fitting a body kit or selecting a higher power multiplier leaves that guide unchanged.

| Movie build | Stock motorcycle |
| --- | --- |
| ![Silver Rush showing the Class Guide and a 5x power setting](art/vehicle-stats.png) | ![Stock motorcycle with class ratings and its power setting](art/bike-stats.png) |

**Power** shows the acceleration setting on the selected build. A **5x** setting does not predict five times the top speed. Drive the car and check **F9** to see your actual speed. The same guide follows a highlighted vehicle in Favorites, Midnight Customs and the selected Dream Garage bay.

## Power, nitrous and shop parts

These controls arrived in 0.4.0 and need a matching runner and plugin. **F10 → Vehicle → Inspect this ride** reads the vehicle in the driver's seat. Use it before and after visiting a mod shop. Select any row and press **Enter**, **A** or **Cross** to refresh the whole snapshot. **Esc**, **B** or **Circle** returns to the menu you came from. Scanning makes no changes to the vehicle or your Garage.

In the development build, highlight **Garage → Save current vehicle** and press **V** on keyboard, **RT** on Xbox or **R2** on PlayStation controllers. The inspection identifies recognized Garage fields and marks individual shop upgrades that a save skips. **Check** means the plugin must confirm the fit when saving. **Unknown** means there was no matching part name. A scan of a shared E-Moto chassis cannot identify the fitted bike. Back returns to the save row. Confirm there when you want to save.

The first number to check is **Vice Visor power**. It shows the selected acceleration tune. A **1×** car can still have a turbo, racing brakes and a shop transmission. **5×** can get you to the next gear sooner, but it doesn’t make a 100 mph car reach 500 mph. Tires can spin, and the gearbox can still run out of gears. **F9** gives your actual road speed in mph and km/h. The five-segment bars in F10 compare broad vehicle classes.

| F10 → Vehicle → Acceleration | What to expect |
| --- | --- |
| Normal 1× | Clears the acceleration tune and ends FAN-E 72V. Fitted parts stay on. Bike CVT has its own Off choice. |
| Sport 2× | Requests twice the usual engine power. Grip and gearing still limit road speed. |
| Quick 5× | A stronger launch. Ease onto the gas if the wheels spin. |
| Smooth 2–1× | Starts at 2×, then tapers back to 1× between 36 and 90 km/h. |
| NOS Burst 5× | Normally 1×. Double-tap the accelerator and hold the second press for up to three seconds at 5×. |
| Overdrive 7× and Max 10× | Experimental. Traction, handling and gearing can limit the benefit. Existing builds keep their chosen settings. |

**Equip a burst from the driver's seat.** This replaces your acceleration tune. A 10× build returns to 1× between bursts. Bike CVT stays on.

| Play build | Equip NOS | Reset power or manage the optional shop kit |
| --- | --- | --- |
| 0.4.4 | **F10 → Vehicle → Nitrous → NOS Burst 5x** | **Vehicle → Nitrous** |
| Upcoming shortcuts | **F10 → Vehicle → Add NOS** | **Vehicle → NOS options** |

If the shortcut already says **NOS Burst**, it shows the current status. Before changing power, switch off **FAN-E 72V** or [Road rockets](#boomazoom-road-rockets). If you're flying, land and cut the jets. To remove the burst, choose **Reset power 1x** under **Nitrous** or **NOS options**.

**Try a burst.** Close F10 and take your foot off the gas. Tap the accelerator, release it, then squeeze again within 0.4 seconds and hold. Use **RT** on Xbox, **R2** on PlayStation or your mapped accelerator on keyboard. Releasing the gas or braking ends the burst early. F9 shows the burst countdown and six-second recharge.

**Boomazoom.** The [Aisle 5 scooter](midnight.md#aisle-5--nos) gets sustained forward assistance while you hold the gas, including during recharge. In the upcoming build, hold at least 75% throttle through the second press to keep the 5× burst going. Easing below 75% or braking ends it early. Both ordinary assist and NOS add to measured speed without a fixed speed target. Watch the timer and segmented meter on F9.

**The game also has a nitrous part.** In **Nitrous** or **NOS options**, use **Install game kit**, **Check game kit** or **Remove game kit**. The catalog lists it for 29 models including the Elegy, Banshee, Sultan and SFB 1000. The plugin checks the boost slot and reads the parts back. A different boost system, such as KERS, stays in place. In Garage, **Nitrous kit → Fit on spawn** requests the part for that design. Verify the result in the driver’s seat. The game's own activation control and effects still need a live check. The double-tap tune works independently of that part.

**Read the parts list.** A named entry identifies an item returned by the game. A row such as **Engine — Fitted / …** means the slot is known but the item has no matching name. The count includes original equipment. It cannot tell you how many upgrades you bought. Garage saves still cover only supported settings and parts. Catalog credit goes to [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene) (revision fa6cc9a, [MIT license](../third-party/kerosene/LICENSE)) and the ViceHook 0.9.0 team.

**In-game test on a Banshee.** A timed controller test confirmed both the kit installation and its readback. On a separate run F9 showed 44 mph (70 km/h) with one second remaining on NOS Burst. The plugin logged three seconds of boost before recharge. F9 also showed Power 10x when selected. We have no controlled speed comparison for 10× yet.

## How to check your acceleration with F9

1. Open a build in **F10** and check its settings before spawning. From 0.4.0, the three supermotos start at **Sport 2x** in **Movie bikes**. The older 0.3.1 menu grouped all 12 presets under **Movie cars** with **Quick 5x** and **Headlights → On**.
2. Leave **After spawning a vehicle** on **Stay on foot** if you want a look first. Take the driver's seat when you're ready. Your **Acceleration** tune pauses when you get out and resumes when you drive that same vehicle again. Bike CVT and FAN-E 72V end on dismount.
3. Press **F9** from hidden. You might see **67 mph / 108 km/h** beside **Power 5x**. The two speeds describe the same motion in different units. The multiplier shows which power setting is active. A parked car can show **0 mph** and **Power 5x** while you're at the wheel.
4. To compare settings on one stretch of road, switch to **F10 → Vehicle → Acceleration → Normal 1x**. If Bike CVT is active, choose **Bike CVT → Off / reset to 1x** first. Repeat the drive with **Sport 2x**.

![F9 compact driving view with a simulated 5x setting](f9-driving.png)

*The renderer uses sample numbers here. Actual speed depends on your vehicle and driving conditions.*

The plugin remembers power settings for up to 12 boosted vehicles at a time. A different car of the same model has its own setting. Switching characters, losing the active player or restarting clears the list. Your saved Garage builds keep their choices for the next spawn.

## Boomazoom road rockets

**Upcoming experiment.** Use the matching runner and plugin. Regular Play **0.4.4** has the [Aisle 5 road boost](midnight.md#aisle-5--nos) only. Both rocket modes use the seated **Boomazoom**. The standing [FAN-E](#fan-e-scooter-72v) has its own tune.

1. On foot, open **F10 → Garage → Rocket scooter** and confirm **Ride now**. Already driving a Boomazoom? Stop on level pavement. Leave **Arm jets** alone unless you want to fly.
2. Open **F10 → Vehicle → Road rockets**. Choose with **Left / Right** and confirm with **Enter / A / Cross**.
3. Close F10, release the gas, then squeeze **RT / R2** or your accelerator past 65%. Release and squeeze again after changing modes.

| Mode | How it feels | Watch F9 |
| --- | --- | --- |
| **Street / wheelspin** | Harder launch. At a stop, hold brake and gas together to wind up. Release the brake to launch. | **ROAD IDLE** or **ROAD JETS**. **WHEELSPIN** appears only if the game detects a burnout. |
| **Grip / traction** | Gentler launch and less sideways slip. Grip waits for the wheels to stop spinning. | **GRIP IDLE** or **GRIP JETS** |
| **Off / resume tune** | Restores your previous power setting, including NOS. This is the first choice when you reopen an active mode. | Your usual power or NOS status |

**Speed and bumps.** Street and Grip add forward thrust without a fixed top speed. Turns, slip, slopes and drag affect the result. Check F9 for measured speed. The tires, rims and suspension stay stock. If a curb lifts the wheels or you hit something, thrust pauses while the scooter settles. With the rider still aboard, it can resume on stable ground if you keep holding the gas. Release the accelerator to coast instead.

**Parking and remounting.** The twin pods stay on that same Boomazoom when you step off or get thrown. Thrust stops while the seat is empty. Get back in the driver's seat, settle on all wheels, release the gas fully and press again past 65%. To remove the pods, choose **Vehicle → Road rockets → Off / resume tune**. This restores your previous tune. The same parking behavior applies to flight.

## Boomazoom rocket flight

**Upcoming experiment.** For flight, switch [Road rockets](#boomazoom-road-rockets) to **Off / resume tune** first. Switching back to road thrust also requires landing and cutting the flight jets.

![Offline geometry preview of the twin violet rocket pods at full thrust](art/boomazoom-pods.png)

1. Stand in an open area with room to land. Open **F10 → Garage**, press **Up** twice from the first row and select **Rocket scooter**. Review placement and confirm **Ride now**. Use **Page Up / Page Down** or a bumper to choose **Park only** if you want to board later. Both options include road NOS. Jets start off.
2. In the driver's seat on level ground, let go of the accelerator. Select **F10 → Vehicle → Arm jets** once. This pauses your road tune. On earlier experimental builds, choose **Vehicle → Rocket flight → On / Arm jets**. Close F10 and look behind the seat in third person for two violet pods.
3. Release the gas, then hold **RT / R2** or the mapped accelerator past 65% to lift off. Steer as usual. Watch **F9** for measured speed and flight status.

| F9 | What to do |
| --- | --- |
| JET READY | Press the accelerator past 65% to take off. |
| JET POWER | Hold the gas. Pull back on the left stick or press **Ctrl** to climb. At full pull, thrust points straight up while the seat tilts about 42° to keep you aboard. Center the stick to level off. Push forward or press **Shift** to dive. |
| JET GLIDE | Release the gas to coast. Center the stick to level out. Hold **LT / L2** or the service brake to slow down and descend. |
| AFTERBURN | Once clear of the road, hold gas and handbrake together. On the classic layout use **RT + A**, **R2 + Cross** or **W + Space**. Release the handbrake to cancel boost. |

**First flight on the development build.** A centered takeoff lifts you about four metres. The wings unfold automatically. Start with a gentle pull and take a wide turn at half stick. Once clear of traffic, full stick makes a much tighter bank. Center to roll out. Keep the throttle on during a pull-up to send thrust along the nose. The controller eases out of a climb as it approaches 550 m above the terrain or launch elevation, whichever limit comes first. It also shallows a dive near the surface. Leave room for buildings, trees and rising ground.

**Landing.** Level out and hold the brake. Release the gas before touchdown to stay on the ground. Wings and auxiliary skids fold as you approach. The original wheels stay down. Try **Road rockets** for ground runs without takeoff.

**After an impact.** A collision or rollover interrupts lift. The pods stay fitted. Wait for the scooter to settle upright on all wheels. If you stayed aboard, held gas can launch you again, so release it to stay down. If you were thrown, remount the same scooter, let go of the gas and press again past 65%.

**Land before switching off.** The **Arm jets** row changes to **Rocket flight**. Choose **F10 → Vehicle → Rocket flight → Off / Cut jets** and confirm to stop lift immediately, remove the pods and resume your previous road tune. Garage saves retain the road tune only. Arm jets separately on a newly spawned scooter.

## FAN-E scooter 72V

**Experimental since 0.4.1.** Use a matching runner and plugin. This option is for the standing **FAN-E**. The seated **Boomazoom** has its own [Aisle 5 boost](midnight.md#aisle-5--nos). No private model pack is required for the FAN-E.

**Quick start on foot** · Open **Garage** and press **Up** once from the first row. Select **FAN-E / 72V**, review the placement and confirm **Ride + 72V**. The assist starts only after the game confirms you're driving that scooter at rest. Choose **Park stock** with the bumpers to leave a standard scooter nearby. Your normal spawn settings stay the same.

**If you already have a scooter or prefer to spawn it yourself**

1. On foot, choose **F10 → Spawn → Vehicles → Bicycles & scooters → FAN-E**. Confirm placement and get on. Already riding one? **Vehicle → Inspect this ride** should show **FAN-E**.
2. Open **F10 → Vehicle → FAN-E scooter / 72V** just below **Bike CVT**. Choose **On / 68 mph target** and confirm. **68 mph is the assist target.** The game decides how fast you actually go.
3. Close F10 and stay still briefly on flat pavement in third person. Keep both wheels in view while the wider deck lines up with the road.
4. Start rolling normally, then hold **RT / R2** at least three-quarters down or hold your mapped accelerator. Watch **F9**. **72V READY** means the assist is armed. **72V PULL** means it's asking for more speed. The mph and km/h readings show actual motion.

Letting off the throttle, braking, steering into a turn or losing ground contact pauses the pull. A collision or skid also interrupts it. Straighten up and roll forward again to resume.

**Your previous tune waits.** If you had Sport 2x, Max 10x or NOS Burst selected, 72V pauses it. Choose **Off / resume tune** to return to it. Getting off, switching vehicles or selecting a new acceleration tune ends 72V. Garage saves keep the underlying tune only.

**Where’s the wider deck?** The runner needs two consistent ground readings and a clear camera view. Try stopping on level pavement again. The visual adds a **510 × 238 mm** rubber pad, heel rails and side strips over the original footboard. It **cannot hide the original deck** or move the rider’s feet. The stock deck may show through. The assist can still work if the extra geometry cannot draw.

## When a bike sounds stuck in gear

Run the same stretch on the same bike with **F9** visible. In **F10 → Vehicle → Acceleration**, select **Normal 1x**, accelerate, briefly let go and accelerate again. Repeat with **Sport 2x**. Listen for where the pitch changes and watch whether the speed keeps climbing. A high engine note alone doesn't tell you which gear is engaged.

Select **Smooth 2-1x** in 0.4.0 or later. It gives you Sport power off the line, then gradually eases off the boost. F9 shows the current multiplier in gold. You can also save Smooth in a Garage build.

| Speed | Smooth power |
| --- | --- |
| Up to 22 mph (36 km/h) | 2.00× |
| 39 mph (63 km/h) | 1.50× |
| 56 mph (90 km/h) and up | 1.00× |

The bike can keep accelerating past 56 mph under its own power. Smooth leaves the gearbox, engine audio and speed limit alone. Slowing down brings the boost back. **Normal 1x** switches it off completely.

## Bike CVT

**0.4.1 or later · matched runner and plugin.** If the speed on **F9** stops climbing while you're still on the gas, try the virtual continuously variable transmission. It supports the motorcycle catalog, including the Sanchez and Manchez. The [four E-Moto rides](e-moto.md#try-a-continuous-pull) use those two motorcycles underneath.

1. Get on as the driver. Open **F10 → Vehicle → Bike CVT**. Choose **On** or **Extended**. You can also choose one **Acceleration** tune before or after switching CVT on. Try **Sport 2x** with the shorter range, then compare the same road with the longer range.
2. Close the menu. Roll away normally and hold **RT / R2** at least three-quarters down on a straight stretch. Keyboard players can hold their normal accelerator.
3. Watch **F9**. **CVT ARMED** means the option is on and waiting. **CVT PULL** means the plugin is asking for more speed. The mph readout shows what the game actually delivered. Let off the gas or brake to stop the pull. Jumps, burnouts and hard slides interrupt it too.
4. Turn sharply and the assist backs off so the bike can follow the bars. Straighten up and accelerate to bring it back. Choose **Off / keep tune** to keep your latest power choice or **Off / reset to 1x** to reset the acceleration setting. Getting off ends CVT. Garage saves can store the underlying tune only.

Watch **Virtual drive** on F9. At **10.0:1** the virtual motor turns ten times for each turn of the wheel. As you gain speed, the number drops gradually toward **4.5:1**. Assist fades by **120 mph** or **150 mph**. A confirmed Ultra Bee or Ember MX ride extends these ranges to **135 mph** or **165 mph**. Your measured speed depends on the bike and road. Choosing **5x** after **2x** replaces the 2x tune and keeps CVT active. **Smooth** and **NOS Burst** each take one tune slot.

**Upcoming E-Moto change.** All four confirmed electric rides can add a brief forward push when acceleration drops during a shift, even with CVT off and **Normal 1x** selected. For a stock comparison, choose **Restore original** on the bike page and use **Normal 1x** with CVT off.

The plugin models a ratio from 10:1 to 4.5:1 around a virtual 6,500 rpm band. It leaves the game's gearbox, limiter settings and engine recording intact. You may still hear the donor hit its limiter. Compare the **mph readout** on the same road at **Normal 1x** and **Bike CVT**. For a gentler launch that can be saved, try **Smooth 2-1x** above.

## Give it your own finish

Choose a part and press **Enter / A**. Use the arrows to preview a choice and press **Enter / A** to keep it or **Esc / B** to cancel. Pick **Add to Garage** when the combination feels right. The Garage holds **32 builds** per game profile. Two versions of the same vehicle can have different finishes.

| Where you are | What happens |
| --- | --- |
| **Garage** | Preview a design without touching a live car. **Factory** leaves a part to the game. Confirm a spawn to try it, or save it for later. |
| **Vehicle** | Change the vehicle you are driving. The game may keep changes to a vehicle you own. |
| **Spawn → Vehicles** | Highlight any vehicle, including one of the 17 motorcycles, and press **V** to open it in the studio. **F / Y** pins just the base model. |
| **Garage → Save current vehicle** | From the driver's seat, press **V / RT / R2** to inspect fitted parts. Use **Esc / B / Circle** to return to this row. **Enter / A / Cross** here captures the current vehicle. |
| **Garage → Last ride** | Edit your last confirmed vehicle spawn. **Q** while browsing F10 spawns another copy with a single press. Get out and check the space first. |

You can choose two paint surfaces, six tints, four underglow colors, eight rim styles, acceleration and headlights. Some vehicles reject parts or hide the second paint color. The preview stripe represents an accent color. Damage, inventory, license plates and individually selected shop parts are outside the saved build. The capture can miss parts the game reports as several components.

Look for **Body kit** below **Send to Dream Garage**. Press **Enter / A** to alternate between the model's custom trim and factory trim. The choice applies to the next spawn. You can change the paint or lights independently. Save the draft itself to keep the full kit for later. Existing saves start with factory trim.

## Why did my tires disappear?

The old **Wheels → Set 01–14** choices changed where the game placed the wheels. On some vehicles the tires disappeared. Starting with 0.3.1, Vice Visor skips those choices when loading a saved build and keeps the factory wheel positions. Use **Rims** to change the style.

After updating, get out and **spawn a fresh copy** of the build on open ground. You can keep your old Garage file. The update leaves vehicles already in the world alone.

## Movie cars and night rides

Vice Visor 0.4.0 pairs each design with bodywork and graphics from the in-game catalog. Film references describe the inspiration. The base car, proportions and graphics come from your copy of the game. For example, Silver Rush uses the 1990 Elegy's own twin stripe and race wing. The game determines stripe color.

**Looking for the Manchez?** Open **F10 → Spawn → Movie bikes** or **Garage → Movie bikes**. Hold **Menu / Options** on a controller, then use **LT / L2** for Garage. The three dirt bikes start with **Supermoto**, **Sport 2x** and **Street tires (test)**. The Carbon RS keeps its road setup. Factory spawns and builds you already saved keep their settings.

**Looking for electric bikes?** In 0.4.4, open [**F10 → Spawn → E-Moto**](e-moto.md#ride-in-regular-play-or-mandy-mode) for Light Bee X, Ultra Bee, Volta 72 and Ember MX. Both regular Play and Mandy mode use the same four built-in models. In the separate 0.4.3 lab, use **Garage → Movie bikes**.

In an earlier preview with no **Movie bikes** row, open **Garage → Midnight Customs** and scroll to the last two designs. The gold-and-pink Sanchez in that build’s **Movie cars** list uses Quick 5x and stock tires.

| Collection | In-game model | Finish |
| --- | --- | --- |
| Skyline / Silver Rush | Elegy | Grey and blue, twin stripe, race wing, skirts, splitter and tuner exhaust |
| Supra / Solar Flare | Penumbra FF | Gold and grey, side stripe, vented hood and performance wing |
| Charger / Midnight Run | Gauntlet Custom (1969) | Dark navy, tall blower and square exhaust tips |
| Tokyo / Drift Signal | Futo | Violet and pink, Tokyo Street Racer graphic and GT wing |
| Eclipse / Lime Wire | Penumbra | Pistachio and dark blue, scoop, side stripe and race wing |
| Eleanor / Steel Shadow | Dominator Classic | Grey and navy, twin stripe, side pipes and low spoiler |
| Knight / Night Watch | Ruiner | Dark navy, smoothed wing, deep tint, skirts and diffuser |
| Vice / Ocean Drive | Infernus (1996) | Harbor Grey, retro wing and diffuser |
| Le Mans / Gold Line | Coquette (1964) | Harbor Blue, racing yellow, wide stripe and side pipes |
| Outrun / After Hours | Comet Retro | Violet and blue, classic stripe and three-piece whaletail |

| Movie bikes | In-game model | Finish |
| --- | --- | --- |
| Manchez / Night Shift | Manchez | Violet and blue, Streamlines graphic, custom bars and handguards |
| Sanchez / Dust Devil | Sanchez | Gold and pink, Signature graphic, handguards and padded bars |
| Enduro / Sun Chaser | Enduro | Gold and navy, custom mudguards, handguards and handlebars |
| Neon / Night Rider | Carbon RS | Two blues, Driftline graphic, race screen and sport seat |

Street tires are experimental. Check both wheels after spawning. If the game rejects the parts, it may keep the original tread. [How tire fit is checked](midnight.md#build-a-supermoto-pair)

The model-specific part IDs come from Kerosene's [part names](https://github.com/ACDevkit/Kerosene/blob/fa6cc9adc9f4b1e6673873126b0fb9be2789e404/data/vehicle_parts.txt) and [model-to-part catalog](https://github.com/ACDevkit/Kerosene/blob/fa6cc9adc9f4b1e6673873126b0fb9be2789e404/data/vehicle_model_parts.txt), by ACDevkit and contributors under the [MIT license](../third-party/kerosene/LICENSE). The plugin checks the spawned model's full key before fitting its trim.

## Keep your builds

Press **G** while F10 is open. Select a numbered slot to edit it, spawn it or remove it. **Save changes** updates the selected slot. Removing a build requires a second confirmation and leaves the live vehicle alone. The Garage and chosen **Visor theme** are saved next to the title settings in `ram-assist/garage.txt`. Copy this file with the game closed to back it up. If another program changes it while the game is open, reload before editing again.

**Coast** keeps the original mint, navy and sunset look. Try **Sunset**, **Lagoon** or **Midnight** under **Garage → Visor theme**. Version 0.4.0 includes **Carbon**, **Ocean Drive** and **Contrast**. Contrast uses white text and yellow highlights on black. Browse to see the colors change, then confirm to save.

[Install on Windows](install.md) · [Spawn and controls](spawn.md) · [Animals and motorcycles](catalog.md) · [Live performance](vice-visor.md)
