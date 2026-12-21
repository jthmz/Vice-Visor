# Clothing and guest catalogs

Vice Visor’s [Jason catalog](../../plugins/vice-visor/jason_items.hpp) uses 96 garment IDs
and the [Mandy catalog](../../plugins/vice-visor/mandy_items.hpp) uses 304
from [VISE 0.5.2](https://github.com/letilav0/VISE/blob/v0.5.2/plugins/vise-menu/src/wardrobe_catalog_data.hpp).
Vice Visor groups the garments into four categories and shortens the labels for the game menu.
The [quick color names](../../plugins/vice-visor/quick_colors.hpp) match those 400 IDs to
xuanwoa's English keys in [Kerosene 0.14.1-alpha](https://github.com/ACDevkit/Kerosene/releases/tag/v0.14.1-alpha)
under the [MIT license](../kerosene/LICENSE). To verify the labels, run
`python scripts/generate_quick_colors.py Kerosene-0.14.1-alpha-larp.zip --check`.
The [extended store](../../plugins/vice-visor/store_catalog.hpp) uses another 3,551 garment IDs,
product names and color labels from the same catalog. Its [generator](../../scripts/generate_store_catalog.py)
groups the additional choices into eight layers. These entries contain no clothing meshes or textures.
The [clothing layer rules](../../plugins/vice-visor/jason_layers.hpp) use the corresponding
garment slot tags from [VISE's wardrobe logic](https://github.com/letilav0/VISE/blob/v0.5.2/plugins/vise-menu/src/wardrobe_logic.hpp).
The [Jason outfit loader](../../plugins/vice-visor/jason_stream.hpp) adapts the version check
and collection request interface documented in VISE 0.5.2's `scarlett_runtime.cpp`.
VISE credits [Kerosene](https://github.com/ACDevkit/Kerosene) for the underlying
`src/wardrobe_catalog.inc` catalog.

The [story guests](../../plugins/vice-visor/guests.hpp) use 32 model identifiers from
the Story Characters section of [VISE 0.5.2's ped catalog](https://github.com/letilav0/VISE/blob/v0.5.2/plugins/vise-menu/src/ped_catalog_data.hpp).
VISE credits Kerosene's `data/peds.txt` for that catalog.

The guest gestures refer to identifiers in
[VISE’s scenario catalog](https://github.com/letilav0/VISE/blob/v0.5.2/plugins/vise-menu/src/scenario_catalog.hpp),
which credits shyncf-source/gta6-runtime-hashes for `data/scenarios.tsv`.

- VISE, Copyright (c) 2026 letilav0. [MIT license](LICENSE)
- Kerosene, Copyright (c) 2026 ACDevkit and the Kerosene contributors. [MIT license](../kerosene/LICENSE)

Include this notice and both MIT licenses in `THIRD-PARTY-NOTICES.txt` with the
Windows runner and the Vice Visor plugin.
