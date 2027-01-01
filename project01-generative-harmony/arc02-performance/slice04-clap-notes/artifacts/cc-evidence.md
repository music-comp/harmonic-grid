# CC evidence — slice04 Part A

## Intake
Read current cc-prompt.md, slice-plan.md, ledger.md and transport-preflight.md
at planning 7ff6a779cb12fe632d50548fd3d61e62834c89f5. Source was clean at
aa75943f355158312f09319b3377fcd4890dfef8. Read the required project/arc
records, accepted slice03 close and verification, engine/controller inputs,
preview adapter/checker, docs and locked NicePlug APIs and transport paths.
Root owns installation and Bitwig listening. No Oxurack changes or reply
dependency. Part A is an early candidate only.

## Readback and implementation
Use the accepted Engine→Voicing→NoteRenderer with 64 genuinely fresh cold
engines prepared off processing, retain retired boxes, and clean acknowledged
notes before each epoch. Track host beat/seconds continuity and integer sample
segments. Eight host parameters and one Performance page control arm, bypass
and six independent routes. The private renamed wrapper corrects transport
event origin; the preview retains its registry wrapper.

The vendor directory matches the locked registry source byte-for-byte except
Cargo metadata, the prescribed wrapper transport lines and UPSTREAM.md.
Excluded registry cache markers were not copied. Cargo metadata adds a
private workspace boundary and publish=false. The source retains upstream
notices and the upstream package metadata.

## Attempts and corrections
Initial cargo fmt --all encountered the vendored package's nested workspace
boundary. Added the private package's empty workspace table and formatted
only the owned Notes crate. Initial compile corrected native Channel/Key
conversion and fixed-array Default in the checker. The first ABI metadata
assertion used exact floating equality for a normalized default; it now
checks within 1e-6. A timing fixture initially left Arm enabled from its
preceding no-clock test, and repeated traces omitted their prior cleanup.
The checker now explicitly disarms and checks cleanup. These were fixture
errors. The first RT build used release, which disables NicePlug's guard;
the final isolated RT bundle uses debug assertions and the guard feature.
Upstream wrapper's two unused-variable warnings remain unchanged.

## Validation
make check passed formatting, Clippy and 58 workspace tests, including the
64-start controller-state test. make check-clap passed native stereo and
two-instance checks; make check-editor passed Cocoa two-editor lifecycle;
make app built and signed. Locked rhythm_walk, voiced_walk and rendered_walk
exited 0. Both make check-notes-clap and make check-notes-clap-rt passed
against separately signed bundles. The native ABI checker covered 10 exact
partition traces, live route edit and tempo change, mixed transport and
parameter splits with next-block continuity, arm/disarm, stop, seek, loop,
bypass, reset, all 4 partial on and 4 partial off failures, missing output,
and 64 starts followed by clean exhaustion. The checker uses fixed output
storage during process. The RT variant is debug-assertion enabled.

## Return
Source d2526547f99224a924e7a5990561addcbc9894cd is clean with both
required trailers. Normal signed executable SHA256
97b260b7d055ac7ef0da60b16fa0701665243fed0bb90692745a2faee2b73a12.
See early-candidate.md for the root trial recipe and limits. Source/index
relinquished. No installation, Bitwig control, listening, other-repo changes
or full-slice acceptance claimed. Part B remains required.

## Part B1 hosted backend continuation

Read current cc-prompt-iteration01.md, part-b-design.md, plan/ledger,
early candidate and CDC verification, source inputs and locked dependency
contracts. Source began clean at d2526547f99224a924e7a5990561addcbc9894cd.
Scope remains B1 only. The root owns actual Bitwig/Operator trials.

### Implementation and attempts

Prepared the dedicated bounded rtrb worker, cold pool, revisioned source
handoffs and retirement, 21 precomputed voicing tables, full 74-parameter
host surface, ten pages and persistent bounded inspection bridge. Added
validated live source edits and owning source exchange. The standalone
source editor uses the same distinction. The non-RT deactivation joins the
worker and retains acknowledged renderer ownership for the next activation.

Initial source-revision test assumed a changed whole-epoch specification
could be prepared in one callback. The pool frees stale cold entries in
bounded batches, so the test now allows bounded worker/controller progress
and checks the eventual exact state. A failed-factory test initially exposed
an immediate requeue while blocked. Requests now stop while faulted.
An invalid-control cleanup retry was corrected to retain and retry ownership
even after running becomes false. Unrelated epoch edits and transport stop
cannot clear an output fault. Tests retain explicit recovery.

Initial native state test treated CLAP stepped values as displayed minima.
The locked wrapper exposes zero-based stepped offsets, so the checker now
uses the advertised native values. Its first multi-configuration run also
expected the new channel during old-channel cleanup; it now acknowledges
cleanup before switching its expected output channel. The original hard
65th-start exhaustion assertion was replaced with deterministic paused-worker
exhaustion plus actual threaded refill, since the worker may already have
replenished the reserve. An offline metadata request without a platform
filter tried to download uncached android-activity 0.6.2. The macOS-filtered
offline metadata and check passed without a network request.

### Validation

`make check` passed formatting, Clippy and 65 workspace tests. The seven
Notes controller tests cover the exact paused-worker 64-start budget,
successful refill, full retirement and fixed held ownership, coalesced
source revisions, failed preparation, invalid-control cleanup retry,
fault latching, route isolation, and >4096 decisions with snapshot loss
and a fresh reopen watermark. The allocation test compares real Oxurack
machines across live changes and owning exchange, with zero allocations
or frees while processing and the old owner retained until after the guard.
Existing independent mt-rs/Oxurack, voicing, renderer and UI tests remain.

The locked rhythm_walk, voiced_walk and rendered_walk examples exited 0.
`make check-clap` passed stereo and two-instance checks.
`make check-editor` passed Cocoa two-editor lifecycle and subclass hit
testing. `make app` built and signed the app. `make check-notes-clap`
and `make check-notes-clap-rt` passed against separate signed bundles.
The debug bundle has assertions and the NicePlug process allocation guard.
The native checker covers all 74 parameter values and state restoration
including Restart parity, six independently changed route traces, actual
Division/Euclidean/Turing articulation timing using an Oxurack seed99,
length3, q0.75 reference, nine mode/window initial targets, literal locked
and RootFifth traces, opt-in voice retrigger, finite/strummed channel and
velocity, ten exact buffer partitions, mixed transport, tempo and route
changes, lifecycle, eight partial rejection positions, and threaded refill.
It does not infer musical listening from ABI output.

Fresh ordinary local clone at /private/tmp/hg-b1-ordinary/harmonic-grid
used local sibling links to mt-rs 4fdcd42d and Oxurack f1681f49.
`cargo metadata --locked --offline --filter-platform aarch64-apple-darwin`
and `cargo check --locked --offline -p harmonic-grid-notes-clap` passed
there. Rust 1.100.1, cargo 1.100.1. Two inherited private wrapper warnings
remain for unused param_ptr and param_value in state.rs.

### Return

Clean source/index commit d99dcad53f0b8cfe75496e605cf35df36d4f5612,
with both contiguous attribution trailers. Normal signed executable SHA256
69b14dafa11790910ae1d7248449827a96fa1a1067610a3bc7ae0154ce6b4b39.
Debug guard executable SHA256
5daf56bca4f0d7f8366cd5d3f1a7e7ef98ac675f8bdde6ccf89663259a2b62e4.
See backend-candidate.md. B2 GUI/lifecycle/final assembly and root-owned
host/listening acceptance remain open. No install, Bitwig action, sibling
mutation, or independent acceptance is claimed.
## Part B2 — shared editor and final candidate

Read the current cc-prompt-iteration02.md, prior packets and accepted backend,
part-b-design.md and gui-preflight.md. Source/index was assigned at
d99dcad53f0b8cfe75496e605cf35df36d4f5612. The source candidate is
55524a23b42a6dc284138fd9c46b6463c0c04982. Both required attribution
trailers are contiguous. Source is clean and relinquished on return.

The actual shared view takes typed edits and fixed published inspection.
The Notes adapter uses normal ParamSetter gestures and no musical engine.
Requested raw source fields remain distinct from effective wrapped/clamped
fields. Focused tests cover rotation-only and span-only edits, untouched
raw hits/phase and unrelated automation. Inspection carries actual current
choices and accepted gates. Snapshot freshness, sequence/loss and resource
status remain visible. The local adapter retains the existing clock and Step.

Baseview provenance is in vendor/baseview/UPSTREAM.md. Comparison against
the independently prepared fixed prototype showed only the excluded registry
and repository markers and the added provenance document. The patch changes
the macOS deallocator and three ignored keyboard superclass dispatches.
The normal, registered-subclass and installed-subclass paths passed for both
products, including two editors, two cycles, key/modifier dispatch, resize
checks and autorelease drain. Host classes remain host-owned.

Final make check passed 68 tests with fmt and strict Clippy. The locked
rhythm_walk, voiced_walk and rendered_walk examples exited 0. The combined
make check-clap check-editor app check-notes-clap check-notes-clap-rt
check-notes-editor command exited 0. Normal and true-debug RT Notes ABI
checks passed the ten partition traces, mixed transport, eight rejection
positions, state/control and threaded refill checks. The inherited private
wrapper still warns about two unused variables in state.rs.

Actual native Notes framebuffer captures are native-notes.png and
native-notes-rhythm.png. The native checker processes instance A to sample
96001 at 48 kHz/60 BPM, then pumps fresh one-sample callbacks while B stays
stopped. The view shows the real subdivision-eight Am7 target and D3
waiting for E3 with D3/G3/A3/C4 accepted gates. Capture uses the bound native
GL context on the GUI thread and a previously rendered front buffer after
fresh observations. Initial capture showed Updating. The corrected capture
was viewed and retained. SHA256 respectively
757ca3dae3636d0e8d7d0f27f73aa376f684c0d928495dc5671fd37856254133
and 03ff88b4e9afcece8da6c3f627efe45bdb7cbb391f51502ce338181bb2c8ccd3.
This fixture establishes rendering and published state, not live listening.

Normal source bundle executable SHA256 values are
4459fbabb0dd47d307cc51305faa9afbfe727d0eae22e6c39f2cc02771f63653
(app), 2552f20cf98bb96f156b8709287784b79a7d98d5a4a5bfc69fdff5e59d829e85
(preview), 6e10ce6d5d1a58263ba6d6f60de14f04da196b0d88a4481ac600de3c3cb81cdd
(Notes). The separate debug RT Notes executable is
72c469a1fb4f70b41930020ea65446df70b41ca911ea5a2c330a85f369f04c13.
The make targets ad-hoc signed the bundles. No install or host operation
was performed.

Fresh ordinary local clones at /private/tmp/hg-b2-ordinary-final were clean
at HG 55524a23b42a6dc284138fd9c46b6463c0c04982, mt-rs
4fdcd42d8403995258faa91d58588c58fd5420b2 and Oxurack
f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7. Locked offline macOS-filtered
metadata and make app clap notes-clap passed. All three signatures verified.
The fresh clone executable hashes are in closing-report.md. The unfiltered
offline metadata attempt failed on uncached android-activity 0.6.2.

## Correction03 — hosted observation availability

Read cc-prompt-iteration03.md and cdc-verification-iteration01.md.
Source 3a558cdfc14a215ef9d753678b8bd6d80f68f9ca changes only the UI
presentation/optional tempo interface and Notes observation freshness helper.
No audio, worker, transport, RNG or dependency change. Without a fresh
inspection, active seed, host tempo, running state, effective q and circle
are unknown. Requested controls remain editable. A fresh disarmed
inspection supplies the prepared circle and a fresh active inspection
supplies the actual chord. Invalid/missing host BPM is unavailable.

The new tests exercise the production readout helpers with an actual
WalkPatch inspection retaining active42/pending99, absent and fresh prepared
observations, plus the production observation expiry/open helper. The first
make check attempt failed the items_after_test_module Clippy lint. The test
module was moved to the end and the retry passed all70 tests. The full native
editor/RT/app/Notes gate sequence exited0. Logs and executable hashes are in
closing-report.md. The unchanged audio/worker/cross-rate composition receipts
remain at555.

The two corrected native captures were inspected and retained under distinct
names. Main SHA256 757ca3dae3636d0e8d7d0f27f73aa376f684c0d928495dc5671fd37856254133.
Rhythm SHA256 3516923781211fad7dc89f2fc7abdfb9f88bc8d2845586622870c200954fd770.
Fresh ordinary exact-SHA local sibling checkout metadata and all three
signed release products passed. No host operation, installation, sibling
mutation or independent acceptance is claimed.
