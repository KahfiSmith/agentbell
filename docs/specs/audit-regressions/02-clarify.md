# 02 — Clarifications

The repair covers the five findings in the repository audit. The standalone CLI controls its HTTP version and can request an unchunked response from the local daemon. Other HTTP clients retain their existing behavior.

An implicit session remains scoped to an agent and working directory. Multiple independent instances in the exact same directory can still specify distinct IDs via `--session`. The visible label continues to use the directory name. Existing sessions are in memory, so there is no settings or data migration.

Running toasts continue to honor the existing display preference for new events. Saving preferences does not give an already visible running toast a countdown. Multi-monitor verification covers the coordinate calculation independently of the OS compositor.
