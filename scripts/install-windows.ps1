#Requires -Version 5.1
$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent $PSScriptRoot
Push-Location $RootDir
try {
    Write-Host "[agentbell] Building frontend..."
    bun run ui:build

    Write-Host "[agentbell] Building release binaries (agentbell + agentbell-overlay)..."
    cargo build --release -p agentbell-cli
    cargo build --release -p agentbell-overlay --features tauri/custom-protocol

    $InstallDir = Join-Path $env:LOCALAPPDATA "agentbell\bin"
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

    $CliDst = Join-Path $InstallDir "agentbell.exe"
    $OverlayDst = Join-Path $InstallDir "agentbell-overlay.exe"
    Copy-Item -Force "target\release\agentbell.exe" $CliDst
    Copy-Item -Force "target\release\agentbell-overlay.exe" $OverlayDst

    # Add install directory to the current user's PATH if missing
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

    # Enable silent login autostart matching apps/overlay/src-tauri/src/autostart.rs
    $StartupDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Startup"
    New-Item -ItemType Directory -Force -Path $StartupDir | Out-Null
    $VbsPath = Join-Path $StartupDir "AgentBell.vbs"
    $EscapedExe = $OverlayDst.Replace('"', '""')
    $VbsContent = "CreateObject(`"WScript.Shell`").Run `"`"`"$EscapedExe`"`"`", 0, False`r`n"
    [System.IO.File]::WriteAllText($VbsPath, $VbsContent, [System.Text.Encoding]::ASCII)

    Write-Host "[agentbell] Installed binaries to $InstallDir."
    Write-Host "[agentbell] Enabled login autostart at $VbsPath."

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
    } else {
        Write-Host "[agentbell] AgentBell is already running in the background."
    }

    Write-Host "[agentbell] Next: run 'agentbell setup' to connect your AI CLIs."
} finally {
    Pop-Location
}
