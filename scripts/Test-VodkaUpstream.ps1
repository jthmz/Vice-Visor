#requires -Version 5.1
<#
.SYNOPSIS
Compare Vice Visor's reviewed VODKA base with the latest public stable tag.
.DESCRIPTION
Reads the runner manifest from disk and separately from HEAD. The conflict
preview uses committed HEAD only. GitHub metadata and public tag refs are
queried anonymously. Missing commits require -Fetch, which downloads only
into a disposable bare repository. No checkout, index update or build.
Requires Git with merge-tree --merge-base. A clean merge is not a play test.
.EXAMPLE
.\scripts\Test-VodkaUpstream.ps1 -Fetch -Json -RequireCurrent
Reports JSON and exits nonzero for a new release or a manifest mismatch.
Lookup errors and missing commits always fail. No credentials are needed.
#>
[CmdletBinding()]
param([switch]$Fetch, [switch]$Json, [switch]$RequireCurrent)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
# Change together only after a reviewed port. Never infer a base from HEAD's
# history: these vendor snapshots are integrated selectively.
$baseTag = 'v0.7.6'
$baseSha = '0f331e0875b1fec4acfb663a098a4d4bd7bc0fdc'
$upstream = 'https://github.com/skuza-oss/vodka.git'
$root = Split-Path -Parent $PSScriptRoot
$manifest = 'apps/larp/Cargo.toml'
$scope = '^(?:apps/|crates/|shaders/|third-party/|\.cargo/|Cargo\.(?:toml|lock)$|rust-toolchain\.toml$|scripts/get-runtimes\.ps1$)'
$report = [ordered]@{
    status = 'error'; baseTag = $baseTag; baseCommit = $baseSha
    sourceVersion = $null; sourceMatchesBase = $false
    head = $null; headVersion = $null; latestTag = $null; latestCommit = $null
    engineFilesChanged = $null; engineConflicts = $null
}

function Read-RunnerVersion([string]$Text) {
    $package = $false
    $value = $null
    foreach ($line in $Text -split '\r?\n') {
        if ($line -cmatch '^\s*\[') {
            $package = $line -cmatch '^\s*\[package\]\s*(?:#.*)?$'
        } elseif ($package -and $line -cmatch '^\s*version\s*=\s*"([^"]+)"\s*(?:#.*)?$') {
            if ($value) { throw 'Duplicate CLI version.' }
            $value = $Matches[1]
        }
    }
    if ($value -cnotmatch '^(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)$') {
        throw 'Missing or invalid CLI package version.'
    }
    return $value
}

# Use a child environment so Git cannot inherit an alternate index, a
# credential helper, tracing or a URL rewrite. Only fixed arguments and
# strictly validated tags / object IDs are passed to Git.
function Invoke-ReviewGit([string]$Directory, [string[]]$GitArgs, [int[]]$Allowed = @(0)) {
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = $gitExe
    $start.WorkingDirectory = $Directory
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $start.StandardOutputEncoding = [Text.Encoding]::UTF8
    foreach ($key in @($start.EnvironmentVariables.Keys)) {
        if ($key -like 'GIT_*') { $start.EnvironmentVariables.Remove($key) }
    }
    $start.EnvironmentVariables['GIT_CONFIG_NOSYSTEM'] = '1'
    $start.EnvironmentVariables['GIT_CONFIG_GLOBAL'] = $emptyConfig
    $start.EnvironmentVariables['GIT_TERMINAL_PROMPT'] = '0'
    $start.EnvironmentVariables['GIT_NO_LAZY_FETCH'] = '1'
    $start.EnvironmentVariables['GIT_OPTIONAL_LOCKS'] = '0'
    $start.Arguments = '-c credential.helper= -c http.followRedirects=false -c protocol.allow=never -c protocol.https.allow=always ' + ($GitArgs -join ' ')
    $p = [Diagnostics.Process]::Start($start)
    try {
        $stdout = $p.StandardOutput.ReadToEndAsync()
        $stderr = $p.StandardError.ReadToEndAsync()
        if (!$p.WaitForExit(120000)) { $p.Kill(); throw "Timed out running git $($GitArgs[0])." }
        if ($Allowed -notcontains $p.ExitCode) {
            throw "git $($GitArgs[0]) failed ($($p.ExitCode)). Check Git support, objects and network access."
        }
        return [pscustomobject]@{ Code = $p.ExitCode; Text = $stdout.Result.TrimEnd("`r","`n") }
    } finally { $p.Dispose() }
}

$tmp = $null
try {
    $gitExe = (Get-Command git -CommandType Application | Select-Object -First 1).Source
    $dir = [IO.Path]::Combine([IO.Path]::GetTempPath(), 'vice-upstream-' + [guid]::NewGuid().ToString('N'))
    if ([IO.Path]::GetFullPath($dir).StartsWith($root + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Use a temporary directory outside the checkout.'
    }
    $tmp = (New-Item -ItemType Directory -Path $dir).FullName
    $emptyConfig = Join-Path $tmp 'empty.gitconfig'
    [IO.File]::WriteAllText($emptyConfig, '')
    $report.sourceVersion = Read-RunnerVersion ([IO.File]::ReadAllText((Join-Path $root $manifest)))
    $report.sourceMatchesBase = ('v' + $report.sourceVersion) -ceq $baseTag
    $head = (Invoke-ReviewGit $root @('rev-parse','--verify','HEAD^{commit}')).Text
    if ($head -cnotmatch '^[0-9a-f]{40}$') { throw 'Expected a SHA-1 checkout.' }
    $report.head = $head
    $report.headVersion = Read-RunnerVersion (Invoke-ReviewGit $root @('show',"$head`:$manifest")).Text
    $objects = (Invoke-ReviewGit $root @('rev-parse','--path-format=absolute','--git-path','objects')).Text
    if ($objects -match '[\r\n]' -or ![IO.Directory]::Exists($objects)) { throw 'Missing local Git objects.' }
    $null = Invoke-ReviewGit $tmp @('init','--quiet','--bare','--template=')
    try {
        $latest = Invoke-RestMethod -Uri 'https://api.github.com/repos/skuza-oss/vodka/releases/latest' -UserAgent 'Vice-Visor-upstream-audit' -TimeoutSec 20 -MaximumRedirection 0
    } catch { throw 'GitHub stable lookup failed. Check network and anonymous API limits.' }
    if ($latest.draft -ne $false -or $latest.prerelease -ne $false -or
        $latest.tag_name -cnotmatch '^v(0|[1-9][0-9]{0,5})\.(0|[1-9][0-9]{0,5})\.(0|[1-9][0-9]{0,5})\z') {
        throw 'GitHub did not return a canonical stable VODKA tag.'
    }
    $tag = $report.latestTag = $latest.tag_name
    # target_commitish can be a branch. Resolve annotated and lightweight tags.
    $ref = "refs/tags/$tag"
    $refs = (Invoke-ReviewGit $tmp @('ls-remote','--exit-code','--tags',$upstream,$ref,"$ref^{}")).Text
    $sha = $null
    foreach ($line in $refs -split '\r?\n') {
        if ($line -cmatch '^([a-f0-9]{40})\t(.+)$') {
            if ($Matches[2] -ceq "$ref^{}") { $sha = $Matches[1]; break }
            if ($Matches[2] -ceq $ref) { $sha = $Matches[1] }
        }
    }
    if (!$sha) { throw 'Could not resolve the public VODKA tag.' }
    $report.latestCommit = $sha
    if ($tag -ceq $baseTag -and $sha -cne $baseSha) { throw 'Pinned VODKA tag has moved. Stop and review its provenance.' }
    if ([version]$tag.Substring(1) -lt [version]$baseTag.Substring(1)) { throw 'GitHub latest is older than the reviewed base.' }
    foreach ($id in @($baseSha,$sha) | Select-Object -Unique) {
        if ((Invoke-ReviewGit $root @('cat-file','-e',"$id^{commit}") @(0,1,128)).Code -eq 0) { continue }
        if (!$Fetch) { throw "Missing commit $id. Use -Fetch for an isolated temporary download." }
        $null = Invoke-ReviewGit $tmp @('fetch','--quiet','--no-tags','--no-write-fetch-head','--no-recurse-submodules','--no-auto-maintenance','--depth=1',$upstream,$id)
        $null = Invoke-ReviewGit $tmp @('cat-file','-e',"$id^{commit}")
    }
    # Make local objects visible only after the fetch. This keeps local refs
    # out of negotiation and works with a shallow Vice Visor checkout.
    [IO.File]::WriteAllText((Join-Path $tmp 'objects/info/alternates'), $objects + "`n", [Text.UTF8Encoding]::new($false))
    $changes = (Invoke-ReviewGit $tmp @('diff','--name-only','--no-renames','--no-ext-diff',$baseSha,$sha,'--')).Text
    $report.engineFilesChanged = @($changes -split '\r?\n' | Where-Object { $_ -cmatch $scope }).Count
    $merge = Invoke-ReviewGit $tmp @('merge-tree','--write-tree','--name-only','--no-messages',"--merge-base=$baseSha",$head,$sha) @(0,1)
    $lines = @($merge.Text -split '\r?\n')
    if ($lines[0] -cnotmatch '^[a-f0-9]{40}$' -or ($merge.Code -eq 1 -and $lines.Count -lt 2)) {
        throw 'Unexpected merge-tree output. Check Git support for --merge-base.'
    }
    $report.engineConflicts = @($lines | Select-Object -Skip 1 | Where-Object { $_ -cmatch $scope })
    $report.status = if (!$report.sourceMatchesBase -or ('v' + $report.headVersion) -cne $baseTag) {
        'manifest-mismatch'
    } elseif ($tag -cne $baseTag) { 'review-required' } else { 'current' }
} catch {
    $report.error = $_.Exception.Message
} finally {
    if ($tmp -and $tmp -ceq $dir) { Remove-Item -LiteralPath $tmp -Recurse -Force }
}
if ($Json) {
    $report | ConvertTo-Json -Depth 4 -Compress
} else {
    "VODKA $($report.status) | CLI $($report.sourceVersion) | committed CLI $($report.headVersion) at $($report.head)"
    "Reviewed $baseTag $baseSha | public stable $($report.latestTag) $($report.latestCommit)"
    if ($report.status -eq 'error') { "Error: $($report.error)" }
    else {
        "HEAD only, engine scope | $($report.engineFilesChanged) changed upstream paths | $($report.engineConflicts.Count) conflicts"
        $report.engineConflicts
    }
}
if ($report.status -eq 'error') { exit 1 }
if ($RequireCurrent -and $report.status -ne 'current') { exit 2 }
