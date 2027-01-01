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
