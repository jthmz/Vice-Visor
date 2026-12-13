#requires -Version 5.1
<#
.SYNOPSIS
Run the Windows updater tests offline using only temporary files and a new test key.
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$sources = @(
    (Join-Path $root 'launcher\desktop\Updates.cs')
    (Join-Path $root 'launcher\desktop\tests\UpdateTests.cs')
)
foreach ($file in @($csc) + $sources) {
    if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing $file" }
}

$temp = (Resolve-Path -LiteralPath ([IO.Path]::GetTempPath())).ProviderPath
$name = 'ViceVisor-UpdateTests-' + [Guid]::NewGuid().ToString('N')
$expected = [IO.Path]::GetFullPath((Join-Path $temp $name))
$dir = (New-Item -ItemType Directory -Path $expected).FullName
try {
    $exe = Join-Path $dir 'UpdateTests.exe'
    & $csc /nologo /langversion:5 /platform:x64 /target:exe /optimize+ /out:$exe `
        /reference:System.Web.Extensions.dll /reference:System.Net.Http.dll @sources
    if ($LASTEXITCODE -ne 0) { throw 'Updater test compilation failed.' }
    & $exe
    if ($LASTEXITCODE -ne 0) { throw 'Updater tests failed.' }
} finally {
    # The harness only creates fixtures beside its temporary executable.
    $target = Get-Item -LiteralPath $dir
    if ($target.FullName -ne $expected -or $target.Name -ne $name -or
        ($target.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Unexpected test directory. Skipping cleanup.'
    }
    Remove-Item -LiteralPath $target.FullName -Recurse -Force
}
