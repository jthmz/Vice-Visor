#requires -Version 5.1
# Offline installer checks only. No game, compiler, network or real bike assets.
$ErrorActionPreference = 'Stop'
$installer = Join-Path $PSScriptRoot '..\Install-ViceVisorEMoto.ps1'
$previousLocal = $env:LOCALAPPDATA
$temp = (Get-Item -LiteralPath ([IO.Path]::GetTempPath())).FullName
$leaf = 'vice-emoto-' + [guid]::NewGuid().ToString('N')
$sandbox = Join-Path $temp $leaf
$sourceDir = Join-Path $sandbox 'My pack'
$testRoot = Join-Path $sandbox 'ViceVisor'
$bikes = @('light-bee-x','ultra-bee','volta-72','ember-mx','xe-pro-r')

function Write-TestBike([int]$Index, [int]$Slot, [int]$Mode=2, [byte]$Revision=0, [switch]$WrongDonor) {
    # Header fixture for the installer, never a renderable model.
    $bytes = New-Object byte[] 256
    [Text.Encoding]::ASCII.GetBytes('VVBK0001').CopyTo($bytes,0)
    [BitConverter]::GetBytes([uint32]$bytes.Length).CopyTo($bytes,8)
    [BitConverter]::GetBytes([uint32]$Slot).CopyTo($bytes,12)
    $model = if ($Index -in 1,3,4 -and !$WrongDonor) { 0x502184DCCEADEC47 } else { 0x10D323D555AC74DB }
    [BitConverter]::GetBytes([uint64]$model).CopyTo($bytes,16)
    [BitConverter]::GetBytes([uint32]$Mode).CopyTo($bytes,172)
    $bytes[255] = $Revision
    $file = Join-Path $sourceDir ($bikes[$Index] + '.vvbike')
    [IO.File]::WriteAllBytes($file,$bytes)
    $digest = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
    [IO.File]::WriteAllText("$file.sha256",$digest,[Text.Encoding]::ASCII)
}

function Get-TestTree {
    $rows = foreach ($item in Get-ChildItem -LiteralPath $testRoot -Recurse -Force | Sort-Object FullName) {
        if ($item.PSIsContainer) { $item.FullName }
        else { $item.FullName + ' ' + (Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash }
    }
    $rows -join '|'
}

function Assert-TestRejection([string]$Expected) {
    $before = Get-TestTree
    $rejected = $false
    try { & $installer -BikeDirectory $sourceDir -Confirm:$false | Out-Null }
    catch {
        if ($_.Exception.Message -notmatch $Expected) { throw }
        $rejected = $true
    }
    if (!$rejected) { throw "Expected rejection matching $Expected" }
    if ((Get-TestTree) -cne $before) { throw "Partial changes after rejection matching $Expected" }
}

function Assert-TestProfile([string]$Profile) {
    $folder = "$testRoot\$Profile"
    foreach ($model in $bikes) {
        foreach ($ext in '.vvbike','.vvbike.sha256') {
            $expected = (Get-FileHash -LiteralPath "$sourceDir\$model$ext" -Algorithm SHA256).Hash
            $actual = (Get-FileHash -LiteralPath "$folder\e-moto\$model$ext" -Algorithm SHA256).Hash
            if ($actual -ne $expected) { throw "Wrong file in $Profile for $model$ext" }
        }
    }
    if ([IO.File]::ReadAllText("$folder\data\7952987A\saves\sample") -cne "$Profile save" -or
        [IO.File]::ReadAllText("$folder\e-moto\notes.txt") -cne "$Profile notes" -or
        [IO.File]::ReadAllText("$folder\vodka.exe") -cne "$Profile runner" -or
        (Test-Path -LiteralPath "$folder\e-moto\extra.txt")) { throw "Changed unrelated files in $Profile" }
}

if (Test-Path -LiteralPath $sandbox) { throw 'Test directory already exists.' }
[void][IO.Directory]::CreateDirectory($sandbox)
try {
    $env:LOCALAPPDATA = $sandbox
    [void][IO.Directory]::CreateDirectory($sourceDir)
    [IO.File]::WriteAllText("$sourceDir\extra.txt",'do not install')
    for ($i=0; $i -lt $bikes.Length; $i++) { Write-TestBike $i ($i+1) }

    foreach ($profile in 'runtime','mandy-play') {
        $dir = "$testRoot\$profile"
        [void][IO.Directory]::CreateDirectory("$dir\data\7952987A\saves")
        [void][IO.Directory]::CreateDirectory("$dir\e-moto")
        [IO.File]::WriteAllText("$dir\data\7952987A\saves\sample","$profile save")
        [IO.File]::WriteAllText("$dir\e-moto\notes.txt","$profile notes")
        if ($profile -eq 'runtime') {
            [IO.File]::WriteAllText("$dir\vice-visor-local.txt",'local')
        } else {
            [IO.File]::WriteAllText("$dir\vice-visor-mandy.txt",'mandy-v1')
            # Change the first model, then fail on the second profile.
            Write-TestBike 0 1 -Revision 1
            Assert-TestRejection 'Repair mandy-play'
        }
        [IO.File]::WriteAllText("$dir\vodka.exe","$profile runner")
        & $installer -BikeDirectory $sourceDir -Confirm:$false | Out-Null
        Assert-TestProfile $profile
        if ($profile -eq 'runtime' -and (Test-Path -LiteralPath "$testRoot\mandy-play")) {
            throw 'Installing into regular Play created an unrequested Mandy profile.'
        }
    }
    Assert-TestProfile 'runtime'
    $backup = @(Get-ChildItem -LiteralPath "$testRoot\backups" -Directory)
    if ($backup.Count -ne 1 -or [IO.File]::ReadAllBytes("$($backup[0].FullName)\runtime\light-bee-x.vvbike")[255] -ne 0) {
        throw 'Previous bike missing from backup.'
    }
    $installed = Get-TestTree
    & $installer -BikeDirectory $sourceDir -Confirm:$false | Out-Null
    if ((Get-TestTree) -cne $installed) { throw 'Repeat installation changed the profiles or backups.' }

    # An earlier valid change must remain unapplied if any model is invalid.
    Write-TestBike 0 1 -Revision 2
    Write-TestBike 3 2
    Assert-TestRejection 'manual-fit.*ember-mx'
    Write-TestBike 3 4 -Mode 0
    Assert-TestRejection 'manual-fit.*ember-mx'
    Write-TestBike 3 4
    [IO.File]::WriteAllText("$sourceDir\ember-mx.vvbike.sha256",('0' * 64))
    Assert-TestRejection 'checksum.*ember-mx'
    Write-TestBike 3 4
    $arctic = "$sourceDir\xe-pro-r.vvbike"
    Write-TestBike 4 4
    Assert-TestRejection 'manual-fit.*xe-pro-r'
    Write-TestBike 4 5 -WrongDonor
    Assert-TestRejection 'manual-fit.*xe-pro-r'
    Write-TestBike 4 5 -Mode 0
    Assert-TestRejection 'manual-fit.*xe-pro-r'
    Write-TestBike 4 5
    [IO.File]::WriteAllText("$arctic.sha256",('0' * 64))
    Assert-TestRejection 'checksum.*xe-pro-r'
    [IO.File]::Delete("$arctic.sha256")
    Assert-TestRejection 'both xe-pro-r'
    Write-TestBike 4 5
    [IO.File]::Delete($arctic)
    Assert-TestRejection 'both xe-pro-r'
    Write-TestBike 4 5
    & $installer -BikeDirectory $sourceDir -WhatIf | Out-Null
    if ((Get-TestTree) -cne $installed) { throw 'Dry run changed files.' }
    & $installer -BikeDirectory $sourceDir -Confirm:$false | Out-Null
    Assert-TestProfile 'runtime'
    Assert-TestProfile 'mandy-play'
    # Updating the original four must preserve a fifth pack already installed.
    [IO.File]::Delete($arctic)
    [IO.File]::Delete("$arctic.sha256")
    Write-TestBike 0 1 -Revision 3
    & $installer -BikeDirectory $sourceDir -Confirm:$false | Out-Null
    Write-TestBike 4 5
    Assert-TestProfile 'runtime'
    Assert-TestProfile 'mandy-play'
} finally {
    $env:LOCALAPPDATA = $previousLocal
    $target = Get-Item -LiteralPath $sandbox -Force
    if ($target.FullName -ne $sandbox -or $target.Name -ne $leaf -or
        ($target.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Unexpected test directory.' }
    Remove-Item -LiteralPath $target.FullName -Recurse -Force
}
Write-Output 'E-Moto installer checks passed for regular Play and Mandy.'
