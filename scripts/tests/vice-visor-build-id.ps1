#requires -Version 5.1
# Byte fixtures only. No compiler, publisher key or game installation required.
$ErrorActionPreference = 'Stop'
$check = Join-Path $PSScriptRoot '..\Assert-ViceVisorBuildId.ps1'
$commit = '0123456789abcdef0123456789abcdef01234567'
$id = '0123456789ab-20261214010000'
$current = "VODKA-BUILD-ID:$id;"
$previous = 'VODKA-BUILD-ID:0123456789ab-20261214005959;'
$temp = Join-Path ([IO.Path]::GetTempPath()) ('visor-[pair]-' + [guid]::NewGuid().ToString('N'))
$runner = Join-Path $temp 'runner.bin'
$plugin = Join-Path $temp 'plugin.bin'

function Assert-PairRejected([string]$Reason, [string]$Head = $commit, [string]$Expected = $id) {
    try { & $check -Path $runner,$plugin -ExpectedBuildId $Expected -Commit $Head }
    catch {
        if ($_.Exception.Message -notmatch $Reason) { throw }
        return
    }
    throw "Expected pair rejection matching $Reason."
}

[void][IO.Directory]::CreateDirectory($temp)
try {
    # Split one marker at a buffer boundary. Repeated copies of the same ID are fine.
    [IO.File]::WriteAllText($runner, ([string][char]0 * 65532) + $current)
    [IO.File]::WriteAllText($plugin, $current + $current)
    & $check -Path $runner,$plugin -ExpectedBuildId $id -Commit $commit
    Assert-PairRejected 'commit prefix' -Head ('b' * 40)
    Assert-PairRejected 'commit prefix' -Expected ($id + 'x')
    [IO.File]::WriteAllText($plugin, 'VODKA-BUILD-ID:dev;')
    Assert-PairRejected 'Unexpected build ID.*plugin.bin'
    [IO.File]::WriteAllText($plugin, $current.TrimEnd(';'))
    Assert-PairRejected 'Missing build ID.*plugin.bin'
    [IO.File]::WriteAllText($plugin, $current + ('x' * 65536) + $previous)
    Assert-PairRejected 'Unexpected build ID.*plugin.bin'
    [IO.File]::WriteAllText($plugin, $previous)
    Assert-PairRejected 'Unexpected build ID.*plugin.bin'
    [IO.File]::WriteAllText($runner, $previous)
    Assert-PairRejected 'Unexpected build ID.*runner.bin'
    [IO.File]::WriteAllText($runner, '')
    Assert-PairRejected 'Missing build ID.*runner.bin'
} finally {
    [IO.File]::Delete($runner)
    [IO.File]::Delete($plugin)
    [IO.Directory]::Delete($temp)
}
Write-Output 'Vice Visor build ID checks passed.'
