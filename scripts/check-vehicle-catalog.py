"""Offline roster check. Optionally compare a supplied v0.7 ZIP's display labels."""

import argparse
from collections import Counter
from hashlib import sha256
from pathlib import Path
import re
from zipfile import ZipFile


SPAWN = Path(__file__).resolve().parents[1] / "crates/larp-hle/src/settings/menu/spawn"
# Kerosene 9bdbe08 title rows for 1.0.2.1, sorted by model code, paired with
# the low word of MurmurHash3 x64_128 (seed zero). Rust tests recompute each
# key. The digest also catches replacing an expected model with a new one.
ROSTER = "9efc68708264a2c645e9f64b950cffcc0790ba4acd39be8cebd7869e0c36583f"


def check(condition, message):
    if not condition:
        raise SystemExit("FAIL  " + message)


def vehicles():
    src = (SPAWN / "catalog.rs").read_text(encoding="utf-8")
    rows = re.findall(
        r'^\s*model\(1, "([^"]+)", "([^"]+)", "([a-z0-9_]+)", 0x([0-9A-F_]+)\),',
        src, re.MULTILINE,
    )
    check(len(rows) == src.count("model(1,") == 327, "expected 327 base vehicles")
    groups, labels, keys, codes = Counter(), set(), set(), {}
    previous = None
    for group, label, code, raw in rows:
        key = int(raw, 16)
        check(key and key not in keys, f"duplicate or zero key for {code}")
        check(label.casefold() not in labels and code not in codes, f"duplicate {label} / {code}")
        check(0 < len(group) <= 20 and 0 < len(label) <= 24, f"menu width for {code}")
        check(group == previous or group not in groups, f"split category {group}")
        previous = group
        groups[group] += 1
        codes[code] = key
        labels.add(label.casefold())
        keys.add(key)
    check(len(groups) == 24, "expected 24 menu groups")
    water = {"Boats & jet skis", "Yachts & fishing", "Kayaks & floats"}
    expected = {c: codes[c] for g, _, c, _ in rows if g in water}
    native = Path(__file__).resolve().parents[1] / "plugins/vice-visor/marina.hpp"
    entries = re.findall(r"0x([A-F0-9]{16})ull, // ([a-z0-9_]+)", native.read_text(encoding="utf-8"))
    check(len(expected) == len(entries) == 32 and
          {name: int(key, 16) for key, name in entries} == expected,
          "water placement must match all 32 marine vehicles and no land models")
    print("PASS  32 watercraft use a dedicated waterline check")
    roster = "".join(f"{c} {codes[c]:016x}\n" for c in sorted(codes))
    check(sha256(roster.encode("ascii")).hexdigest() == ROSTER, "1.0.2.1 model/key roster changed")
    print(f"PASS  {len(codes)} distinct vehicle codes, labels and keys in {len(groups)} groups")
    print("  " + ", ".join(f"{name} ({count})" for name, count in groups.items()))
    return rows


def reference_labels(archive):
    # Read only a bounded member in memory. Never unpack or launch a file.
    with ZipFile(archive) as z:
        info = z.getinfo("LeonidaLoader_v0.7.elf")
        check(info.file_size <= 32 * 1024 * 1024, "unexpected reference size")
        data = z.read(info)
    start = data.find(b"Super\0Sports\0Sports Classics\0")
    check(start >= 0, "v0.7 label table missing")
    fields = data[start:start + 16384].split(b"\0", 352)
    check(len(fields) == 353 and fields[23] == b"Trains" and not fields[351],
          "unrecognized category or label table")
    names = [field.decode("ascii").casefold() for field in fields[24:351]]
    check(len(set(names)) == 327, "duplicate v0.7 vehicle labels")
    return set(names)


def display_label(code, name, years):
    # Compare the short model-year format used by the other menu. Keep
    # distinct years intact so that, e.g., the two Buffalos stay distinct.
    aliases = {
        "cometretro": "Comet", "dominatorclassic": "Dominator",
        "zion2": "APOC", "tribike": "Aerobike", "swamp": "Swamp",
        "mobilityscooter": "Mobility Scooter", "bus2_frag": "Bus (wreck)",
        "hemming": "Hemming", "transgressor": "Transgressor",
    }
    name = aliases.get(code, name)
    if code in years:
        name = f"{name} ({years[code]})"
    return re.sub(r"^(.+) \((?:19|20)(\d{2})\)$", r"'\2 \1", name).casefold()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference-zip", type=Path, help="Optional local LeonidaMenu v0.7 archive")
    args = parser.parse_args()
    rows = vehicles()
    if args.reference_zip:
        ref = reference_labels(args.reference_zip)
        specs = (SPAWN / "garage/specs.rs").read_text(encoding="utf-8")
        years = {}
        for models, year in re.findall(r"^ +(.+) => ((?:19|20)\d{2}),$", specs, re.MULTILINE):
            for code in re.findall(r'"([a-z0-9_]+)"', models):
                years[code] = year
        labels = {display_label(c, name, years) for _, name, c, _ in rows}
        check(labels == ref, f"missing {sorted(ref-labels)}, extra {sorted(labels-ref)}")
        print("PASS  327/327 v0.7 base labels matched after year and alias normalization")
    print("Scope: base models only. No livery, equipment, seating or live spawn claims.")


if __name__ == "__main__":
    main()
