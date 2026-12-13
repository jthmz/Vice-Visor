#requires -Version 5.1
<#
.SYNOPSIS
Record a bounded local CSV for tools/vice-recorder.html, or write a synthetic example.
.DESCRIPTION
Windows only for live sessions. Uses the selected process and system counters.
Optional NVIDIA samples are from device 0. Never prompts for elevation.
#>
[CmdletBinding(DefaultParameterSetName='Name')]
param(
    [Parameter(ParameterSetName='Name')]
    [ValidateNotNullOrEmpty()][string]$GameName = 'vodka',

    [Parameter(Mandatory, ParameterSetName='Id')]
    [ValidateRange(1, 2147483647)][int]$GameId,

    [Parameter(Mandatory, ParameterSetName='Demo')]
    [switch]$Demo,

    [ValidateRange(1, 240)][int]$Minutes = 120,
    [ValidateRange(2, 60)][int]$IntervalSeconds = 3,
    [switch]$SkipGpu,
    [ValidateNotNullOrEmpty()][string]$OutputDirectory = [Environment]::GetFolderPath('LocalApplicationData')
)

$ErrorActionPreference = 'Stop'
$provider = $null
$drive = $null
$fullPath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath(
    $OutputDirectory, [ref]$provider, [ref]$drive)
if ($provider.Name -ne 'FileSystem' -or $fullPath -match '^[\\/]{2}' -or
    $drive.DisplayRoot -match '^[\\/]{2}') {
    throw 'Choose an existing local folder for the CSV.'
}
$directory = Get-Item -LiteralPath $fullPath
if (!$directory.PSIsContainer) {
    throw 'Choose an existing local folder for the CSV.'
}
$demoMode = $PSCmdlet.ParameterSetName -eq 'Demo'
$prefix = if ($demoMode) { 'example' } else { 'session' }
$name = '{0}-{1}-{2}.csv' -f $prefix, (Get-Date -Format 'yyyyMMdd-HHmmss'), ([guid]::NewGuid().ToString('N').Substring(0,8))
$path = Join-Path $directory.FullName $name
$invariant = [Globalization.CultureInfo]::InvariantCulture
$header = 'Time,CPU_pct,AvailableRAM_MiB,FreeCommit_MiB,GamePrivate_MiB,GameWorkingSet_MiB,GPU_C,GPU_W,GPU_busy_pct,GPU_clock_MHz,GPU_used_MiB'
$game = $null
$file = $null
$writer = $null
$counters = @{}
$nvidia = $null
$rowCount = 0

function Read-SessionGpu {
    # Only launch the fixed vendor tool in the Windows system directory.
    $info = [Diagnostics.ProcessStartInfo]::new()
    $info.FileName = $nvidia
    $info.Arguments = '--query-gpu=temperature.gpu,power.draw,utilization.gpu,clocks.gr,memory.used --format=csv,noheader,nounits -i 0'
    $info.CreateNoWindow = $true
    $info.UseShellExecute = $false
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $child = [Diagnostics.Process]::Start($info)
    try {
        $read = $child.StandardOutput.ReadToEndAsync()
        $errors = $child.StandardError.ReadToEndAsync()
        if (!$child.WaitForExit(1500)) {
            $child.Kill()
            throw 'GPU query timed out.'
        }
        if ($child.ExitCode -ne 0 -or !$read.Wait(250)) { throw 'GPU query failed.' }
        $cells = $read.Result.Trim().Split(',')
        if ($cells.Length -ne 5) { throw 'Unexpected GPU output.' }
        foreach ($cell in $cells) {
            $number = $cell.Trim()
            if ($number -match '^\d{1,9}(\.\d{1,8})?$') { $number } else { 'N/A' }
        }
    } finally {
        $child.Dispose()
    }
}

function Get-SessionCounter([string]$Key) {
    $counter = $counters[$Key]
    if ($null -ne $counter) {
        try {
            if ($Key -eq 'cpu') {
                return [Math]::Min(100.0,[Math]::Max(0.0,[Math]::Round([double]$counter.NextValue(),1)))
            }
            return $counter.RawValue
        } catch {
            $counter.Dispose()
            $counters[$Key] = $null
        }
    }
}

function Format-SessionValue($Value) {
    if ($null -eq $Value) { return 'N/A' }
    return [Convert]::ToString($Value, $invariant)
}

try {
    if (!$demoMode) {
        if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) { throw 'Live recording requires Windows.' }
        if ($PSCmdlet.ParameterSetName -eq 'Id') {
            $game = Get-Process -Id $GameId -ErrorAction Stop
        } else {
            $exact = $GameName.Trim() -replace '\.exe$',''
            if (!$exact -or [WildcardPattern]::ContainsWildcardCharacters($exact)) { throw 'Use an exact process name without wildcards.' }
            $found = @(Get-Process -Name $exact -ErrorAction SilentlyContinue)
            if ($found.Count -ne 1) {
                foreach ($item in $found) { $item.Dispose() }
                throw 'Start one matching process or choose one by -GameId.'
            }
            $game = $found[0]
        }
        if ($game.HasExited) { throw 'That process already exited.' }
        foreach ($spec in @(
            @('cpu','Processor','% Processor Time','_Total'),
            @('available','Memory','Available MBytes',''),
            @('commit','Memory','Committed Bytes',''),
            @('limit','Memory','Commit Limit','')
        )) {
            try {
                $counter = [Diagnostics.PerformanceCounter]::new($spec[1],$spec[2],$spec[3],$true)
                $counters[$spec[0]] = $counter
                [void]$counter.NextValue()
            } catch {
                Write-Warning "Counter unavailable ($($spec[0])). Values may be missing."
            }
        }
        if (!$SkipGpu) {
            $candidate = Join-Path ([Environment]::SystemDirectory) 'nvidia-smi.exe'
            if (Test-Path -LiteralPath $candidate -PathType Leaf) { $nvidia = $candidate }
        }
    }

    $file = [IO.FileStream]::new($path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write,
        [IO.FileShare]::Read, 4096, [IO.FileOptions]::WriteThrough)
    $writer = [IO.StreamWriter]::new($file,[Text.UTF8Encoding]::new($false))
    $writer.WriteLine($header)
    $writer.Flush()
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $limitSeconds = $Minutes * 60
    $maxRows = if ($demoMode) { 121 } else { [Math]::Ceiling($limitSeconds / $IntervalSeconds) }
    $start = [DateTimeOffset]::Now.AddMinutes(-6)
    if (!$demoMode) {
        Write-Host "Recording to $path. Press Ctrl+C to stop."
        # Warm up the first CPU delta before writing a sample.
        if ($game.WaitForExit(500)) { throw 'The selected process ended before recording.' }
    }

    while ($rowCount -lt $maxRows -and $clock.Elapsed.TotalSeconds -lt $limitSeconds) {
        if ($demoMode) {
            $stamp = $start.AddSeconds($rowCount * 3)
            $w = [int](8 * [Math]::Sin($rowCount / 8.0))
            $b = [int](14 * [Math]::Exp(-[Math]::Pow(($rowCount - 87) / 7.0,2)))
            $values = @( (35+$w+$b), (24800-4*$rowCount-20*$w), (38000-4*$rowCount),
                (8400+4*$rowCount), (7700+4*$rowCount), (58+$w/4+$b/2), (170+3*$w+4*$b),
                (74+$w+$b), (2080+12*$w), (6600+4*$rowCount+20*$b) )
        } else {
            if ($game.HasExited) { break }
            $gpu = @('N/A','N/A','N/A','N/A','N/A')
            if ($nvidia) {
                try { $gpu = @(Read-SessionGpu) } catch {
                    Write-Warning 'GPU readings unavailable. Continuing with Windows counters.'
                    $nvidia = $null
                }
            }
            $game.Refresh()
            if ($game.HasExited -or $clock.Elapsed.TotalSeconds -ge $limitSeconds) { break }
            $stamp = [DateTimeOffset]::Now
            $limit = Get-SessionCounter 'limit'
            $commit = Get-SessionCounter 'commit'
            $free = if ($null -ne $limit -and $null -ne $commit) { [Math]::Max(0.0,[Math]::Round(($limit-$commit)/1MB)) }
            try {
                $privateMB = [Math]::Round($game.PrivateMemorySize64/1MB)
                $workingMB = [Math]::Round($game.WorkingSet64/1MB)
            } catch {
                if ($game.HasExited) { break }
                throw
            }
            $values = @((Get-SessionCounter 'cpu'), (Get-SessionCounter 'available'), $free, $privateMB, $workingMB) + $gpu
        }
        if ($values.Count -ne 10) { throw 'Unexpected sample width.' }
        $cells = foreach ($v in $values) { Format-SessionValue $v }
        $line = $stamp.ToString('o',$invariant) + ',' + ($cells -join ',')
        if ($line.Length -gt 510 -or $file.Position + $line.Length + 2 -gt 4MB) { throw 'Recording reached the file size limit.' }
        $writer.WriteLine($line)
        $writer.Flush()
        ++$rowCount
        if (!$demoMode) {
            $wait = [int][Math]::Min([double]$IntervalSeconds * 1000, [Math]::Max(0.0, ($limitSeconds - $clock.Elapsed.TotalSeconds) * 1000))
            if ($game.WaitForExit($wait)) { break }
        }
    }
} finally {
    try {
        if ($writer) { $writer.Dispose() }
    } finally {
        if ($file) { $file.Dispose() }
        if ($game) { $game.Dispose() }
        foreach ($counter in $counters.Values) { if ($counter) { $counter.Dispose() } }
    }
}
Write-Host "$rowCount samples written."
Write-Output $path
