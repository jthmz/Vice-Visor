#requires -Version 5.1
# Mirror SourceFetch and SourceBuild.Validate in launcher/desktop/SourceBuild.cs.
# By default use only committed files and attributes, as on a clean checkout.
param([switch]$WorktreeAttributes)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression.FileSystem
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$commit = git -C $root rev-parse --verify HEAD
if ($LASTEXITCODE -ne 0 -or $commit -cnotmatch '^[0-9a-f]{40}$') { throw 'Cannot resolve HEAD.' }
$prefix = "Vice-Visor-$commit/"
$archive = Join-Path ([IO.Path]::GetTempPath()) ("vice-source-" + [guid]::NewGuid().ToString('N') + '.zip')
$options = @()
if ($WorktreeAttributes) { $options += '--worktree-attributes' }

$required = @(
    '.larp-root', 'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.cargo/config.toml',
    'apps/larp/Cargo.toml', 'apps/larp/build.rs', 'apps/larp/src/main.rs',
    'e-moto/models/light-bee-x.vvbike', 'e-moto/models/ultra-bee.vvbike',
    'e-moto/models/volta-72.vvbike', 'e-moto/models/ember-mx.vvbike',
    'e-moto/models/xe-pro-r.vvbike',
    'crates/larp-hle/src/settings/visor.rs', 'shaders/replace/README.md',
    'crates/larp-hle/src/settings/menu/life/clothes.rs',
    'crates/larp-gpu/src/overlay/visor/motors/fleet.rs',
    'plugins/vice-visor/jason.hpp', 'plugins/vice-visor/jason_items.hpp', 'plugins/vice-visor/jason_layers.hpp',
    'plugins/vice-visor/mandy_items.hpp',
    'plugins/vice-visor/store_catalog.hpp',
    'plugins/vice-visor/quick_colors.hpp',
    'crates/larp-hle/src/settings/menu/life/shop.rs',
    'crates/larp-hle/src/settings/menu/life/store.rs',
    'plugins/vice-visor/spotlight.hpp', 'plugins/vice-visor/tests/spotlight_test.cpp',
    'plugins/vice-visor/photo_clock.hpp',
    'plugins/vice-visor/jason_looks.hpp', 'plugins/vice-visor/jason_stream.hpp', 'plugins/vice-visor/tests/jason_test.cpp',
    'plugins/vice-visor/story_cash.hpp', 'plugins/vice-visor/tests/story_cash_test.cpp',
    'plugins/vice-visor/marina.hpp', 'plugins/vice-visor/tests/marina_test.cpp',
    'plugins/vice-visor/rocket_flight.hpp', 'plugins/vice-visor/scooter_rocket.hpp',
    'plugins/vice-visor/scooter_jets.hpp', 'plugins/vice-visor/tests/rocket_flight_test.cpp',
    'plugins/vice-visor/rocket_road.hpp', 'plugins/vice-visor/scooter_road.hpp',
    'plugins/vice-visor/tests/rocket_road_test.cpp',
    'plugins/vice-visor/electric_drive.hpp', 'plugins/vice-visor/tests/electric_drive_test.cpp',
    'crates/larp-gpu/src/emoto/deck/jets.rs',
    'third-party/libdeflate-1.27/libdeflate.h', 'plugins/vice-visor/plugin.cpp',
    'scripts/build-vice-visor-plugin.ps1', 'launcher/desktop/SourceBuild.cs', 'launcher/ReleaseKey.xml',
    'LICENSE', 'UPSTREAM.md', 'third-party/kerosene/LICENSE', 'third-party/worldsmith/NOTICE.md',
    'third-party/kerosene/NOTICE.md', 'third-party/kerosene/landmarks.txt', 'scripts/generate_landmarks.py',
    'third-party/vise/LICENSE', 'third-party/vise/NOTICE.md',
    'third-party/vicehook/LICENSE', 'third-party/vicehook/LICENSE-nativedb', 'third-party/vicehook/NOTICE.md',
    'third-party/libdeflate-1.27/COPYING', 'third-party/opus-1.5.2/COPYING',
    'crates/larp-gpu/d3d12ma/LICENSE.txt', 'crates/larp-gpu/d3d12ma/NOTICES.txt'
)

# Reject a source model in Git even if export-ignore hides it from the ZIP.
# Only already declared runtime packs belong in the public source build.
$privateModel = '\.(glb|gltf|blend\d*|fbx|obj|stl|usd[azc]?|dae|ply|3ds|uasset|umap)(\.|$)'
$paths = git -C $root -c core.quotepath=false ls-tree -r --name-only $commit
if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect committed assets.' }
foreach ($path in $paths) {
    if ($path -match $privateModel -or ($path -match '\.vvbike(\.|$)' -and $path -cnotin $required)) {
        throw "Keep model sources and unlisted ride packs out of Git: $path"
    }
}

$zip = $null
try {
    git -C $root archive --format=zip "--prefix=$prefix" "--output=$archive" @options $commit
    if ($LASTEXITCODE -ne 0) { throw 'git archive failed.' }
    $bytes = (Get-Item -LiteralPath $archive).Length
    $zip = [IO.Compression.ZipFile]::OpenRead($archive)
    $count = $zip.Entries.Count
    if ($count -gt 8192) { throw "Source ZIP has $count entries, limit 8192." }
    $total = 0L
    foreach ($entry in $zip.Entries) {
        $name = $entry.FullName.Substring($prefix.Length)
        if ($name -match $privateModel -or ($name -match '\.vvbike(\.|$)' -and $name -cnotin $required)) {
            throw "Unexpected model in the setup ZIP: $name"
        }
        if ($name -match '^docs/art/.*\.(mp4|webm|mov)$') {
            throw "Website film in source ZIP: $name. Check export-ignore in .gitattributes."
        }
        if ($entry.Length -gt 32MB) { throw "Source entry exceeds 32 MiB: $name." }
        $total += $entry.Length
    }
    if ($bytes -gt 64MB) { throw "Source ZIP exceeds 64 MiB ($bytes bytes)." }
    if ($total -gt 384MB) { throw "Expanded source exceeds 384 MiB ($total bytes)." }
    foreach ($name in $required) {
        $item = $zip.GetEntry($prefix + $name)
        if (!$item -or $item.Length -eq 0) { throw "Missing or empty source entry: $name." }
    }
    Write-Output "Source ZIP $commit passed. $bytes bytes compressed, $total expanded, $count entries."
} finally {
    if ($zip) { $zip.Dispose() }
    [IO.File]::Delete($archive)
}
