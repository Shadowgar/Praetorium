# Use the Phase 06 synthetic replay set beside the isolated candidate.
[CmdletBinding()]
param([string]$ReviewRoot = 'D:\PraetoriumTest\R12-06')
$ErrorActionPreference = 'Stop'
$candidate = Join-Path $ReviewRoot 'candidate'
if (-not (Test-Path -LiteralPath (Join-Path $candidate 'Praetorium.exe'))) {
    throw 'The isolated candidate executable is missing.'
}
$launchers = [ordered]@{
    None = 'docked'
    Active = 'docked'
    Proposed = 'mapping'
    Accepted = 'travel'
    Blocked = 'degraded'
    Paused = 'docked'
    Completed = 'docked'
}
# Use one synthetic identity for the read-only planner and workspace.
# Keep the earlier screenshot inputs untouched.
foreach ($source in ($launchers.Values | Sort-Object -Unique)) {
    $file = 'Journal.2026-12-10T180000.01.log'
    $journal = Join-Path $ReviewRoot "fixtures\$source\$file"
    $events = [IO.File]::ReadAllText($journal)
    if (-not $events.Contains('Mara Voss (Fixture)') -or $events -match '"FID": "(?!F1"|F2002A")') {
        throw "Expected the Phase 06 synthetic journal in $source."
    }
    $dir = Join-Path $candidate "objective-journals\$source"
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    [IO.File]::WriteAllText((Join-Path $dir $file), $events.Replace('F2002A','F1'))
}
foreach ($entry in $launchers.GetEnumerator()) {
    $name = $entry.Key
    $script = @'
@echo off
setlocal
set "PRAETORIUM_COCKPIT_TRACE="
set "PRAETORIUM_HOME=%~dp0objective-profiles\CASE-%RANDOM%-%RANDOM%"
if exist "%PRAETORIUM_HOME%" exit /b 1
mkdir "%PRAETORIUM_HOME%" || exit /b 1
>"%PRAETORIUM_HOME%\settings.json" echo {"ui_scale":1.0,"welcomed":true}
"%~dp0Praetorium.exe" --isolated --mute --journal-dir "%~dp0objective-journals\SOURCE" --page Dashboard --size 1440x960 --tab dashboard-r12-objective-CASE
'@
    $script = $script.Replace('SOURCE', $entry.Value).Replace('CASE', $name.ToLowerInvariant())
    $script | Set-Content -LiteralPath (Join-Path $candidate "Objective-$name.cmd") -Encoding Ascii
}
