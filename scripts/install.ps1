#Requires -Version 5.1
$ErrorActionPreference = "Stop"

$Repo = "KahfiSmith/agentbell"
$Target = "windows-x86_64"
$InstallDir = Join-Path $env:LOCALAPPDATA "agentbell\bin"

Write-Host "[agentbell] Checking latest release for $Target..."
try {
    $Release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "Accept" = "application/vnd.github+json"; "User-Agent" = "agentbell-installer" }
} catch {
    throw "Could not fetch latest release from GitHub. If no release is published yet, build from source with .\scripts\install-windows.ps1."
}

$Tag = $Release.tag_name
if (-not $Tag) {
    throw "Could not determine latest release tag."
}

$Archive = "agentbell-$Tag-$Target.zip"
$BaseUrl = "https://github.com/$Repo/releases/download/$Tag"
$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("agentbell-install-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TmpDir | Out-Null

try {
    $ZipPath = Join-Path $TmpDir $Archive
    $SumsPath = Join-Path $TmpDir "SHA256SUMS.txt"

    Write-Host "[agentbell] Downloading $Archive..."
    Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ZipPath -UseBasicParsing
    Invoke-WebRequest -Uri "$BaseUrl/SHA256SUMS.txt" -OutFile $SumsPath -UseBasicParsing

    Write-Host "[agentbell] Verifying SHA-256 checksum..."
    $Expected = $null
    foreach ($Line in Get-Content $SumsPath) {
        if ($Line -match "^([0-9a-fA-F]{64})\s+\*?(.+)$") {
            $Name = [System.IO.Path]::GetFileName($Matches[2].Trim())
            if ($Name -eq $Archive) {
                $Expected = $Matches[1].ToLowerInvariant()
                break
            }
        }
    }
    if (-not $Expected) {
        throw "$Archive not found in SHA256SUMS.txt."
    }

    $Actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $ZipPath).Hash.ToLowerInvariant()
    if ($Actual -ne $Expected) {
        throw "SHA-256 mismatch! Expected $Expected, got $Actual."
    }

    $ExtractDir = Join-Path $TmpDir "extracted"
    Expand-Archive -LiteralPath $ZipPath -DestinationPath $ExtractDir -Force

    $CliSrc = Get-ChildItem -Path $ExtractDir -Filter "agentbell.exe" -Recurse | Select-Object -First 1
    $OverlaySrc = Get-ChildItem -Path $ExtractDir -Filter "agentbell-overlay.exe" -Recurse | Select-Object -First 1
    if (-not $CliSrc -or -not $OverlaySrc) {
        throw "Downloaded archive is missing expected binaries."
    }

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    $CliDst = Join-Path $InstallDir "agentbell.exe"
    $OverlayDst = Join-Path $InstallDir "agentbell-overlay.exe"

    Copy-Item -Force $CliSrc.FullName $CliDst
    Copy-Item -Force $OverlaySrc.FullName $OverlayDst

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $PathEntries = @()
    if ($UserPath) {
        $PathEntries = $UserPath -split ";" | Where-Object { $_ -ne "" }
    }
    if ($PathEntries -notcontains $InstallDir) {
        $NewPath = (@($PathEntries) + $InstallDir) -join ";"
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        Write-Host "[agentbell] Added $InstallDir to your User PATH (restart your terminal to use 'agentbell')."
    }

    $StartupDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Startup"
    New-Item -ItemType Directory -Force -Path $StartupDir | Out-Null
    $VbsPath = Join-Path $StartupDir "AgentBell.vbs"
    $EscapedExe = $OverlayDst.Replace('"', '""')
    $VbsContent = "CreateObject(`"WScript.Shell`").Run `"`"`"$EscapedExe`"`"`", 0, False`r`n"
    [System.IO.File]::WriteAllText($VbsPath, $VbsContent, [System.Text.Encoding]::ASCII)

    # Register the GUI app in the current user's Start menu.
    try {
        $ProgramsDir = [Environment]::GetFolderPath([Environment+SpecialFolder]::Programs)
        if (-not $ProgramsDir) {
            throw "Could not resolve your Start menu Programs folder."
        }
        New-Item -ItemType Directory -Force -Path $ProgramsDir | Out-Null
        $ShortcutPath = Join-Path $ProgramsDir "AgentBell.lnk"
        $Shell = New-Object -ComObject WScript.Shell
        $Shortcut = $Shell.CreateShortcut($ShortcutPath)
        $Shortcut.TargetPath = $OverlayDst
        $Shortcut.WorkingDirectory = $InstallDir
        $Shortcut.IconLocation = "${OverlayDst},0"
        $Shortcut.Description = "AgentBell desktop notifications"
        $Shortcut.Save()
        Write-Host "[agentbell] Added AgentBell to the Start menu."
    } catch {
        Write-Warning "[agentbell] Could not add the Start menu shortcut: $($_.Exception.Message)"
    }

    if (-not (Get-Process -Name "agentbell-overlay" -ErrorAction SilentlyContinue)) {
        Start-Process -FilePath $OverlayDst -WindowStyle Hidden
        Write-Host "[agentbell] Started AgentBell in the background (check your system tray)."
    }

    Write-Host "[agentbell] Installed $Tag to $InstallDir."
    Write-Host "[agentbell] Next: run 'agentbell setup' to connect your AI CLIs."
} finally {
    Remove-Item -Recurse -Force $TmpDir -ErrorAction SilentlyContinue
}
