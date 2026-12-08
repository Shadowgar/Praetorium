# Builds and packages a local Praetorium development copy, without publication or update signing.
#   powershell -ExecutionPolicy Bypass -File .\tools\build-release.ps1
$ErrorActionPreference = 'Stop'
& (Join-Path $PSScriptRoot 'dev\Dev.ps1') Build -Release -PackageRelease
exit $LASTEXITCODE
