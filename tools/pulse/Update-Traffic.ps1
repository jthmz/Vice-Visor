#requires -Version 5.1
# Maintainer only. Read the authenticated CLI's aggregate report, never credentials.
[CmdletBinding()]
param()
$ErrorActionPreference='Stop'
$path=Join-Path $PSScriptRoot '..\..\docs\pulse\traffic.json'
$raw=& gh api 'repos/jthmz/Vice-Visor/traffic/views?per=day'
if ($LASTEXITCODE -ne 0) { throw 'Could not retrieve repository views. Retaining the last snapshot.' }
$views=$raw | ConvertFrom-Json
function Confirm-Counts($item) {
    if ($null -eq $item.count -or $null -eq $item.uniques -or
        [int]$item.count -lt [int]$item.uniques -or [int]$item.uniques -lt 0) {
        throw 'Invalid traffic counts. Retaining the last snapshot.'
    }
}
Confirm-Counts $views
$previous=[datetimeoffset]::MinValue
$days=@(foreach ($entry in $views.views) {
    Confirm-Counts $entry
    $when=([datetimeoffset]$entry.timestamp).ToUniversalTime()
    if ($when -le $previous -or $when -gt [datetimeoffset]::UtcNow -or $when.TimeOfDay.Ticks -ne 0) {
        throw 'Invalid data window.'
    }
    $previous=$when
    [ordered]@{
        timestamp=$when.ToString('yyyy-MM-ddTHH:mm:ssZ')
        count=[int]$entry.count
        uniques=[int]$entry.uniques
    }
})
if ($days.Count -ne 14 -or $views.count -ne ($views.views | Measure-Object count -Sum).Sum) {
    throw 'Incomplete data. Retaining the last snapshot.'
}
$snapshot=[ordered]@{
    schema=1
    asOf=[datetimeoffset]::UtcNow.ToUnixTimeMilliseconds()
    count=[int]$views.count
    uniques=[int]$views.uniques
    views=$days
}
$output=ConvertTo-Json -InputObject $snapshot -Depth 4
[IO.File]::WriteAllText($path, $output.Replace("`r`n","`n")+"`n", [text.utf8encoding]::new($false))
Write-Output "Updated $path. Review the dates and totals before committing the snapshot."
