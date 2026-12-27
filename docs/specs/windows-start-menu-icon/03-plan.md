# 03 — Plan

After copying the binaries, both Windows installers resolve the Windows Programs folder and save AgentBell.lnk using Windows Script Host. Set the installed overlay executable as both the launch target and icon source. Use the same shortcut filename for repeat installs. The downloaded installer must remain usable as a standalone script.

Verify both script parsers when PowerShell is available, exercise shortcut construction with a fake shell, and run the repository verification gate. Windows Explorer indexing and COM behavior require a Windows session.
