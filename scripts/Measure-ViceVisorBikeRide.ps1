#requires -Version 5.1
# Summarize one model in one isolated runner log. Null means not measured.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][Alias('Path')][string]$LogPath,
    [Parameter(Mandatory)][ValidateSet('Light','Ultra','Volta','Ember','Arctic')][string]$Bike,
    [ValidateRange(1,4294967295)][long]$Generation
)
$ErrorActionPreference = 'Stop'
if (!(Test-Path -LiteralPath $LogPath -PathType Leaf)) { throw 'Supply one existing runner log file.' }

$confirmed = $null
$phases = @{}
$mounted = $probes = $interruptions = $starts = 0
$peak = $null
$counts = @{}
$shadows = @{}
$oldestPlane = $null
$reasons = @{}
$suspension = @{}
$visibleIds = @{}
$rideIds = @{}
$legacy = $false
$pattern = 'vodka: vodka build|E-Moto visible samples confirmed|E-Moto drawing interrupted|Ride test geometry|E-Moto suspension|E-Moto road shadow'
foreach ($hit in Select-String -LiteralPath $LogPath -Pattern $pattern) {
    $event = $hit.Matches[0].Value
    if ($event -eq 'vodka: vodka build') {
        if (++$starts -gt 1) { throw 'Multiple runner starts. Use one original log.' }
        continue
    }
    $row = @{}
    foreach ($field in [regex]::Matches($hit.Line, '\b(\w+)=("[^"]*"|\S+)')) {
        $row[$field.Groups[1].Value] = $field.Groups[2].Value.Trim('"')
    }
    if ($row.bike -ne $Bike) { continue }
    # Older shadow messages do not identify the rider or the spawn.
    if ($event -eq 'E-Moto road shadow' -and $row.mounted -ne 'true') { continue }
    if ($event -ne 'E-Moto suspension') {
        if ($row.generation -match '^[1-9]\d{0,9}$' -and [long]$row.generation -le 4294967295) {
            $rideIds[$row.generation] = $true
            if ($event -eq 'E-Moto visible samples confirmed') {
                $visibleIds[$row.generation] = $true
            }
            if ($Generation -and [long]$row.generation -ne $Generation) { continue }
        } elseif ($event -eq 'E-Moto visible samples confirmed' -or $row.ContainsKey('generation')) {
            throw 'Missing confirmation generation or invalid spawn ID.'
        } else {
            $legacy = $true
        }
    }
    switch ($event) {
        'E-Moto suspension' {
            # Measure the first full load cycle relative to the axles. Absolute
            # world heights would count a change of street grade as travel.
            if ($row.supported -ne 'true' -or $row.contact -ne 'true' -or
                $row.generation -notmatch '^[1-9]\d*$' -or $row.mounted -notin 'true','false') { continue }
            if (@('seat_z','front_z','rear_z','lift_mm' | Where-Object {
                $row[$_] -notmatch '^-?\d+(\.\d+)?([eE][+-]?\d+)?$'
            }).Count) { continue }
            $height = 1000 * ([double]$row.seat_z - ([double]$row.front_z + [double]$row.rear_z) / 2)
            if (!$suspension.ContainsKey($row.generation)) { $suspension[$row.generation] = @{} }
            $cycle = $suspension[$row.generation]
            if ($row.mounted -eq 'true') {
                if ($cycle.returned) { continue }
                $cycle.mounted = $true
                if ($null -eq $cycle.loaded -and [double]$row.lift_mm -le 1) {
                    $cycle.loaded = $height
                }
            } elseif (!$cycle.mounted) {
                $cycle.parked = $height
            } elseif ($null -ne $cycle.loaded) {
                $cycle.returned = $true
                $cycle.unloaded = $height
            }
        }
        'E-Moto visible samples confirmed' {
            $confirmed = $row.generation
            if ($row.mounted -eq 'true') {
                foreach ($phase in 'moving','burnout') {
                    if ($row[$phase] -in 'true','false') {
                        $phases[$phase] = $phases[$phase] -or ($row[$phase] -eq 'true')
                    }
                }
            }
        }
        'Ride test geometry' {
            $probes++
            if ($row.mounted -ne 'true') { continue }
            $mounted++
            foreach ($key in 'contact','plane','solo','measured_floor','street') {
                if ($row[$key] -in 'true','false') { $counts[$key] = [int]$counts[$key] + [int]($row[$key] -eq 'true') }
            }
            if ($row.plane -eq 'true' -and $row.plane_age_ms -match '^\d{1,9}$') {
                $oldestPlane = [math]::Max([int]$oldestPlane,[int]$row.plane_age_ms)
            }
            if ($row.speed_mps -match '^\d+(\.\d+)?([eE][+-]?\d+)?$') {
                $speed = [double]$row.speed_mps
                if ($speed -gt $peak) { $peak = $speed }
            }
        }
        'E-Moto road shadow' {
            if ($row.mode -in 'off','projected','sun only','ambient/no meter','ambient/no sun','ambient/no plane','ambient/angle or bounds') {
                $shadows[$row.mode]++
            }
        }
        'E-Moto drawing interrupted' {
            # The emitted count is a cumulative milestone, never add it to the preceding ones.
            $interruptions++
            $reason = if ($row.hint -match '^[a-z0-9 .,]{1,80}$') { $row.hint } else { 'unknown' }
            $reasons[$reason]++
        }
    }
}
if ($rideIds.Count -gt 1 -and (!$Generation -or $legacy)) {
    throw 'Multiple generations for this bike. Specify -Generation on a tagged log or use a separate ride for legacy data.'
}
if (!$confirmed -and $Generation -and $visibleIds.Count) { throw 'The requested generation was not confirmed for this bike.' }
if (!$confirmed) { throw 'No confirmed visible sample for this bike.' }
$cycle = $suspension[$confirmed]
[pscustomobject]@{
    Bike = $Bike
    Generation = [long]$confirmed
    MotionConfirmed = $phases.moving
    SeatDropMm = $(if ($null -ne $cycle.parked -and $null -ne $cycle.loaded) {
        [math]::Round($cycle.parked - $cycle.loaded, 1)
    })
    SeatReturnMm = $(if ($null -ne $cycle.unloaded -and $null -ne $cycle.loaded) {
        [math]::Round($cycle.unloaded - $cycle.loaded, 1)
    })
    BurnoutConfirmed = $phases.burnout
    MountedSamples = $(if ($probes) { $mounted })
    ContactSamples = $counts.contact
    PlaneSamples = $counts.plane
    FreshFloorSamples = $counts.measured_floor
    OldestPlaneMs = $oldestPlane
    ShadowModes = $(if ($shadows.Count) { $shadows })
    StreetFilterSamples = $counts.street
    SoloSamples = $counts.solo
    PeakSampledMph = $(if ($null -ne $peak) { [math]::Round($peak * 3600 / 1609.344, 1) })
    InterruptionLogEntries = $(if ($probes -or $interruptions) { $interruptions })
    EntriesByReason = $(if ($probes -or $interruptions) { $reasons })
}
