#requires -Version 5.1
# Only the reviewed Studio 0.7.3 dependencies. Never stage the newer optional Frame Warp DLL.
[CmdletBinding()]
param([Parameter(Mandatory)][string]$CatalogText)
$members = [regex]::Matches($CatalogText, '(?m)^\s*new Member\("([a-zA-Z0-9._/-]+)",\s*"([A-Fa-f0-9]{64})"')
$studio = @($members | Where-Object { $_.Groups[1].Value -cne 'dlss/nvngx_latewarp.dll' })
if ($members.Count -ne 37 -or $studio.Count -ne 36) {
    throw 'The runtime catalog has changed. Review it before staging.'
}
$studio
