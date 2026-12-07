# gemini-dock Windows Installer (no admin required)
# Usage:
#   irm https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.ps1 | iex
# Optional version pin:
#   $env:GEMINI_DOCK_VERSION = "v0.2.0"; irm https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.ps1 | iex

$ErrorActionPreference = "Stop"

function Install-GeminiDock {
    $repo = "ihwiyun/gemini-dock"
    $assetName = "gemini-dock-windows-x86_64.exe"
    $version = if ($env:GEMINI_DOCK_VERSION) { $env:GEMINI_DOCK_VERSION.Trim() } else { "latest" }

    if ($version -eq "latest") {
        $baseUrl = "https://github.com/$repo/releases/latest/download"
    } else {
        $baseUrl = "https://github.com/$repo/releases/download/$version"
    }

    $binUrl = "$baseUrl/$assetName"
    $sumsUrl = "$baseUrl/SHA256SUMS.txt"

    # Ensure TLS 1.2 on Windows PowerShell 5.1
    try {
        [Net.ServicePointManager]::SecurityProtocol = `
            [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    } catch {
        # Ignore on newer .NET runtimes where TLS is managed by the OS
    }

    $installDir = Join-Path $env:LOCALAPPDATA "gemini-dock"
    $targetExe = Join-Path $installDir "gemini-dock.exe"
    $tempDir = Join-Path $env:TEMP ("gemini-dock-install-" + [Guid]::NewGuid().ToString("N"))

    New-Item -ItemType Directory -Path $tempDir -Force | Out-Null

    try {
        $tmpExe = Join-Path $tempDir $assetName
        $tmpSums = Join-Path $tempDir "SHA256SUMS.txt"

        Write-Host "Downloading $assetName ($version)..." -ForegroundColor Cyan
        Invoke-WebRequest -Uri $binUrl -OutFile $tmpExe -UseBasicParsing

        # Verify SHA256 checksum when SHA256SUMS.txt is published with the release
        $sumsAvailable = $false
        try {
            Invoke-WebRequest -Uri $sumsUrl -OutFile $tmpSums -UseBasicParsing
            $sumsAvailable = $true
        } catch {
            Write-Host "Note: SHA256SUMS.txt not found for this release; skipping checksum verification." -ForegroundColor Yellow
        }

        if ($sumsAvailable) {
            $expectedHash = $null
            foreach ($line in (Get-Content -LiteralPath $tmpSums)) {
                if ($line -match '^\s*([0-9a-fA-F]{64})\s+\*?(.+?)\s*$') {
                    $fileInSums = $Matches[2].Trim()
                    if ($fileInSums -eq $assetName -or $fileInSums.EndsWith("/$assetName")) {
                        $expectedHash = $Matches[1].ToLowerInvariant()
                        break
                    }
                }
            }

            if ($expectedHash) {
                $actualHash = (Get-FileHash -LiteralPath $tmpExe -Algorithm SHA256).Hash.ToLowerInvariant()
                if ($actualHash -ne $expectedHash) {
                    throw "SHA256 checksum mismatch for $assetName! Expected $expectedHash, got $actualHash."
                }
                Write-Host "SHA256 verified: $actualHash" -ForegroundColor Green
            } else {
                Write-Host "Note: No entry for $assetName in SHA256SUMS.txt; skipping checksum verification." -ForegroundColor Yellow
            }
        }

        New-Item -ItemType Directory -Path $installDir -Force | Out-Null
        Move-Item -LiteralPath $tmpExe -Destination $targetExe -Force

        # Ensure %LOCALAPPDATA%\gemini-dock is in the User PATH
        $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
        $entries = @()
        if ($userPath) {
            $entries = $userPath -split ';' | Where-Object { $_.Trim() -ne "" }
        }
        $normalizedInstall = $installDir.TrimEnd('\').ToLowerInvariant()
        $alreadyInPath = $false
        foreach ($entry in $entries) {
            if ($entry.Trim().TrimEnd('\').ToLowerInvariant() -eq $normalizedInstall) {
                $alreadyInPath = $true
                break
            }
        }

        if (-not $alreadyInPath) {
            $newUserPath = if ($entries.Count -gt 0) {
                ($entries -join ';') + ';' + $installDir
            } else {
                $installDir
            }
            [Environment]::SetEnvironmentVariable("Path", $newUserPath, "User")
            Write-Host "Added $installDir to your User PATH." -ForegroundColor Green
        }

        # Make available in the current PowerShell session right away
        if (-not (($env:Path -split ';') | Where-Object { $_.Trim().TrimEnd('\').ToLowerInvariant() -eq $normalizedInstall })) {
            $env:Path = "$installDir;$env:Path"
        }

        Write-Host ""
        Write-Host "Installed gemini-dock to $targetExe" -ForegroundColor Green
        Write-Host "Next: run 'gemini-dock' (open a new terminal if PATH refreshed) and press Alt+Space anytime." -ForegroundColor Cyan
    } finally {
        if (Test-Path -LiteralPath $tempDir) {
            Remove-Item -LiteralPath $tempDir -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

Install-GeminiDock
