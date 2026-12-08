# gemini-dock Windows Installer (no admin required)
# Usage:
#   irm https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.ps1 | iex
# Optional version pin:
#   $env:GEMINI_DOCK_VERSION = "v0.1.0"; irm https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.ps1 | iex
# Optional skip Desktop shortcut:
#   $env:GEMINI_DOCK_NO_DESKTOP_SHORTCUT = "1"
# Optional allow unverified install if SHA256SUMS.txt is unavailable (not recommended):
#   $env:GEMINI_DOCK_ALLOW_UNVERIFIED = "1"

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

    $prevProgressPreference = $ProgressPreference
    $ProgressPreference = "SilentlyContinue"
    New-Item -ItemType Directory -Path $tempDir -Force | Out-Null

    try {
        $tmpExe = Join-Path $tempDir $assetName
        $tmpSums = Join-Path $tempDir "SHA256SUMS.txt"

        Write-Host "Downloading $assetName ($version)..." -ForegroundColor Cyan
        Invoke-WebRequest -Uri $binUrl -OutFile $tmpExe -UseBasicParsing

        # Verify SHA256 checksum (fail closed unless GEMINI_DOCK_ALLOW_UNVERIFIED=1)
        $allowUnverified = ($env:GEMINI_DOCK_ALLOW_UNVERIFIED -eq "1")
        $sumsAvailable = $false
        try {
            Invoke-WebRequest -Uri $sumsUrl -OutFile $tmpSums -UseBasicParsing
            $sumsAvailable = $true
        } catch {
            if ($allowUnverified) {
                Write-Host "Warning: SHA256SUMS.txt could not be downloaded; continuing unverified because GEMINI_DOCK_ALLOW_UNVERIFIED=1 is set." -ForegroundColor Yellow
            } else {
                throw "Failed to download SHA256SUMS.txt from $sumsUrl. Refusing to install an unverified binary (set `$env:GEMINI_DOCK_ALLOW_UNVERIFIED='1' to override)."
            }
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
            } elseif ($allowUnverified) {
                Write-Host "Warning: No entry for $assetName in SHA256SUMS.txt; continuing unverified because GEMINI_DOCK_ALLOW_UNVERIFIED=1 is set." -ForegroundColor Yellow
            } else {
                throw "No checksum entry for $assetName found in SHA256SUMS.txt. Refusing to install an unverified binary (set `$env:GEMINI_DOCK_ALLOW_UNVERIFIED='1' to override)."
            }
        }

        if (Get-Process -Name "gemini-dock" -ErrorAction SilentlyContinue) {
            Write-Host ""
            Write-Host "gemini-dock is currently running and cannot be replaced while open." -ForegroundColor Yellow
            Write-Host "Please close gemini-dock first, then re-run this installer to finish installing." -ForegroundColor Cyan
            throw "Cannot overwrite $targetExe while gemini-dock is running. Close gemini-dock and try again."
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

        # Create Start Menu & Desktop launcher shortcuts (best-effort)
        $shortcutDesc = "gemini-dock $([char]0x2014) Lightweight pure-Rust AI sidebar"
        $startMenuShortcut = $null
        $desktopShortcut = $null
        try {
            $wshShell = New-Object -ComObject WScript.Shell

            $startMenuDir = [Environment]::GetFolderPath("Programs")
            if (-not [string]::IsNullOrWhiteSpace($startMenuDir)) {
                New-Item -ItemType Directory -Path $startMenuDir -Force | Out-Null
                $startMenuPath = Join-Path $startMenuDir "gemini-dock.lnk"
                $shortcut = $wshShell.CreateShortcut($startMenuPath)
                $shortcut.TargetPath = $targetExe
                $shortcut.WorkingDirectory = $env:USERPROFILE
                $shortcut.IconLocation = "$targetExe,0"
                $shortcut.Description = $shortcutDesc
                $shortcut.Save()
                $startMenuShortcut = $startMenuPath
            }

            if ($env:GEMINI_DOCK_NO_DESKTOP_SHORTCUT -ne "1") {
                $desktopDir = [Environment]::GetFolderPath("Desktop")
                if (-not [string]::IsNullOrWhiteSpace($desktopDir) -and (Test-Path -LiteralPath $desktopDir)) {
                    $desktopPath = Join-Path $desktopDir "gemini-dock.lnk"
                    $shortcut = $wshShell.CreateShortcut($desktopPath)
                    $shortcut.TargetPath = $targetExe
                    $shortcut.WorkingDirectory = $env:USERPROFILE
                    $shortcut.IconLocation = "$targetExe,0"
                    $shortcut.Description = $shortcutDesc
                    $shortcut.Save()
                    $desktopShortcut = $desktopPath
                }
            }
        } catch {
            Write-Host "Note: Could not create Windows shortcuts ($($_.Exception.Message))." -ForegroundColor Yellow
        }

        Write-Host ""
        Write-Host "Installed gemini-dock to $targetExe" -ForegroundColor Green
        if ($startMenuShortcut) {
            Write-Host "Start Menu shortcut: $startMenuShortcut" -ForegroundColor Green
        }
        if ($desktopShortcut) {
            Write-Host "Desktop shortcut:    $desktopShortcut" -ForegroundColor Green
        }
        Write-Host "Next: launch 'gemini-dock' from Start Menu / Desktop (or run 'gemini-dock' in a terminal) and press Alt+Space anytime." -ForegroundColor Cyan
    } finally {
        $ProgressPreference = $prevProgressPreference
        if (Test-Path -LiteralPath $tempDir) {
            Remove-Item -LiteralPath $tempDir -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

Install-GeminiDock
