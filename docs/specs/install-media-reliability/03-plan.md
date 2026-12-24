# 03 — Plan

Update both Linux installer paths and the CLI updater to stop the overlay from the selected install path and check readiness before reporting success. Stage source binaries before replacing them. Reuse the settings atomic write implementation for custom media and remove superseded extensions only after publication. Update the README and architecture. Verify with isolated installer fixtures, Rust tests, and the repo verification gate.
