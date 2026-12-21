"""Reproduce the small Windows setup ZIP with no bike packs or game files.

Run with Python 3.10+ from a clone that contains the indicated release commit.
Default is verification. --write creates a new package without overwriting one.
"""
import argparse
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import subprocess
from zipfile import ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parents[1]
# Resolved commit of vice-visor-v0.4.4. Never use an unreviewed working tree.
RELEASE = "fe74803dc7688ecf7da58cb49077549c301f0852"
NAME = "Vice-Visor-0.4.4-setup"
ARCHIVE = ROOT / "docs" / "setup" / (NAME + ".zip")
DESKTOP = "launcher/desktop/"
INPUTS = [
    "LICENSE", "Install Vice Visor.cmd", "launcher/ReleaseKey.xml",
    "installer/Setup.cs", "installer/DesktopShortcut.cs",
    "crates/larp-gpu/src/overlay/visor/mascot.rgba",
    DESKTOP + "ViceVisor-Mods.ico", DESKTOP + "ViceVisor-Sunset.ico",
    *(DESKTOP + name + ".cs" for name in (
        "Cover", "Home", "LarpCity", "RuntimeFiles", "RuntimePanel", "SourceBuild",
        "Updates", "ViceVisor",
    )),
    *(DESKTOP + "mods/" + name + ".cs" for name in (
        "Arcade", "Artwork", "Coast", "Gallery", "Lookbook", "Manager", "MandyPlay",
        "Mascot", "ModStore", "ModsHome", "Opening", "Outfits", "SwapSettings", "Tile",
    )),
    *(DESKTOP + f"mods/gallery/mandy-{i:02}.jpg" for i in range(1, 10)),
]

# Keep the two local help paths referenced by the tagged setup command.
HELP = {
    "docs/install.md": """# Vice Visor for Windows x64

This is the compact 0.4.4 installer. It downloads the current signed stable
runner and plugin. The four electric bikes in 0.4.4 ride inside the runner.
There are no separate bike files to copy and no game files in this ZIP.

1. Start VODKA once with Americas Launcher and your own offline game files.
   Close the game. Back up your story saves and custom builds.
2. Check that the official ViceHook 0.9.0 Windows x64 DLL is in VODKA's mods
   folder. Follow the guide below for the exact path and published checksums.
3. In File Explorer, use Extract All. Keep the folders together and double-click
   Install Vice Visor.cmd in the extracted folder. Use your usual Windows user.
   Setup needs the Windows .NET Framework 4 compiler and an internet connection.
4. When setup says Ready, open the Vice Visor shortcut and choose Play Vice Visor.
   In story mode, go to F10 > Spawn > E-Moto on foot in an open area.

Full setup and troubleshooting
https://github.com/jthmz/Vice-Visor/blob/main/docs/install.md

Release details, credits and full source
https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.4.4
""",
    "docs/desktop-updates.md": """# Updates and recovery

Close VODKA before updating. If updates are paused, follow the Resume row in the
full guide before you run setup. Keep your backups. For manual recovery, older
shortcuts and developer builds, use the full guide and source project.

https://github.com/jthmz/Vice-Visor/blob/main/docs/desktop-updates.md
""",
}


def package():
    # Ask only for the named files. Never include entire folders or glob results.
    raw = subprocess.check_output(
        ["git", "-c", "core.autocrlf=false", "archive", "--format=zip", RELEASE, "--", *INPUTS],
        cwd=ROOT,
    )
    with ZipFile(BytesIO(raw)) as source:
        files = {name: source.read(name) for name in INPUTS}
    files.update({name: text.encode("utf-8") for name, text in HELP.items()})
    out = BytesIO()
    with ZipFile(out, "w") as dest:
        for name, data in sorted(files.items()):
            # Store versioned inputs with fixed metadata. Verification compares
            # every byte including the central directory and any trailing data.
            entry = ZipInfo(NAME + "/" + name, date_time=(2026, 1, 1, 0, 0, 0))
            entry.create_system = 3
            entry.external_attr = 0o100644 << 16
            dest.writestr(entry, data)
    return out.getvalue()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    expected = package()
    if args.write:
        ARCHIVE.parent.mkdir(parents=True, exist_ok=True)
        with ARCHIVE.open("xb") as target:
            target.write(expected)
    if ARCHIVE.read_bytes() != expected:
        raise SystemExit("Unexpected installer contents. Do not distribute this ZIP.")
    print(f"{ARCHIVE.name}  {len(expected)} bytes  SHA-256 {sha256(expected).hexdigest()}")
