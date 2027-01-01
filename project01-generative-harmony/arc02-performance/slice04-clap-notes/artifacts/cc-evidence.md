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
