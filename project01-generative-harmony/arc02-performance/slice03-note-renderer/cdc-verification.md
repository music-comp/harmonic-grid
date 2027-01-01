# CDC verification — Slice03 timed renderer

Accepted N1–N4 at HG `aa75943f355158312f09319b3377fcd4890dfef8`, branch `feat/arc02-performance`, feature worktree `.worktrees/arc02/harmonic-grid`. CDC Sol6.1 high independently reviewed and reproduced the candidate after original CC Luna6 high relinquished source/index. Inputs remain mt-rs4fdcd42d and Oxurackf1681f49; no installation/Bitwig/sibling work occurred.

## Review and discriminating correction

Inspected actual renderer/config/events/ownership/generations/clock/log, fixed sink allocation tests, complete integration/failure/partition tests and example, WalkPatch/UI controls/monitor/native entry, current docs and all CC evidence. Per-lane pending slots are replaced, not appended indefinitely. Every processing drain consumes bounded pending attacks/releases; new actions require new supplied frames. Sorted aggregate key sets coalesce shared ownership and place offs before ons. Actual sink acceptance alone changes acknowledged notes; partial failures retain unsuccessful offs and accepted ons, cancel pending attacks and latch cleanup/recovery. Invalid input/time/config is validated before mutation; deadline overflow deliberately faults for safe cleanup. Public stop/reset/channel policies keep old ownership until acknowledged.

CDC's separate real Rust consumer exposed an actual strummed transfer defect before completion: crossed current lanes64/60 exchanged to60/64 while aggregate keys stayed unchanged, but key64 was Off at100 and On at580. Clarification01 preserved this failing fixture. The corrected renderer transfers an already sounding common aggregate immediately when no explicit attack was requested; new keys still wait for strum and explicit retriggers still attack. CDC reran the separate consumer with a detecting assertion and observed only the original four ons, no transfer events or pending attacks. Delivered tests/allocator cover the same case and contrasts. Original failure log `/private/tmp/cdc-arc02-render-transfer.log`; corrected asserted consumer/log `/private/tmp/cdc-arc02-render-transfer/src/main.rs` and `/private/tmp/cdc-arc02-render-transfer-corrected.log`. Temporary paths are not product prerequisites.

## Independent checks

| Check at accepted source | Result |
|---|---|
| make check | exit0; fmt/Clippy,57 tests:3 engine unit,3 allocation,12 performance,12 rendered integration,4 voiced integration,23 UI; zero failed/ignored |
| make check-clap | exit0; signed preview bundle, separate instances/stereo retained |
| make check-editor | exit0; two native Cocoa editors, host subclass hit testing, hide/destroy/reopen |
| make app | exit0; standalone release built/signed |
| all three locked engine examples | rhythm_walk, voiced_walk, rendered_walk successful with actual expected traces |
| release native --renderer --windowed --preview | exit0; actual independent framebuffer inspected, controls and socket/voice windows clear and complete |

Logs `/private/tmp/cdc-arc02-slice03-{check,clap,editor,app,rhythm,voiced,rendered,preview}.log`. Own `/private/tmp/cdc-arc02-slice03-renderer.png` is byte-identical to retained `artifacts/renderer.png`, SHA256 `3d5efb642579a8dbf3cde10515baa790d7ac2daa9741cb29a48e1be0852a1ffd`. Native view shows four accepted preview gates, current>target, units, all renderer controls and local event provenance without claiming external sound. The existing preview identity/stereo/native lifecycle remains intact. Prior positive tests remain, with explicit mapping in CC evidence.

N1 accepted: exact default sample0 ons50/53/57/60; at48000 no event;96000 off53/on55;108000 four offs then four ons;120000 off50/on52. Legato removes exactly108000's attacks with identical pitch/harmony stream. Common57/60 have no pitch-change event at96000/120000; holds/initial fanout/unchanged option/finite/strum/shared transfer are explicit tests. N2 accepted: every-position partial sink failure, shared independent expiry, renewal/stale cancellation, pending strum cancellation, stop/panic/epoch/channel cleanup and recovery. N3 accepted: real detecting allocator observes zero allocation/free over20,000 rendered ticks with fixed accepting/rejecting sink, transfer/fault/cleanup/reset/snapshots; finite pending work and typed bounds; exact event equality at1/63/256/512/1024 frames across137→91 BPM. N4 accepted: real pointer controls, complete examples/lesson and native inspection pass.

## Limits

All gates/events here are acknowledged by a local silent recording sink. No actual host note output or acoustic listening has happened. Clock preview time represents its processed virtual sample timeline; actual host transport, repeated/offline prepared resets, bypass integration and current editor snapshot ownership belong slice04. Physical millisecond durations remain fixed across tempo changes. Observation logs retain64 note events and256 harmonic decisions with visible overwritten counts; long performance continues. Arc A1–A5 remain open for assembled/native/fresh composition/root listening. No blocking slice03 finding remains.
