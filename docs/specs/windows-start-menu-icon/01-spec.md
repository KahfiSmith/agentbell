# 01 — Windows Start Menu Icon

Windows Search finds the installed CLI as a command because installation only registers the binary directory on PATH and adds an autostart script. Install a current-user AgentBell Start Menu shortcut with the existing branded icon.

Both binary and source installers must create an AgentBell shortcut pointing to the installed overlay and its embedded icon. The shell launcher must work with spaces in the installation or Programs directory. No protocol or hook changes are needed.
