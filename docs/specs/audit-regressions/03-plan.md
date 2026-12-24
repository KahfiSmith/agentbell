# 03 — Technical plan

1. Filter individual commands from Claude hook groups, preserving the order and metadata of remaining groups. Drop a group only if removing an AgentBell command made it empty.
2. Request HTTP/1.0 for the local CLI connection so tiny_http uses identity framing. Keep both endpoints and the Rust dependency list unchanged.
3. Use a hash of the full working directory for implicit emit session IDs and retain the current label and explicit IDs.
4. Have the toast timer enforce whether the active toast can auto-hide, including when Settings changes. Test that running and pinned toasts do not schedule a hide.
5. Extract the existing overlay position calculation for unit coverage and preserve its signed coordinates.
6. Update the CLI adapter and protocol reference. Run both verification suites and repeat the local audit reproductions using fixture data.
