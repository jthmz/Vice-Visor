#requires -Version 5.1
$ErrorActionPreference = 'Stop'
$measure = Join-Path $PSScriptRoot '..\Measure-ViceVisorBikeRide.ps1'
$log = [IO.Path]::GetTempFileName()
function Assert-RideRejected($reason) {
    try { & $measure -LogPath $log -Bike Light -Generation 7 | Out-Null }
    catch { if ($_.Exception.Message -match $reason) { return }; throw }
    throw "Expected rejection for $reason"
}
try {
    $visible = 'E-Moto visible samples confirmed bike=Light generation=7 mounted=true moving=true burnout=false'
    $interrupt = 'E-Moto drawing interrupted bike=Light hint="confirmation expired"'
    $rows = @(
        'INFO vodka: vodka build'
        'Ride test geometry bike=Ultra mounted=true contact=true plane=true solo=true speed_mps=99'
        'Ride test geometry bike=Light mounted=false contact=true plane=true solo=true speed_mps=50'
        'Ride test geometry bike=Light mounted=true contact=false plane=true solo=true speed_mps=10.0'
        $visible
        'E-Moto visible samples confirmed bike=Light generation=7 mounted=true moving=false burnout=true'
        "$interrupt count=1"
        "$interrupt count=2"
        "$interrupt count=4"
    )
    Set-Content -LiteralPath $log -Value $rows
    $r = & $measure -LogPath $log -Bike Light
    if ($r.Generation -ne 7 -or !$r.MotionConfirmed -or !$r.BurnoutConfirmed) { throw 'Lost a confirmed phase' }
    if ($r.MountedSamples -ne 1 -or $r.PeakSampledMph -ne 22.4 -or $r.ContactSamples -ne 0 -or
        $r.PlaneSamples -ne 1 -or $r.SoloSamples -ne 1) { throw 'Mixed geometry samples' }
    if ($r.InterruptionLogEntries -ne 3 -or $r.EntriesByReason['confirmation expired'] -ne 3) { throw 'Summed milestones' }
    Set-Content -LiteralPath $log -Value $visible
    $r = & $measure -LogPath $log -Bike Light -Generation 7
    if ($null -ne $r.MountedSamples -or $null -ne $r.PeakSampledMph -or $null -ne $r.InterruptionLogEntries -or
        $r.BurnoutConfirmed -ne $false) { throw 'Missing probe data must remain unknown' }
    Add-Content -LiteralPath $log -Value 'Ride test geometry bike=Light mounted=true speed_mps=0.0'
    $r = & $measure -LogPath $log -Bike Light
    if ($null -ne $r.SoloSamples -or $r.PeakSampledMph -ne 0 -or $r.InterruptionLogEntries -ne 0) { throw 'Missing field or zero speed' }
    $other = $visible.Replace('generation=7','generation=8')
    Add-Content -LiteralPath $log -Value $other
    Assert-RideRejected 'Multiple generations'
    Set-Content -LiteralPath $log -Value $other
    Assert-RideRejected 'requested generation'
    Set-Content -LiteralPath $log -Value ($rows + $rows)
    Assert-RideRejected 'Multiple runner starts'
    # A single recording may revisit either Bee. Do not silently mix the
    # earlier rider, an unconfirmed spawn or the other bike's shadows.
    Set-Content -LiteralPath $log -Value @(
        $visible
        $other
        'Ride test geometry bike=Light generation=8 mounted=true contact=false plane=false speed_mps=88'
        'E-Moto drawing interrupted bike=Light generation=8 hint="outside camera frustum"'
        'E-Moto road shadow bike=Light generation=8 mounted=true mode="off"'
        'Ride test geometry bike=Light generation=7 mounted=true contact=true plane=true measured_floor=true plane_age_ms=0 street=true speed_mps=4'
        'Ride test geometry bike=Light generation=7 mounted=true contact=true plane=true measured_floor=false plane_age_ms=31 street=false speed_mps=6'
        'E-Moto road shadow bike=Light generation=7 mounted=true mode="sun only"'
        'E-Moto road shadow bike=Light generation=7 mounted=false mode="projected"'
    )
    $r = & $measure -LogPath $log -Bike Light -Generation 7
    if ($r.MountedSamples -ne 2 -or $r.ContactSamples -ne 2 -or $r.OldestPlaneMs -ne 31 -or
        $r.FreshFloorSamples -ne 1 -or $r.StreetFilterSamples -ne 1 -or $r.PeakSampledMph -ne 13.4 -or
        $r.ShadowModes.Count -ne 1 -or $r.ShadowModes['sun only'] -ne 1 -or $r.InterruptionLogEntries -ne 0) {
        throw 'Mixed tagged ride records'
    }
    $r = & $measure -LogPath $log -Bike Light -Generation 8
    if ($r.MountedSamples -ne 1 -or $r.ContactSamples -ne 0 -or $null -ne $r.OldestPlaneMs -or
        $null -ne $r.FreshFloorSamples -or $r.InterruptionLogEntries -ne 1 -or $r.ShadowModes['off'] -ne 1) {
        throw 'Missing or misattributed second ride'
    }
    try { & $measure -LogPath $log -Bike Light | Out-Null; throw 'Mixed unselected generations' }
    catch { if ($_.Exception.Message -notmatch 'Multiple generations') { throw } }
    Add-Content -LiteralPath $log -Value 'Ride test geometry bike=Light mounted=true speed_mps=99'
    Assert-RideRejected 'Multiple generations'
    foreach ($bike in 'Light','Ultra','Volta','Ember','Arctic') {
        $spring = "E-Moto suspension bike=$bike generation=7 contact=true supported=true"
        Set-Content -LiteralPath $log -Value @(
            $visible.Replace('bike=Light',"bike=$bike")
            "$spring mounted=false lift_mm=85 seat_z=1.90 front_z=1.35 rear_z=1.31"
            "$spring mounted=true lift_mm=34 seat_z=1.88 front_z=1.35 rear_z=1.31"
            "$spring mounted=true lift_mm=0 seat_z=1.85 front_z=1.36 rear_z=1.32"
            "$spring mounted=false lift_mm=0 seat_z=2.32 front_z=1.83 rear_z=1.79"
            "$spring mounted=false lift_mm=93 seat_z=2.38 front_z=1.83 rear_z=1.79"
            "$spring mounted=false lift_mm=93 seat_z=NaN front_z=1.83 rear_z=1.79"
            $spring.Replace('generation=7','generation=8') + ' mounted=false lift_mm=89 seat_z=4 front_z=1 rear_z=1'
        )
        $r = & $measure -LogPath $log -Bike $bike
        if ($r.SeatDropMm -ne 60 -or $r.SeatReturnMm -ne 60) { throw "Incorrect suspension measurement for $bike" }
        Set-Content -LiteralPath $log -Value $visible.Replace('bike=Light',"bike=$bike")
        $r = & $measure -LogPath $log -Bike $bike
        if ($null -ne $r.SeatDropMm -or $null -ne $r.SeatReturnMm) { throw 'Missing suspension data counted' }
    }
} finally {
    [IO.File]::Delete($log)
}
Write-Output 'Bike ride reporting checks passed.'
