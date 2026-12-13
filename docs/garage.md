# Your first Vice Visor Garage build

For the development preview, [try Midnight Customs and park a three-car lineup in Dream Garage](midnight.md).

**Try the silver and blue Elegy first.** Stand on foot in a clear, level spot in offline story mode. Open **F10 → Spawn → Movie cars → Skyline / Silver Rush**. Highlight **Spawn this build** and press **Enter / A** twice. The second press confirms the placement. You can also open **F10 → G → Movie cars**.

![Silver Rush in the Vice Visor Garage](visor-garage.png)

*F10 preview with a simulated connection. The car illustration shows the colors you picked. Bodywork and painted surfaces depend on the game model.*

## How to check your acceleration with F9

1. Open a build in **F10** and check its settings before spawning. In 0.3.1 all 12 **Movie cars** presets, including the Carbon RS and Sanchez bikes, start with **Acceleration → Quick 5x** and **Headlights → On**.
2. Leave **After spawning a vehicle** on **Stay on foot** if you want a look first. Take the driver's seat when you're ready. Power applies when you drive, pauses when you get out and resumes if you get back into that same vehicle.
3. Press **F9** from hidden. You might see **67 mph / 108 km/h** beside **Power 5x**. The two speeds describe the same motion in different units. The multiplier shows which power setting is active. A parked car can show **0 mph** and **Power 5x** while you're at the wheel.
4. To compare settings on one stretch of road, switch to **F10 → Vehicle → Acceleration → Normal 1x**. This cancels the boost on that ride. You can also choose **Sport 2x**.

![F9 compact driving view with a simulated 5x setting](f9-driving.png)

*The renderer uses sample numbers here. Actual speed depends on your vehicle and driving conditions.*

The plugin remembers power settings for up to 12 boosted vehicles at a time. A different car of the same model has its own setting. Switching characters, losing the active player or restarting clears the list. Your saved Garage builds keep their choices for the next spawn.

## Give it your own finish

Choose a part and press **Enter / A**. Use the arrows to preview a choice and press **Enter / A** to keep it or **Esc / B** to cancel. Pick **Add to Garage** when the combination feels right. The Garage holds **32 builds** per game profile. Two versions of the same vehicle can have different finishes.

| Where you are | What happens |
| --- | --- |
| **Garage** | Preview a design without touching a live car. **Factory** leaves a part to the game. Confirm a spawn to try it, or save it for later. |
| **Vehicle** | Change the vehicle you are driving. The game may keep changes to a vehicle you own. |
| **Spawn → Vehicles** | Highlight any vehicle, including one of the 17 motorcycles, and press **V** to open it in the studio. **F / Y** pins just the base model. |
| **Garage → Save current vehicle** | From the driver's seat, capture a catalog vehicle and the parts Vice Visor recognizes. |
| **Garage → Last ride** | Edit your last confirmed vehicle spawn. **Q** while browsing F10 spawns another copy with a single press. Get out and check the space first. |

You can choose two paint surfaces, six tints, four underglow colors, eight rim styles, acceleration and headlights. Some vehicles reject parts or hide the second paint color. The preview stripe represents an accent color. Actual decals, shop-only body kits, damage, inventory and license plates are outside the saved build. The capture can miss parts the game reports as several components.

## Why did my tires disappear?

The old **Wheels → Set 01–14** choices changed where the game placed the wheels. On some vehicles the tires disappeared. Starting with 0.3.1, Vice Visor skips those choices when loading a saved build and keeps the factory wheel positions. Use **Rims** to change the style.

After updating, get out and **spawn a fresh copy** of the build on open ground. You can keep your old Garage file. The update leaves vehicles already in the world alone.

## Movie cars and night rides

These original combinations use models already present in the game. The movie names help you find a style. They do not install licensed cars, replica liveries or film assets.

| Collection | In-game model | Finish |
| --- | --- | --- |
| Skyline / Silver Rush | Elegy | Harbor Grey with Met Blue trim and blue underglow |
| Supra / Solar Flare | Penumbra FF | Gold, mahogany and green neon |
| Charger / Midnight Run | Gauntlet Custom (1969) | Navy muscle, grey accent and white lights |
| Tokyo / Drift Signal | Futo | Violet and hot pink |
| Eclipse / Lime Wire | Penumbra | Pistachio and dark blue |
| Eleanor / Steel Shadow | Dominator Classic | Grey and navy with six-spoke rims |
| Knight / Night Watch | Ruiner | Deep blue and mahogany |
| Vice / Ocean Drive | Infernus (1996) | Pink, violet and cyan glass |
| Le Mans / Gold Line | Coquette (1964) | Harbor Blue and racing yellow |
| Outrun / After Hours | Comet Retro | Violet, blue and wire rims |
| Neon / Night Rider | Carbon RS | Midnight blue and bright blue |
| Desert / Dust Devil | Sanchez | Gold and pink |

## Keep your builds

Press **G** while F10 is open. Select a numbered slot to edit it, spawn it or remove it. **Save changes** updates the selected slot. Removing a build requires a second confirmation and leaves the live vehicle alone. The Garage and chosen **Visor theme** are saved next to the title settings in `ram-assist/garage.txt`. Copy this file with the game closed to back it up. If another program changes it while the game is open, reload before editing again.

**Coast** keeps the original mint, navy and sunset look. Try **Sunset**, **Lagoon** or **Midnight** under **Garage → Visor theme**. Browse to see the colors change, then confirm to save.

[Install on Windows](install.md) · [Spawn and controls](spawn.md) · [Animals and motorcycles](catalog.md) · [Live performance](vice-visor.md)
