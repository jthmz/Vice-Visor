#requires -Version 5.1
<#
.SYNOPSIS
Install manual-fit E-Moto data packs for regular Play and an existing Mandy profile.
.DESCRIPTION
Install the four original packs and, when supplied, the Arctic Leopard XE Pro R
pack. Each pack requires its checksum. No downloads or game files. Changed packs
are backed up under ViceVisor\backups. Re-run after setting up Mandy later.
Use only models you trust and have permission to use. A checksum verifies
integrity, not authorship. The game performs the full geometry checks at launch.
#>
[CmdletBinding(SupportsShouldProcess)]
param([Parameter(Mandatory)][ValidateNotNullOrEmpty()][string]$BikeDirectory)
$ErrorActionPreference = 'Stop'

function Assert-RidesIdle {
    if (Get-Process -Name vodka,larp,ViceVisor-Launch -ErrorAction SilentlyContinue) {
        throw 'Close VODKA and the Vice Visor dashboard before installing E-Moto.'
    }
}
function Assert-RidePath([string]$Path) {
    $full = [IO.Path]::GetFullPath($Path)
    if ($full.StartsWith('\\')) { throw 'Choose a local folder.' }
    while ($full) {
        try { $attributes = [IO.File]::GetAttributes($full) }
        catch [IO.FileNotFoundException], [IO.DirectoryNotFoundException] {
            $attributes = 0
        }
        if ($attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Linked path: $full" }
        $full = [IO.Path]::GetDirectoryName($full)
    }
}
function Get-RideDigest([string]$File) {
    (Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash
}

Assert-RidesIdle
$source = (Get-Item -LiteralPath $BikeDirectory -Force).FullName
$root = Join-Path $env:LOCALAPPDATA 'ViceVisor'
$profiles = @('runtime')
if ([IO.File]::Exists("$root\mandy-play\vice-visor-mandy.txt")) { $profiles += 'mandy-play' }
if (![IO.File]::Exists("$root\runtime\vice-visor-local.txt")) { throw 'Install regular Vice Visor first.' }
$models = @('light-bee-x','ultra-bee','volta-72','ember-mx','xe-pro-r')
$files = [ordered]@{}
for ($i = 0; $i -lt $models.Count; $i++) {
    $name = $models[$i] + '.vvbike'
    $path = Join-Path $source $name
    Assert-RidePath $path
    Assert-RidePath "$path.sha256"
    if ($models[$i] -eq 'xe-pro-r' -and !(Test-Path -LiteralPath $path) -and
        !(Test-Path -LiteralPath "$path.sha256")) { continue }
    if (![IO.File]::Exists($path) -or ![IO.File]::Exists("$path.sha256")) {
        throw "Expected both $name and its checksum."
    }
    $length = (Get-Item -LiteralPath $path).Length
    if ($length -lt 256 -or $length -gt (256 + 28*65535 + 2*144000) -or
        (Get-Item -LiteralPath "$path.sha256").Length -gt 70) { throw "Invalid size for $name or its checksum." }
    $bytes = [IO.File]::ReadAllBytes($path)
    if ([Text.Encoding]::ASCII.GetString($bytes, 0, 8) -cne 'VVBK0001' -or
        [BitConverter]::ToUInt32($bytes,8) -ne $length -or
        [BitConverter]::ToUInt32($bytes,12) -ne ($i + 1) -or
        ($models[$i] -eq 'xe-pro-r' -and [BitConverter]::ToUInt64($bytes,16) -ne 0x502184DCCEADEC47) -or
        [BitConverter]::ToUInt32($bytes,172) -ne 2) { throw "Expected the rideable manual-fit model for $name." }
    $hash = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes("$path.sha256")).Trim()
    if ($hash -notmatch '^[a-f0-9]{64}$' -or (Get-RideDigest $path) -ne $hash) {
        throw "Mismatched checksum for $name."
    }
    $files[$name] = $hash
    $files["$name.sha256"] = Get-RideDigest "$path.sha256"
}

$id = [guid]::NewGuid().ToString('N')
$backup = Join-Path $root "backups\e-moto-$id"
Assert-RidePath $backup
$changes = @()
foreach ($profile in $profiles) {
    $folder = "$root\$profile\e-moto"
    if (![IO.File]::Exists("$root\$profile\vodka.exe")) { throw "Repair $profile before installing." }
    foreach ($file in $files.Keys) {
        $dest = Join-Path $folder $file
        Assert-RidePath $dest
        if ([IO.Directory]::Exists($dest)) { throw "A folder occupies $dest." }
        $prior = $null
        if ([IO.File]::Exists($dest)) {
            if ((Get-RideDigest $dest) -eq $files[$file]) { continue }
            $prior = "$backup\$profile\$file"
        }
        $changes += [pscustomobject]@{ File=$file; Dest=$dest; Temp="$dest.$id.tmp"; Prior=$prior }
    }
}
if (!$changes.Count) { Write-Output "E-Moto already verified in $($profiles -join ', ')."; return }
if (!$PSCmdlet.ShouldProcess(($profiles -join ', '), "Install $($files.Count / 2) local E-Moto packs")) { return }
$applied = @()
try {
    foreach ($change in $changes) {
        [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($change.Dest))
        [IO.File]::Copy((Join-Path $source $change.File), $change.Temp, $false)
        if ((Get-RideDigest $change.Temp) -ne $files[$change.File]) { throw 'Pack changed during staging.' }
    }
    Assert-RidesIdle
    foreach ($change in $changes) {
        if ($change.Prior) {
            [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($change.Prior))
            [IO.File]::Replace($change.Temp, $change.Dest, $change.Prior)
        } else {
            [IO.File]::Move($change.Temp, $change.Dest)
        }
        $applied = @($change) + $applied
        if ((Get-RideDigest $change.Dest) -ne $files[$change.File]) { throw 'Installed checksum failed.' }
    }
} catch {
    foreach ($change in $applied) {
        if ($change.Prior) { [IO.File]::Copy($change.Prior, $change.Dest, $true) }
        else { [IO.File]::Delete($change.Dest) }
    }
    throw
} finally {
    foreach ($change in $changes) { if ([IO.File]::Exists($change.Temp)) { [IO.File]::Delete($change.Temp) } }
}
if ([IO.Directory]::Exists($backup)) { Write-Output "Previous files kept at $backup" }
Write-Output "E-Moto verified in $($profiles -join ', '). Open F10 > Spawn > E-Moto."
