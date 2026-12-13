#requires -Version 5.1
<#
.SYNOPSIS
Run the same one-click installer as Install Vice Visor.cmd.
.PARAMETER CheckOnly
Check the local prerequisites without downloading or installing anything.
#>
[CmdletBinding()]
param([switch]$CheckOnly)

$ErrorActionPreference = 'Stop'
$installer = Join-Path (Split-Path -Parent $PSScriptRoot) 'Install Vice Visor.cmd'
if ($CheckOnly) { & $installer --check } else { & $installer --console }
if ($LASTEXITCODE -ne 0) { throw 'Vice Visor setup failed. See the message above and docs\install.md.' }
