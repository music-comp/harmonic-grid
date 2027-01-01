# Part B1 backend candidate

Source `d99dcad53f0b8cfe75496e605cf35df36d4f5612` on `feat/arc02-performance`, based on accepted early candidate `d2526547f99224a924e7a5990561addcbc9894cd`. Source and index clean. Both attribution trailers present.

The native Notes product exposes 74 normal host parameters on ten pages. The original eight IDs and defaults remain stable. A dedicated non-RT worker prepares fresh engines and private source replacements. The audio side uses a 64-start reserve, eight-engine refill batches at low-water 32, bounded request/ready/retirement queues of 8/16/128, and a fixed held-retirement slot. Source jobs coalesce by revision and retain live settings on handoff. Pending harmonic seed takes effect on Restart; activation and state restore start from the requested settings. All 21 voicing tables are prepared outside processing. A fixed-size snapshot channel holds eight observations and drops observations on overflow.

Prepared settings can start immediately while matching reserve remains. New seed/start/relation settings and exhausted reserve can defer the next onset until matching preparation completes. No missed time is replayed. Output rejection retains acknowledged ownership for bounded cleanup and requires explicit disarm/rearm or reset. The worker stops and joins on deactivation, with acknowledged renderer ownership preserved for reactivation cleanup. The host clock requires valid beat/tempo, 30–240 BPM, 8–384 kHz and 1–8192 frames.

## Verification

`make check` passed with 65 tests. All three locked Rust examples passed. `make check-clap`, `make check-editor`, `make app`, `make check-notes-clap` and `make check-notes-clap-rt` passed. The last uses a separate debug-assertion allocation-guard bundle. Native ABI tests exercise stable metadata, all parameter values and state restore including Restart parity, six independent route effects, three source laws including a real Oxurack reference, nine mode/window combinations, locked and RootFifth literal traces, retrigger, finite/strummed channel and velocity, ten partition traces, transport/lifecycle and eight partial rejection positions. Threaded refill is checked without assuming the 65th start must fail.

Deterministic controller tests cover exact paused-worker reserve, retirement backpressure and refill, source coalescing, failed preparation, invalid-control cleanup retries, output fault latching, route isolation and >4096 decisions with snapshot saturation. Core tests retain the independent mt-rs and Oxurack oracles and detect allocations and frees across source exchange. A fresh ordinary local clone passed locked offline macOS-filtered metadata and Notes cargo check with the pinned local sibling checkouts.

Normal signed executable SHA256 `69b14dafa11790910ae1d7248449827a96fa1a1067610a3bc7ae0154ce6b4b39`.
Debug guard executable SHA256 `5daf56bca4f0d7f8366cd5d3f1a7e7ef98ac675f8bdde6ccf89663259a2b62e4`.

## Boundary

This is the B1 proposed backend. Shared Notes GUI, editor lifetime and final assembly remain B2 work. Root owns the actual host trial and listening. No installation, Bitwig interaction, external action, sibling mutation or independent acceptance is claimed. The two existing unused-variable warnings in the private upstream wrapper remain. Source/index ownership is relinquished on return.
