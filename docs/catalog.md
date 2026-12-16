# Vice Visor spawn catalog

Open **F10 → Spawn** in offline story mode. **Vice Visor 0.4.4** lists **286 base models** across 206 vehicles, 32 animals, 36 civilian NPCs and 12 props. Boomazoom is the extra scooter since 0.4.0. The earlier 0.3.1 release has 16 animals and 269 models in total. The [setup guide](spawn.md#install-the-story-plugin) explains which story build and plugin you need.

## Find a motorcycle

**Electric bikes** have their own [Spawn → E-Moto](e-moto.md#ride-in-regular-play-or-mandy-mode) category. The four included models use existing vehicles for handling, so they share the base catalog count. The **Light Bee X** and **Volta 72** use the Sanchez. The **Ultra Bee** and **Ember MX** use the Manchez.

Pick **Vehicles → Motorcycles**. Highlight a bike and press **F** or controller **Y** to pin it. To place it in the world, stand on foot in a clear area, press **Enter** or **A** to review the placement and press again to confirm. **Esc** or **B** cancels the review.

The 17 motorcycles are Alvino V1, Avarus, Carbon RS, Cliffhanger (1972), Double-T, Enduro, Esskey, FCR 1000, Lectro, Manchez, Nightblade, Pulsebike, Ragno, SFB 1000, Sanchez, Sovereign 107 and Zombie Bobber.

![Motorcycle menu with a sport bike illustration](visor-motorcycles.png)

*Offline renderer preview using the Sunset theme and simulated game responses.*

## Find a ride

| Vehicle group | Models | Try one |
| --- | ---: | --- |
| Sports & supercars | 17 | Banshee, Elegy, Comet Retro |
| Motorcycles | 17 | Sanchez, Double-T, Zombie Bobber |
| Quads & off-road | 12 | Blast, Street Blazer, Verus |
| Sports classics | 14 | Cheetah (1995), Infernus (1996) |
| Muscle & classics | 18 | Phoenix, Ruiner, Gauntlet Hellfire |
| City cars | 29 | Buffalo, Sultan, Raiden |
| Luxury & coupes | 14 | Paragon, Penumbra FF, Vectre |
| SUVs | 18 | Granger, Toros, Landstalker XL |
| Pickups | 23 | Bison, Rebel, Yosemite 1500 |
| Bicycles & scooters | 11 | BMX, Scorcher, Boomazoom scooter |
| Vans | 15 | Burrito (1998), Speedo, Taco Van |
| Trucks & utility | 18 | Hauler, Mule, Caddy |

If a large truck would land across a curb or in traffic, cancel and move to a wider spot. The direction follows your character. The game can decline a model or leave its driver's seat unavailable. Existing spawn favorites use stable model codes, so the bikes you pinned before this update still work in the new groups.

## Civilian NPCs

Open **F10 → Spawn → Civilian NPCs**. Pick a group, then select a model or choose **Shuffle look** for a surprise from that group. Review the name and placement before you confirm. Each pick spawns a new civilian with a complete look. The game supplies the hair, makeup and clothing. Your own character stays the same.

| Group | Models | Looks to try |
| --- | ---: | --- |
| Locals & visitors | 6 | Cyclist, golfer, beach local, tourist, winter visitor, retiree |
| At work | 6 | Barista, dock worker, bus driver, hotel valet, postal worker, delivery driver |
| Women's looks | 12 | Daywear, Hip-hop casual, Classic biker, Trail hiker, Night out, Hip-hop club, Lounge night, Business formal, Tennis, Yoga, Motocross racer, Mountain biker |
| Men's looks | 12 | Daywear, Hip-hop casual, Classic biker, Trail hiker, Night out, Hip-hop club, Alt nightlife, Business formal, Tennis, Yoga, Motocross racer, Mountain biker |

The **(F)** and **(M)** labels keep similar names distinct in **Spawn favorites**. Press **F** or controller **Y** on a model to pin it.

## Wildlife

For a first sighting, try an **American alligator** near the water or a **Florida panther** on dry ground. Leave room to watch from a distance. Wildlife uses the game's character system. The game decides how each animal moves and reacts. An animal can flee, remain still, disappear or fail to appear in a particular scene.

| Group | Animals |
| --- | --- |
| Swamp predators | American alligator, American crocodile, Nile monitor, spectacled caiman |
| Wild cats | Bengal tiger, black panther, Florida bobcat, Florida panther |
| Wild mammals | American black bear, coyote, polar bear, wild boar |
| Snakes | Burmese python, Eastern coral snake, Eastern diamondback, Florida cottonmouth |
| Checkout crew | American shorthair, Chihuahua, French bulldog, Maltese |
| Night shift | Eastern cottontail, nine-banded armadillo, northern raccoon, Virginia opossum |
| Bird parade | Leghorn chicken, Pekin duck, Canada goose, American flamingo |
| Sunny side | Green iguana, white-headed capuchin, Alpine goat, white-tailed deer |

**Shuffle animal** previews one of all 32 animals. Cancel and roll again for a different pick. For timed groups, open [Animal Storm](animal-storm.md) at the end of the Wildlife list. The four new groups and both new controls require the matching preview build. All names and keys are catalog entries. Their appearance in your game still needs testing.

**Already pinned a polar bear?** In 0.4.0, **Wild mammals → Polar bear** uses the female model (`crm_bear_polar_f_00`). Vice Visor recognizes the old code (`crm_bear_polar_m_00`) as the same favorite. You can keep your pin and leave the file alone. [How wildlife loading works](spawn.md#what-if-i-hear-the-animal-but-cant-see-it).

![Alligator placement confirmation in the Wildlife menu](visor-wildlife.png)

*Offline renderer preview. The status line is simulated. A successful spawn request depends on your running game.*

## Sources and checks

The [full catalog](../crates/larp-hle/src/settings/menu/spawn/catalog.rs) contains the menu names, model codes and 64-bit keys. The game provides the models. Tests check the keys against the model names, reject duplicates and check that groups stay together. A matching key alone cannot establish that a model works in a particular game build.

- Vehicle, civilian and prop identifiers come from [ViceHook v0.9.0 by Ethan Aldrich](https://github.com/0x000NULL/vicehook/blob/v0.9.0/menu/spawnlist.h) under the [MIT license](../third-party/vicehook/LICENSE).
- Vehicle labels and animal codes draw on [Kerosene's vehicle list](https://github.com/ACDevkit/Kerosene/blob/9bdbe083cf141b024b1a0d1a8f1f73c627dfc84e/data/vehicles.txt) and [animal list](https://github.com/ACDevkit/Kerosene/blob/9bdbe083cf141b024b1a0d1a8f1f73c627dfc84e/tools/animal_models.txt) by ACDevkit and contributors under the [MIT license](../third-party/kerosene/LICENSE). Vice Visor uses its own groupings and calculates animal keys from the lowercase model codes.
