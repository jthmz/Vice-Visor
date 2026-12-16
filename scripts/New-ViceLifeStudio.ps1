#requires -Version 5.1
<#
.SYNOPSIS
Stage an offline Vice Life Studio from a dashboard build or local preview and two verified ZIPs.
.DESCRIPTION
Run with VODKA closed. Uses the installed runtime files, a trusted local
runner and matching plugin, ViceHook 0.9.0, VISE 0.5.2 and Modmee 0.31.21.
Studio requires VODKA 0.7.3. A runner without its own engine label needs a
matching dashboard version stamp or the original signed 0.4.2 pair.
Creates a backup of normal story saves and settings, then a separate working
copy with no Life progress or Mandy swap. Nothing is downloaded or launched.
The new directory separates profiles. Native add-ons still run with your rights.
Start via a dedicated launch plan with LARP_DATA_DIR pointing to the returned
DataDirectory, LARP_MODS_DIR unset and the studio as working directory.
.PARAMETER ArchiveDirectory
Local folder with the original VISE runner bundle and Modmee release ZIP files.
.PARAMETER SaveSource
Optional saves folder, such as a pre-Mandy backup. Defaults to a snapshot
of the current saves. The studio always starts with the current settings.ini.
.PARAMETER BuildDirectory
The completed build folder under ViceVisor\builds. Take the runner, plugin and
shaders from this one build. No preinstalled Life preview is required.
.PARAMETER RuntimeDirectory
Optional folder for verified dependencies, bindings and the original ViceHook.
Defaults to preview if installed, otherwise the regular private or stock runtime.
.PARAMETER OutputDirectory
New directory under an existing local parent. Defaults to %LOCALAPPDATA%\ViceVisor\studio.
.PARAMETER StoryWardrobeCore
Optional trusted Modmee editor core with the Vice Visor Clothes shortcut.
Requires StoryWardrobeSHA256, BuildDirectory and a new OutputDirectory named
studio-story-* (or studio-life with -LifeStory). This stages a separate folder and backup only. It does not
activate a wardrobe or redirect the regular game's saves.
.PARAMETER StoryWardrobeSHA256
Expected 64-digit SHA-256 of StoryWardrobeCore from a verified build.
.PARAMETER LifeStory
Build a dedicated Vice Life profile with the in-game welcome. Requires a matching
runner and wardrobe core. The desktop launcher discovers studio-life beside studio.
.EXAMPLE
.\scripts\New-ViceLifeStudio.ps1 -ArchiveDirectory C:\Downloads -RunnerPath .\target\release\vodka.exe -PluginPath .\target\vice-visor\ViceVisor.asi
.EXAMPLE
.\scripts\New-ViceLifeStudio.ps1 -ArchiveDirectory C:\Downloads -BuildDirectory C:\Builds\MyViceVisor
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateNotNullOrEmpty()][string]$ArchiveDirectory,
    [Parameter(Mandatory,ParameterSetName='Pair')][ValidateNotNullOrEmpty()][string]$RunnerPath,
    [Parameter(Mandatory,ParameterSetName='Pair')][ValidateNotNullOrEmpty()][string]$PluginPath,
    [Parameter(Mandatory,ParameterSetName='Dashboard')][ValidateNotNullOrEmpty()][string]$BuildDirectory,
    [ValidateNotNullOrEmpty()][string]$RuntimeDirectory,
    [ValidateNotNullOrEmpty()][string]$SaveSource,
    [ValidateNotNullOrEmpty()][string]$OutputDirectory,
    [ValidateNotNullOrEmpty()][string]$StoryWardrobeCore,
    [ValidatePattern('\A[0-9a-fA-F]{64}\z')][string]$StoryWardrobeSHA256,
    [Parameter(ParameterSetName='Dashboard')][switch]$LifeStory
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($env:OS -ne 'Windows_NT') { throw 'Vice Life Studio requires Windows.' }
if ($PSBoundParameters.ContainsKey('StoryWardrobeCore') -xor $PSBoundParameters.ContainsKey('StoryWardrobeSHA256')) {
    throw 'Supply both -StoryWardrobeCore and -StoryWardrobeSHA256.'
}
if ($LifeStory -and !$StoryWardrobeCore) {
    throw 'A separate Vice Life needs the matching -StoryWardrobeCore and -StoryWardrobeSHA256.'
}
if ($StoryWardrobeCore -and ($PSCmdlet.ParameterSetName -ne 'Dashboard' -or (!$OutputDirectory -and !$LifeStory))) {
    throw 'Story wardrobe staging requires -BuildDirectory and an explicit -OutputDirectory named studio-story-*.'
}
Add-Type -AssemblyName System.IO.Compression

# Use literal filesystem paths throughout. Check each ancestor before walking
# into it, including the parents of new folders and the root of copied trees.
function Get-StudioPath([string]$Path) {
    $full = [IO.Path]::GetFullPath($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path))
    if ($full -notmatch '^[A-Za-z]:\\[^:]*$' -or $full -match '[. ](?:\\|$)') {
        throw "Use a regular local path without trailing dots or spaces: $Path"
    }
    if ($full.Length -eq 3) { throw 'Select a folder or file below the drive root.' }
    # Resolve short (8.3) names before comparing against protected roots.
    if (Test-Path -LiteralPath $full) { return (Get-Item -LiteralPath $full -Force).FullName.TrimEnd('\') }
    $leaf = [IO.Path]::GetFileName($full.TrimEnd('\'))
    $parentDir = [IO.Path]::GetDirectoryName($full.TrimEnd('\'))
    return [IO.Path]::Combine((Get-Item -LiteralPath $parentDir -Force).FullName, $leaf)
}

function Assert-StudioPath([string]$Path) {
    $Path = [IO.Path]::GetFullPath($Path)
    $current = [IO.Path]::GetPathRoot($Path)
    foreach ($name in $Path.Substring($current.Length).Split('\')) {
        if (!$name) { continue }
        $current = [IO.Path]::Combine($current, $name)
        if ([IO.File]::GetAttributes($current) -band [IO.FileAttributes]::ReparsePoint) {
            throw "Linked files and folders are not supported: $current"
        }
    }
}

function Test-StudioWithin([string]$Path, [string]$Root) {
    return $Path -eq $Root -or $Path.StartsWith($Root.TrimEnd('\') + '\', [StringComparison]::OrdinalIgnoreCase)
}

function Get-StudioHash([IO.Stream]$Stream) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try { return [BitConverter]::ToString($sha.ComputeHash($Stream)).Replace('-', '') }
    finally { $sha.Dispose() }
}

# Reject a swapped or pre-interior build before marking it as Studio-ready.
# This is a compatibility check only. Use your own trusted local binaries.
function Assert-StudioBuild([string]$Path, [bool]$Library) {
    $file = [IO.File]::OpenRead($Path)
    try {
        $reader = [IO.BinaryReader]::new($file)
        if ($reader.ReadUInt16() -ne 0x5A4D) { throw "Expected a Windows executable: $Path" }
        $file.Position = 60
        $file.Position = $reader.ReadUInt32()
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {
            throw "Expected an x64 Studio build: $Path"
        }
        $file.Position += 16
        if ([bool]($reader.ReadUInt16() -band 0x2000) -ne $Library) { throw "Wrong binary type: $Path" }
        $file.Position = 0
        $buffer = [byte[]]::new(65536)
        $tail = ''
        $hasSite = $false
        $hasStudio = $Library
        $hasStory = $Library -or !$StoryWardrobeCore
        $hasLife = $Library -or !$LifeStory
        while (($n = $file.Read($buffer, 0, $buffer.Length)) -gt 0) {
            $chunk = $tail + [Text.Encoding]::ASCII.GetString($buffer, 0, $n)
            $hasSite = $hasSite -or $chunk.Contains('ViceVisorLifeV2')
            $hasStudio = $hasStudio -or $chunk.Contains('VICE_VISOR_STUDIO')
            $hasStory = $hasStory -or $chunk.Contains('VICE_VISOR_STORY_EDITOR')
            $hasLife = $hasLife -or $chunk.Contains('VICE_VISOR_LIFE_STORY')
            if ($hasSite -and $hasStudio -and $hasStory -and $hasLife) { return }
            $tail = $chunk.Substring([Math]::Max(0, $chunk.Length - 32))
        }
        throw "Build lacks a required Vice Life or wardrobe interface: $Path"
    } finally { $file.Dispose() }
}

function Write-StudioFile([IO.Stream]$Stream, [string]$Target, [long]$Length) {
    $parent = [IO.Path]::GetDirectoryName($Target)
    [void][IO.Directory]::CreateDirectory($parent)
    Assert-StudioPath $parent
    $file = [IO.File]::Open($Target, 'CreateNew', 'ReadWrite', 'None')
    try {
        $Stream.CopyTo($file)
        if ($file.Length -ne $Length) { throw "Incomplete file: $Target" }
        $file.Position = 0
        return Get-StudioHash $file
    } finally { $file.Dispose() }
}

function Copy-StudioFile([string]$Source, [string]$Target, [string]$Expected = '', [long]$Max = 512MB) {
    Assert-StudioPath $Source
    $file = [IO.File]::OpenRead($Source)
    try {
        if ($file.Length -gt $Max) { throw "File too large: $Source" }
        $hash = Get-StudioHash $file
        if ($Expected -and $Expected -ne $hash) { throw "SHA-256 mismatch: $Source" }
        $file.Position = 0
        if ((Write-StudioFile $file $Target $file.Length) -ne $hash) { throw "Copy verification failed: $Target" }
        return $hash
    } finally { $file.Dispose() }
}

# Validate only the hash-checked staged copy. Match either ASCII or UTF-16LE
# bytes even if the event spans chunks or starts on an odd byte boundary.
function Assert-StoryWardrobeCore([string]$Path) {
    Assert-StudioPath $Path
    $file = [IO.File]::OpenRead($Path)
    try {
        if ($file.Length -lt 1 -or $file.Length -gt 32MB) { throw 'Invalid story wardrobe core size.' }
        $eventName = 'ViceVisor.Clothes.v1.'
        $wide = [Text.Encoding]::ASCII.GetString([Text.Encoding]::Unicode.GetBytes($eventName))
        $buffer = [byte[]]::new(65536)
        $tail = ''
        while (($n = $file.Read($buffer, 0, $buffer.Length)) -gt 0) {
            $chunk = $tail + [Text.Encoding]::ASCII.GetString($buffer, 0, $n)
            if ($chunk.Contains($eventName) -or $chunk.Contains($wide)) { return }
            $tail = $chunk.Substring([Math]::Max(0, $chunk.Length - $wide.Length + 1))
        }
        throw 'The selected editor core lacks the Vice Visor Clothes shortcut.'
    } finally { $file.Dispose() }
}

function Copy-StudioSaves([string]$Source, [string]$Target) {
    Assert-StudioPath $Source
    [void][IO.Directory]::CreateDirectory($Target)
    Assert-StudioPath $Target
    $count = 0
    foreach ($item in ([IO.DirectoryInfo]::new($Source)).GetFileSystemInfos()) {
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint -or $item.Name -match '[. ]$') {
            throw "Unsupported save path: $($item.FullName)"
        }
        $next = [IO.Path]::Combine($Target, $item.Name)
        if ($item -is [IO.DirectoryInfo]) {
            $count += Copy-StudioSaves $item.FullName $next
        } else {
            [void](Copy-StudioFile $item.FullName $next)
            $count++
        }
    }
    return $count
}

function Expand-StudioMembers([string]$Archive, [string]$Digest, [string]$Prefix, [hashtable]$Members) {
    Assert-StudioPath $Archive
    $file = [IO.File]::OpenRead($Archive)
    try {
        # Verify and read the same open file. No executable from the archive
        # runs during setup. Every output name comes from the local allowlist.
        if ($file.Length -gt 32MB -or (Get-StudioHash $file) -ne $Digest) {
            throw "Release archive SHA-256 mismatch: $Archive"
        }
        $file.Position = 0
        $zip = [IO.Compression.ZipArchive]::new($file, [IO.Compression.ZipArchiveMode]::Read, $true)
        try {
            foreach ($name in $Members.Keys) {
                $entries = @($zip.Entries | Where-Object { $_.FullName -ceq ($Prefix + $name) })
                if ($entries.Count -ne 1) { throw "Expected exactly one $name in $Archive" }
                $entry = $entries[0]
                if ($entry.Length -le 0 -or $entry.Length -gt 16MB -or
                    (($entry.ExternalAttributes -shr 16) -band 0xf000) -notin 0,0x8000 -or
                    ($entry.ExternalAttributes -band [IO.FileAttributes]::ReparsePoint)) {
                    throw "Invalid ZIP member: $name"
                }
                $stream = $entry.Open()
                try { [void](Write-StudioFile $stream ([IO.Path]::Combine($stage, $Members[$name])) $entry.Length) }
                finally { $stream.Dispose() }
            }
        } finally { $zip.Dispose() }
    } finally { $file.Dispose() }
}

function Copy-StudioRuntime {
    # Read the desktop launcher's full relative filenames and hashes as data.
    # Ignore every unlisted DLL, local mod, screenshot and log in the preview.
    $catalog = "$repo\launcher\desktop\RuntimeFiles.cs"
    Assert-StudioPath $catalog
    $members = [regex]::Matches([IO.File]::ReadAllText($catalog), '(?m)^\s*new Member\("([a-zA-Z0-9._/-]+)",\s*"([A-Fa-f0-9]{64})"')
    if ($members.Count -ne 36) { throw 'The runtime catalog has changed. Review it before staging.' }
    foreach ($member in $members) {
        $name = $member.Groups[1].Value.Replace('/', '\')
        if ($name -notmatch '^(?:(?:D3D12|dlss|dlss-int8|fsr|streamline|mfg|xess)\\(?:[\w-]+\\)*[\w.-]+|SDL3\.dll|sdl3-license\.txt)$' -or
            $name.EndsWith('.')) { throw "Unsafe runtime name: $name" }
        if ($name -match '^(dlss-int8\\|dlss\\nvngx_dlssd\.dll$)' -and ![IO.File]::Exists("$preview\$name")) { continue }
        [void](Copy-StudioFile "$preview\$name" "$stage\$name" $member.Groups[2].Value)
    }
    foreach ($name in 'bindings.ini','RTX40MFG-UI-layout.ini','RTX40MFG-UI.ini') {
        if ($name -eq 'bindings.ini' -or [IO.File]::Exists("$preview\$name")) {
            [void](Copy-StudioFile "$preview\$name" "$stage\$name")
        }
    }
    $shaders = 0
    foreach ($folder in 'shader-replace','shader-replace\nvidia-od') {
        if ($folder -like '*nvidia-od' -and ![IO.Directory]::Exists("$shaderBase\$folder")) { continue }
        Assert-StudioPath "$shaderBase\$folder"
        foreach ($source in [IO.Directory]::EnumerateFiles("$shaderBase\$folder")) {
            $name = [IO.Path]::GetFileName($source)
            if ($name -notmatch '^[0-9a-f]{16}\.(compute|vertex|pixel|mesh)\.(dxil|views|interface|cbvs|srvs|tsrvs|tuavs)$') { continue }
            [void](Copy-StudioFile $source "$stage\$folder\$name")
            if ($folder -eq 'shader-replace' -and $name.EndsWith('.dxil')) { $shaders++ }
        }
    }
    if (!$shaders) { throw 'No replacement shaders found in the selected build.' }
}

function Remove-StudioScratch([string]$Path, [string]$Parent) {
    if (![IO.Directory]::Exists($Path)) { return }
    $full = [IO.Path]::GetFullPath($Path)
    if ($full -ne [IO.Path]::Combine($Parent, ".studio-$id")) { throw "Unexpected staging path: $full" }
    Assert-StudioPath $full
    # Refuse links before descending. Delete only this run's private tree.
    $dirs = [Collections.Generic.List[string]]::new()
    $dirs.Add($full)
    for ($i = 0; $i -lt $dirs.Count; $i++) {
        foreach ($child in [IO.Directory]::EnumerateFileSystemEntries($dirs[$i])) {
            Assert-StudioPath $child
            if ([IO.Directory]::Exists($child)) { $dirs.Add($child) }
            else { [IO.File]::Delete($child) }
        }
    }
    $dirs.Reverse()
    foreach ($dir in $dirs) { [IO.Directory]::Delete($dir, $false) }
}

$repo = Get-StudioPath (Split-Path -Parent $PSScriptRoot)
$local = [Environment]::GetFolderPath('LocalApplicationData')
$desktop = "$local\ViceVisor"
$preview = if ($RuntimeDirectory) { Get-StudioPath $RuntimeDirectory }
    elseif ([IO.Directory]::Exists("$desktop\preview")) { "$desktop\preview" }
    elseif ([IO.File]::Exists("$desktop\runtime\vice-visor-local.txt")) { "$desktop\runtime" }
    else { "$local\AmericasLauncher\sources\vodka\target\release" }
$live = "$local\larp\data\7952987A"
$archives = Get-StudioPath $ArchiveDirectory
if ($PSCmdlet.ParameterSetName -eq 'Dashboard') {
    $shaderBase = Get-StudioPath $BuildDirectory
    $runner = "$shaderBase\vodka.exe"
    $plugin = "$shaderBase\mods\ViceVisor.asi"
} else {
    $runner = Get-StudioPath $RunnerPath
    $plugin = Get-StudioPath $PluginPath
    $shaderBase = "$desktop\preview"
    if (![IO.Directory]::Exists("$shaderBase\shader-replace")) {
        throw 'Use -BuildDirectory with a dashboard build, or install the matching preview shaders first.'
    }
}
$saves = if ($SaveSource) { Get-StudioPath $SaveSource } else { "$live\saves" }
$destination = if ($OutputDirectory) { Get-StudioPath $OutputDirectory } elseif ($LifeStory) { "$desktop\studio-life" } else { "$desktop\studio" }
$parent = [IO.Path]::GetDirectoryName($destination)
if (([IO.Path]::GetFileName($destination) -eq 'studio-life') -xor $LifeStory.IsPresent) {
    throw 'The studio-life folder is reserved for a dedicated -LifeStory installation.'
}
if ($StoryWardrobeCore) {
    if ((!$LifeStory -and [IO.Path]::GetFileName($destination) -notmatch '\Astudio-story-[A-Za-z0-9_-]+\z') -or
        (Test-StudioWithin $destination $preview) -or (Test-StudioWithin $destination $shaderBase)) {
        throw 'Choose a separate studio-story-* folder or the dedicated studio-life folder outside the runtime and build directories.'
    }
    $wardrobe = Get-StudioPath $StoryWardrobeCore
    Assert-StudioPath $wardrobe
}
if (!$parent -or ![IO.Directory]::Exists($parent)) { throw 'Choose a new folder under an existing local directory.' }
foreach ($p in $parent,$desktop,$preview,$live,$archives,$runner,$plugin,$saves,"$shaderBase\shader-replace") { Assert-StudioPath $p }
if (![IO.Directory]::Exists("$saves\0009000000000001\00000000-0000-0000-0000-00007952987a")) {
    throw 'SaveSource must be the VODKA saves directory for title 7952987A, not a parent folder or individual slot.'
}
foreach ($root in @($repo, "$local\larp", "$local\AmericasLauncher", $archives, $saves)) {
    if (Test-StudioWithin $destination $root) { throw "Choose a studio outside $root" }
}
if ((Test-StudioWithin $destination $desktop) -and
    ($parent -ne $desktop -or [IO.Path]::GetFileName($destination) -notmatch '^studio(?:[-_][\w-]+)?$')) {
    throw 'Within ViceVisor, use studio or a new studio-* sibling.'
}
if ($OutputDirectory -and [IO.File]::Exists("$local\AmericasLauncher\config.json")) {
    $config = Get-Content -LiteralPath "$local\AmericasLauncher\config.json" -Raw | ConvertFrom-Json
    $game = [IO.Path]::Combine($config.GameFolder, $config.GameExe)
    $gameDir = Get-StudioPath ([IO.Path]::GetDirectoryName($game))
    if (Test-StudioWithin $destination $gameDir) { throw 'Choose a studio outside the game folder.' }
}
if (Test-Path -LiteralPath $destination) { throw "Destination already exists: $destination" }
$id = [guid]::NewGuid().ToString('N')
$stage = [IO.Path]::Combine($parent, ".studio-$id")
$backups = "$desktop\backups"
$snapshot = "$backups\.studio-$id"
$backup = "$backups\before-studio-$(Get-Date -Format yyyyMMdd-HHmmss)-$id"
$data = 'data\7952987A'
$lock = [Threading.Mutex]::new($false, 'Local\ViceVisor.OfflineLaunch')
$held = $false
try {
    try { $held = $lock.WaitOne(0) } catch [Threading.AbandonedMutexException] { $held = $true }
    if (!$held -or (Get-Process -Name vodka -ErrorAction SilentlyContinue)) { throw 'Close VODKA before staging the studio.' }
    [void][IO.Directory]::CreateDirectory($backups)
    Assert-StudioPath $backups
    if ((Test-Path -LiteralPath $stage) -or (Test-Path -LiteralPath $snapshot)) { throw 'Staging name collision.' }
    [void][IO.Directory]::CreateDirectory($stage)
    try {
        # GitHub release asset digests for letilav0/VISE v0.5.2 and
        # Modmee/modmee-character-editor v0.31.21. Skip VISE's ViceHook shim,
        # installer, trainer, input plugin and optional Luau environment.
        $bundle = 'VISE-Runner-Bundle-0.5.2-windows-x64'
        $vise = @{}
        foreach ($file in 'vise_core.dll','xinput1_4.dll','vise.ini','profiles/1.0.2.1.json','profiles/natives.1.0.2.1.json','licenses/VISE.txt') {
            $vise[$file] = $file
        }
        Expand-StudioMembers "$archives\$bundle.zip" '715C8F97E31BFD4DB2AE50A44C9996AB4CDF128B8E2601503694243EA89FEF4E' "$bundle/" $vise
        $modmee = @{}
        foreach ($file in 'modmee.asi','modmee_core/modmee_core.dll','modmee_controls_default.txt',
            'modmee_controls_default_072b3ff4.txt','modmee_language.example.tsv','modmee_people.txt','modmee_src_shape.txt') {
            $modmee["plugins/$file"] = "plugins/$file"
        }
        foreach ($file in 'LICENSE','NOTICE.md','NOTICE-wardrobe.md','NOTICE-Z-ROX.md') {
            $modmee[$file] = "licenses/Modmee/$file"
        }
        # Substitute only the core. All loader files and defaults still come
        # from the pinned archive, never from an existing editor profile.
        if ($StoryWardrobeCore) { $modmee.Remove('plugins/modmee_core/modmee_core.dll') }
        Expand-StudioMembers "$archives\ModmeeCharacterEditor-0.31.21.zip" 'F197BF17DCD0DE3AF202C95D06BD4AAE7BCA78D8473840C0BE33B07E6E475F9A' '' $modmee
        if ($StoryWardrobeCore) {
            $core = "$stage\plugins\modmee_core\modmee_core.dll"
            $coreHash = Copy-StudioFile $wardrobe $core $StoryWardrobeSHA256 32MB
            Assert-StoryWardrobeCore $core
            $profileId = if ($LifeStory) { 'life-v1' } else { 'regular-v1' }
            [IO.File]::WriteAllLines("$stage\vice-visor-wardrobe.txt", [string[]]@($profileId,$coreHash), [Text.Encoding]::ASCII)
        }
        Copy-StudioRuntime
        [void](Copy-StudioFile "$preview\mods\ViceHook.dll" "$stage\mods\ViceHook.dll" '09A195F4CA558CF93AC284F2EFB161A5BD6958C11A4FDE89C2E689F049151541')
        $exeHash = Copy-StudioFile $runner "$stage\vodka.exe" '' 128MB
        $asiHash = Copy-StudioFile $plugin "$stage\mods\ViceVisor.asi" '' 32MB
        Assert-StudioBuild "$stage\vodka.exe" $false
        Assert-StudioBuild "$stage\mods\ViceVisor.asi" $true
        $engine = & "$PSScriptRoot\Get-ViceVisorEngine.ps1" -Studio -RunnerPath "$stage\vodka.exe" -PluginPath "$stage\mods\ViceVisor.asi" -OriginalDirectory ([IO.Path]::GetDirectoryName($runner))

        $count = Copy-StudioSaves "$live\saves" "$snapshot\saves"
        if (!$count) { throw 'No story saves found to back up.' }
        if ([IO.Directory]::Exists("$live\saves.old")) {
            [void](Copy-StudioSaves "$live\saves.old" "$snapshot\saves.old")
        }
        [void](Copy-StudioFile "$live\settings.ini" "$snapshot\settings.ini")
        Assert-StudioPath $snapshot
        [IO.Directory]::Move($snapshot, $backup)
        if (!$SaveSource) { $saves = "$backup\saves" }
        $seedCount = Copy-StudioSaves $saves "$stage\$data\saves"
        if (!$seedCount) { throw 'The selected saves folder is empty.' }
        [void](Copy-StudioFile "$backup\settings.ini" "$stage\$data\settings.ini")
        [IO.File]::WriteAllLines("$stage\engine-version.txt", [string[]]@($engine,$exeHash,$asiHash), [Text.Encoding]::ASCII)

        if (Get-Process -Name vodka -ErrorAction SilentlyContinue) { throw 'VODKA started while staging. Please retry after closing it.' }
        Assert-StudioPath $stage
        [IO.Directory]::Move($stage, $destination)
        [pscustomobject]@{
            Studio = $destination
            DataDirectory = "$destination\data"
            Backup = $backup
            SaveFiles = $seedCount
            RunnerSHA256 = $exeHash
            PluginSHA256 = $asiHash
        }
    } finally {
        Remove-StudioScratch $stage $parent
        Remove-StudioScratch $snapshot $backups
    }
} finally {
    if ($held) { $lock.ReleaseMutex() }
    $lock.Dispose()
}
