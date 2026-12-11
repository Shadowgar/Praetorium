function Resolve-DevPath([string]$Root, [string]$Path) {
    if (-not [IO.Path]::IsPathRooted($Path)) { $Path = Join-Path $Root $Path }
    if ($Path -notmatch '^[a-zA-Z]:[\\/]') { throw "Use a local drive path: $Path" }
    $full = [IO.Path]::GetFullPath($Path)
    if ($full -eq [IO.Path]::GetPathRoot($full)) { return $full }
    return $full.TrimEnd('\')
}

function Assert-SeparateDevPaths([string[]]$Paths) {
    foreach ($path in $Paths) {
        foreach ($other in $Paths) {
            if ($path.TrimEnd('\') -eq $other.TrimEnd('\')) { continue }
            if ($path.StartsWith($other.TrimEnd('\') + '\', [StringComparison]::OrdinalIgnoreCase)) {
                throw "Storage paths overlap: $path and $other"
            }
        }
        # Junctions and symlinks could redirect output or invalidate drive accounting.
        for ($ancestor = $path; $ancestor; $ancestor = Split-Path -Parent $ancestor) {
            $item = Get-Item -LiteralPath $ancestor -Force -ErrorAction SilentlyContinue
            if ($item -and ((-not $item.PSIsContainer) -or
                ($item.Attributes -band [IO.FileAttributes]::ReparsePoint))) {
                throw "Expected a plain storage directory: $ancestor"
            }
        }
    }
    if (($Paths | Sort-Object -Unique).Count -ne $Paths.Count) { throw 'Storage paths must be distinct.' }
}

function Get-DevCacheBytes([string]$Path, [long]$Limit = 80GB) {
    if (-not [IO.Directory]::Exists($Path)) { return 0L }
    $pending = [Collections.Generic.Stack[string]]::new()
    $pending.Push($Path)
    $bytes = 0L
    while ($pending.Count) {
        foreach ($item in Get-ChildItem -LiteralPath ($pending.Pop()) -Force -ErrorAction Stop) {
            if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { continue }
            if ($item.PSIsContainer) { $pending.Push($item.FullName) }
            else { $bytes += $item.Length }
            if ($bytes -gt $Limit) { return $bytes }
        }
    }
    return $bytes
}

function Warn-DevCacheSize([long]$Bytes, [string]$Path) {
    if ($Bytes -gt 80GB) { Write-Warning "Cargo target cache exceeds 80 GiB: $Path" }
}

function Add-DevStorageDemand([hashtable]$Demand, [string]$Path, [long]$Bytes) {
    $drive = [IO.Path]::GetPathRoot($Path)
    $Demand[$drive] = [long]$Demand[$drive] + $Bytes
}

function Get-DevFreeBytes([string]$Drive) {
    $info = [IO.DriveInfo]::new($Drive)
    if (-not $info.IsReady) { throw "Storage drive is unavailable: $Drive" }
    return $info.AvailableFreeSpace
}

function Assert-DevFreeSpace([hashtable]$Demand) {
    foreach ($drive in ($Demand.Keys | Sort-Object)) {
        $free = Get-DevFreeBytes $drive
        $needed = $Demand[$drive]
        $status = '{0} {1:N2} GiB free, {2:N2} GiB required including peak demand' -f $drive, ($free / 1GB), ($needed / 1GB)
        if ($free -lt $needed) { throw "Insufficient storage: $status" }
        Write-Host $status
    }
}

function Assert-DevExecutableIdle([string]$Path) {
    $name = [IO.Path]::GetFileNameWithoutExtension($Path)
    foreach ($process in Get-Process -Name $name -ErrorAction SilentlyContinue) {
        if (-not $process.HasExited -and (-not $process.Path -or $process.Path -eq $Path)) {
            throw "Close the running process before replacing $Path (PID $($process.Id))."
        }
    }
}

function Get-DevReleaseDemand([string]$Destination) {
    # Budget at least 2 GiB for the candidate, archive or package and receipts,
    # plus the actual byte size of an existing executable to preserve.
    $existing = Get-Item -LiteralPath $Destination -Force -ErrorAction SilentlyContinue
    return 2GB + [long]$existing.Length
}

function Get-DevReleaseIdentity([string]$Path, [string]$Version) {
    $file = Get-Item -LiteralPath $Path -Force -ErrorAction Stop
    if ($file.PSIsContainer -or ($file.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        $file.Length -le 0 -or $file.VersionInfo.FileVersion -ne $Version -or
        $file.VersionInfo.ProductVersion -ne $Version) {
        throw "Expected a nonempty Praetorium executable with file and product version $Version at $Path."
    }
    return @{
        SHA256 = (Get-FileHash -LiteralPath $Path).Hash
        Bytes = $file.Length
        FileVersion = $file.VersionInfo.FileVersion
        ProductVersion = $file.VersionInfo.ProductVersion
    }
}

function Publish-DevExecutable([string]$Source, [string]$Destination, [string]$Records,
    [hashtable]$Identity, [string]$Revision) {
    $folder = Split-Path -Parent $Destination
    $receipts = Join-Path $Records 'receipts'
    $rollback = Join-Path $Records 'rollback'
    $stamp = '{0:yyyyMMddTHHmmssZ}-{1}' -f [DateTime]::UtcNow, [guid]::NewGuid().ToString('N')
    $staged = Join-Path $folder ".Praetorium-$stamp.pending"
    $receipt = Join-Path $receipts "$stamp.json"
    $pendingReceipt = "$receipt.pending"
    $previous = $null
    $previousHash = $null
    $guard = $null
    Assert-SeparateDevPaths @($folder, $receipts, $rollback)
    Assert-DevExecutableIdle $Destination
    foreach ($path in @($folder, $receipts, $rollback)) { [IO.Directory]::CreateDirectory($path) | Out-Null }
    [IO.File]::Copy($Source, $staged)
    if ((Get-FileHash -LiteralPath $staged).Hash -ne $Identity.SHA256) {
        throw "Staged executable hash mismatch: $staged"
    }
    try {
        if ([IO.File]::Exists($Destination)) {
            $item = Get-Item -LiteralPath $Destination -Force
            if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
                throw "Executable destination is a reparse point: $Destination"
            }
            # Hold write access without sharing writes. This prevents a new image
            # open while allowing readers, the rollback copy and same-volume Replace.
            $share = [IO.FileShare]::Read -bor [IO.FileShare]::Delete
            $guard = [IO.File]::Open($Destination, 'Open', 'ReadWrite', $share)
            Assert-DevExecutableIdle $Destination
            $previous = Join-Path $rollback "Praetorium-$stamp.exe"
            $previousHash = (Get-FileHash -InputStream $guard).Hash
            [IO.File]::Copy($Destination, $previous)
            if ((Get-FileHash -LiteralPath $previous).Hash -ne $previousHash) {
                throw "Rollback executable hash mismatch: $previous"
            }
        }
        $record = @{
            Revision = $Revision; CargoExitCode = 0; Executable = $Destination
            SHA256 = $Identity.SHA256; Bytes = $Identity.Bytes
            FileVersion = $Identity.FileVersion; ProductVersion = $Identity.ProductVersion
            PreviousExecutable = $previous; PreviousSHA256 = $previousHash
            VerifiedUtc = [DateTime]::UtcNow.ToString('o')
        }
        $record | ConvertTo-Json | Set-Content -LiteralPath $pendingReceipt -Encoding UTF8
        if ($guard) { [IO.File]::Replace($staged, $Destination, [NullString]::Value) }
        else { [IO.File]::Move($staged, $Destination) }
        [IO.File]::Move($pendingReceipt, $receipt)
        Write-Host "Verified executable: $Destination"
        Write-Host "Build receipt: $receipt"
    } finally {
        if ($guard) { $guard.Dispose() }
    }
}

function Install-DevGameMedia([string]$Root, [string]$Destination) {
    $source = Join-Path $Root 'assets\game-media'
    $media = Join-Path $Destination 'game-media'
    Assert-SeparateDevPaths @($media)
    [IO.Directory]::CreateDirectory($media) | Out-Null
    foreach ($name in @('README.md', 'explorer_nx.png', 'krait_light.png')) {
        $original = Join-Path $source $name
        $target = Join-Path $media $name
        $hash = (Get-FileHash -LiteralPath $original).Hash
        $existing = Get-Item -LiteralPath $target -Force -ErrorAction SilentlyContinue
        if ($existing) {
            if ($existing.PSIsContainer -or ($existing.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                throw "Expected a plain game-media file: $target"
            }
            if ((Get-FileHash -LiteralPath $target).Hash -eq $hash) { continue }
        }
        $staged = Join-Path $media ('.pending-' + [guid]::NewGuid().ToString('N'))
        try {
            [IO.File]::Copy($original, $staged)
            if ((Get-FileHash -LiteralPath $staged).Hash -ne $hash) {
                throw "Staged game-media hash mismatch: $name"
            }
            if ($existing) { [IO.File]::Replace($staged, $target, [NullString]::Value) }
            else { [IO.File]::Move($staged, $target) }
        } finally {
            [IO.File]::Delete($staged)
        }
    }
    Write-Host "Verified game media: $media"
}

function New-DevReleasePackage([string]$Root, [string]$Dist, [string]$Executable, [string]$Version) {
    $folder = Split-Path -Parent $Executable
    $docSources = @('LICENSE', 'LICENSE-ADDITIONAL-TERMS.md', 'NAME-POLICY.md', 'README.md', 'NOTICE.md', 'docs\USER_GUIDE.md', 'docs\LICENSING.md', 'docs\UPSTREAM-ACKNOWLEDGMENTS.md', 'docs\PROFILE_MIGRATION.md', 'docs\THIRD-PARTY-LICENSES.txt')
    $files = @($Executable)
    foreach ($doc in $docSources) {
        $path = Join-Path $folder (Split-Path -Leaf $doc)
        Copy-Item -LiteralPath (Join-Path $Root $doc) -Destination $path -Force
        $files += $path
    }
    $fontLicense = Join-Path $folder 'Inter-LICENSE.txt'
    Copy-Item -LiteralPath (Join-Path $Root 'data\fonts\inter\LICENSE.txt') -Destination $fontLicense -Force
    $files += $fontLicense
    $zip = Join-Path $Dist "Praetorium-v$Version-windows-x64-$([guid]::NewGuid().ToString('N')).zip"
    Compress-Archive -LiteralPath $files -DestinationPath $zip
    Write-Host "Local development package: $zip"
}
