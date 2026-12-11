# Local commands only. No AI, polling, automatic rebuilds or workspace test defaults.
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true, Position=0)]
    [ValidateSet('Check','Test','Build','Run','Usage')]
    [string]$Action,
    [ValidateSet('nexus-app','nexus-ai','nexus-binds','nexus-data','nexus-eddn','nexus-galaxy','nexus-hud','nexus-journal','nexus-model','nexus-spansh','nexus-update','nexus-uplink')]
    [string]$Package = 'nexus-app',
    [string]$Filter = '',
    [switch]$AllPackageTests,
    [switch]$Lint,
    [switch]$Release,
    [switch]$PackageRelease,
    [string]$JournalDir = '',
    [string[]]$SessionLog = @(),
    [int]$Jobs = 4
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
function Get-CleanReleaseRevision {
    $revision = & git rev-parse --verify HEAD
    if ($LASTEXITCODE -ne 0 -or $revision -cnotmatch '^(?:[a-f0-9]{40}|[a-f0-9]{64})$') {
        throw 'Could not resolve Git HEAD for the Release receipt.'
    }
    $changes = & git status --porcelain=v1 --untracked-files=all --ignore-submodules=none
    if ($LASTEXITCODE -ne 0) { throw 'Could not check Git working tree status for Release.' }
    if ($changes) { throw 'Staged and packaged Release builds require a clean Git working tree.' }
    return $revision
}
if ($Jobs -lt 1 -or $Jobs -gt 32) { throw 'Jobs must be between 1 and 32.' }
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
. (Join-Path $PSScriptRoot 'Storage.ps1')
$previousTemp = $env:TEMP
$previousTmp = $env:TMP
$releaseLock = $null
Push-Location $root
try {
    if ($Action -eq 'Usage') {
        if (-not (Get-Command python -ErrorAction SilentlyContinue)) { throw 'Python 3.10+ is required for the local usage report.' }
        & python (Join-Path $PSScriptRoot 'usage.py') @SessionLog
        exit $LASTEXITCODE
    }
    if ($Action -eq 'Test' -and -not $Filter -and -not $AllPackageTests) {
        throw 'Select -Filter for a focused test, or explicitly choose -AllPackageTests.'
    }
    if ($Filter -and $AllPackageTests) { throw 'Choose either a filter or all package tests.' }
    if ($Action -eq 'Build' -and $Package -ne 'nexus-app') { throw 'Build produces the Praetorium application; use Check for another crate.' }
    if ($Action -ne 'Build' -and $Action -ne 'Run' -and $Release) { throw '-Release is supported only by Build and Run.' }
    if ($PackageRelease -and ($Action -ne 'Build' -or -not $Release)) { throw '-PackageRelease requires Build -Release.' }
    $PraetoriumStorageReserveGiB = @{}
    . (Join-Path $root 'tools\env.ps1')
    $target = if ($env:CARGO_TARGET_DIR) { Resolve-DevPath $root $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
    $scratch = if ($env:PRAETORIUM_TEST_ROOT) { Resolve-DevPath $root $env:PRAETORIUM_TEST_ROOT }
    $releaseRoot = if ($env:PRAETORIUM_RELEASE_ROOT) { Resolve-DevPath $root $env:PRAETORIUM_RELEASE_ROOT }
    $dist = Join-Path $root 'dist'
    $paths = @($target, $scratch, $releaseRoot, $dist) | Where-Object { $_ }
    Assert-SeparateDevPaths $paths
    $profile = if ($Release) { 'release' } else { 'debug' }
    $exe = Join-Path $target "$profile\Praetorium.exe"
    if ($Action -eq 'Run') {
        if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "No executable at $exe. Run Build explicitly first." }
        $launchArgs = @('--isolated','--mute')
        if ($JournalDir) {
            $source = (Resolve-Path -LiteralPath $JournalDir).Path
            if (-not (Test-Path -LiteralPath $source -PathType Container)) { throw 'JournalDir must be a directory.' }
            $launchArgs += @('--journal-dir',$source)
        }
        # Do not inherit a normal or previous profile into the isolated run.
        $previousHome = $env:PRAETORIUM_HOME
        try {
            Remove-Item Env:PRAETORIUM_HOME -ErrorAction SilentlyContinue
            if ($scratch) {
                [IO.Directory]::CreateDirectory($scratch) | Out-Null
                $env:TEMP = $env:TMP = $scratch
            }
            & $exe @launchArgs
            exit $LASTEXITCODE
        } finally {
            if ($null -ne $previousHome) { $env:PRAETORIUM_HOME = $previousHome }
            else { Remove-Item Env:PRAETORIUM_HOME -ErrorAction SilentlyContinue }
        }
    }
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Cargo is unavailable.' }
    $publish = $Action -eq 'Build' -and $Release -and ($releaseRoot -or $PackageRelease)
    $playable = if ($publish -and $releaseRoot) { Join-Path $releaseRoot 'release\Praetorium.exe' }
    $packageExe = if ($PackageRelease) { Join-Path $dist 'Praetorium\Praetorium.exe' }
    $demand = @{}
    foreach ($drive in $PraetoriumStorageReserveGiB.Keys) {
        $demand[$drive] = [long]$PraetoriumStorageReserveGiB[$drive] * 1GB
    }
    $peakTarget = if ($Release) { 50GB } else { 30GB }
    Add-DevStorageDemand $demand $target $peakTarget
    $tempPath = Resolve-DevPath $root ([IO.Path]::GetTempPath())
    if ($Action -eq 'Test' -and $scratch) { $tempPath = $scratch }
    Add-DevStorageDemand $demand $tempPath 5GB
    foreach ($destination in @($playable, $packageExe) | Where-Object { $_ }) {
        Add-DevStorageDemand $demand $destination (Get-DevReleaseDemand $destination)
        Assert-DevExecutableIdle $destination
    }
    if ($Action -eq 'Build') {
        Assert-SeparateDevPaths @((Split-Path -Parent $exe))
        Assert-DevExecutableIdle $exe
    }
    Assert-DevFreeSpace $demand
    Warn-DevCacheSize (Get-DevCacheBytes $target) $target
    if ($Action -eq 'Test' -and $scratch) {
        [IO.Directory]::CreateDirectory($scratch) | Out-Null
        $env:TEMP = $env:TMP = $scratch
    }
    $verb = switch ($Action) {
        'Check' { if ($Lint) { 'clippy' } else { 'check' } }
        'Test' { 'test' }
        'Build' { 'build' }
    }
    $cargoArgs = @('+1.100.0',$verb,'--locked','-p',$Package,'-j',"$Jobs",'--target-dir',$target)
    if ($Action -eq 'Build' -and $Release) { $cargoArgs += '--release' }
    if ($publish) { $cargoArgs += @('--bin','Praetorium','--message-format=json-render-diagnostics') }
    if ($Action -eq 'Test') {
        if ($Package -eq 'nexus-app') { $cargoArgs += @('--bin','Praetorium') }
        else { $cargoArgs += '--lib' }
        if ($Filter) { $cargoArgs += $Filter }
    }
    if ($Action -eq 'Check' -and $Lint) { $cargoArgs += @('--','-D','warnings') }
    $revision = if ($publish) { Get-CleanReleaseRevision } else { & git rev-parse HEAD }
    Write-Host "Revision: $revision; target: $target"
    Write-Host ('cargo ' + ($cargoArgs -join ' '))
    [System.Diagnostics.Process]::GetCurrentProcess().PriorityClass = 'BelowNormal'
    if (-not $publish) {
        & cargo @cargoArgs
        exit $LASTEXITCODE
    }
    $lockRoot = if ($releaseRoot) { $releaseRoot } else { $dist }
    [IO.Directory]::CreateDirectory($lockRoot) | Out-Null
    $releaseLock = [IO.File]::Open((Join-Path $lockRoot '.release.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
    $artifact = $null
    & cargo @cargoArgs | ForEach-Object {
        if ($_ -and $_.StartsWith('{')) {
            try { $message = $_ | ConvertFrom-Json -ErrorAction Stop }
            catch { Write-Host $_; return }
            if ($message.reason -eq 'compiler-artifact' -and $message.target.name -ceq 'Praetorium' -and $message.executable) {
                $artifact = Resolve-DevPath $root $message.executable
            }
            if ($message.reason -eq 'compiler-message' -and $message.message.rendered) {
                Write-Host $message.message.rendered -NoNewline
            }
        } else { Write-Host $_ }
    }
    $cargoExit = $LASTEXITCODE
    if ($cargoExit -ne 0) { exit $cargoExit }
    if ((Get-CleanReleaseRevision) -cne $revision) {
        throw 'Git HEAD changed during Cargo. Release staging was skipped.'
    }
    if ($artifact -ne $exe) { throw "Cargo did not report the expected Release executable at $exe." }
    $version = (Select-String -LiteralPath (Join-Path $root 'Cargo.toml') -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
    $identity = Get-DevReleaseIdentity $artifact $version
    if ($playable) {
        Install-DevGameMedia $root (Split-Path -Parent $playable)
        Publish-DevExecutable $artifact $playable (Join-Path $releaseRoot 'build-records') $identity $revision
    }
    if ($packageExe) {
        Publish-DevExecutable $artifact $packageExe (Join-Path $dist 'build-records') $identity $revision
        New-DevReleasePackage $root $dist $packageExe $version
    }
    exit $cargoExit
} finally {
    if ($releaseLock) { $releaseLock.Dispose() }
    $env:TEMP = $previousTemp
    $env:TMP = $previousTmp
    Pop-Location
}
