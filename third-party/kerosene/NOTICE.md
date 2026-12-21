# Nearby places

[landmarks.txt](landmarks.txt) uses `mods/Kerosene/locations.txt` from
[Kerosene 0.14.1-alpha](https://github.com/ACDevkit/Kerosene/releases/tag/v0.14.1-alpha).
Copyright (c) 2026 ACDevkit and the Kerosene contributors.
[MIT license](LICENSE).

The positions come from **GTA VI Landmarks Data**, copyright (c) 2025-2026
[GTADB.ORG and contributors](https://map.gtadb.org), licensed under
[Creative Commons Attribution 4.0 International](https://creativecommons.org/licenses/by/4.0/).
Kerosene reformatted the data, added regions and categories, and kept places
with positions.

Vice Visor keeps the original IDs, X and Y coordinates, categories and flags.
The [importer](../../scripts/generate_landmarks.py) merges four duplicate IDs
by keeping the more specific county or street, leaving 1,410 places. It drops
the zero height placeholder and fills 13 missing areas with the region. It
removes accent marks and surrounding quotation marks for display and sorts
by name and numeric ID. These community positions are approximate. Flags
describe the source listing and do not guarantee access or a safe landing.

To verify the directory against the release ZIP, run
`python scripts/generate_landmarks.py Kerosene-0.14.1-alpha-larp.zip --check`.

Include this notice and the Kerosene MIT license in `THIRD-PARTY-NOTICES.txt`
when distributing the directory or a binary containing it.
