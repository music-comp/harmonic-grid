# Arc 02 — Performance

**Approved v1.0 · active · 2027-01-01**

**Current2027-01-01:** native3a/A1–A4/docsc10/C4/M1/M2 accepted; explicit post-comparison “I heard the difference and accept both for Arc 02” satisfies M5. Installed d98af78c/sourcec10/siblings reconfirmed. M3/M4 live evidence and final disposition remain pending. No independent live pitch/timestamp inference or source/UI/push/merge/later-arc action. See slice05 operator acceptance receipt.

The approved goal is to hear the existing harmonic walk through Zebra on a Bitwig instrument track, with harmonic rhythm, articulation rhythm and all four individual voice rhythms independently patchable. Duncan approved this full draft and its behavior, then authorized all five slices through actual listening/closure using CDC Sol6.1 high and CC Luna6 high. Was: design-only, Arc01 authority ended; that execution hold is now superseded for Arc02 only. Commit this plan before implementation. Governing authority/preflight is in the parent project plan and planning AGENTS.md.

## The first thing to listen for

Start with the four voices D3 F3 A3 C4 and a sustained polyphonic patch. Use seed 42, length 16, q 0.5, LFO off and the one-class relation. Count sixteenth notes from zero. Set strum to zero. Let the second voice follow every harmony change, but give the bass its own pulse on subdivision 10.

| Subdivision | Event | Walk target | Notes sent and still held |
|---|---|---|---|
| 0 | Sound the starting chord without consuming a Turing step | Dm7 | D3 F3 A3 C4 |
| 4 | First harmonic pulse chooses Fmaj7. The bass waits | Fmaj7 | D3 F3 A3 C4 |
| 8 | Second pulse chooses Am7. The second voice moves F3 → G3 | Am7 | D3 G3 A3 C4 |
| 9 | Articulation alone reattacks the held notes | Am7 | D3 G3 A3 C4 |
| 10 | The bass takes its latest target, D3 → E3 | Am7 | E3 G3 A3 C4 |

At subdivision8 the four notes spell **D7sus4**. The selected path never visited that chord. The two upper common tones remain uninterrupted on both pitch changes. The legato comparison disconnects the articulation pulse at9. This approved exact event/listening fixture uses C4=MIDI60. Native and root's actual offline Zebra comparisons are now verified; direct Bitwig/Duncan listening remains open. Both variants are normal host-accessible parameters, so root can trigger them through Bitwig transport without requiring sandboxed editor access.

## Patch contract

Use one timebase with multiple independently routable pulse sources. Expose real sockets for clock divisions, Euclidean patterns and Turing pulses. Allow one source to feed several destinations, including individual voices. Show each assignment and offer disconnect and reset. Keep the first patch usable without wiring anything.

| Destination | A pulse does this | Default when unpatched |
|---|---|---|
| Harmony | Advance the seeded decision source once, then move or hold according to the gate and available neighbours. Compute the next target voicing | One decision per quarter note |
| Articulation | Attack or reattack the currently realised voices, with velocity and duration. Never advance the walk | Sustain common tones and sound changed notes only |
| Voice 1–4 | Each lane independently adopts its latest target. Offer optional retrigger for an unchanged pitch | Follow new targets immediately |

For each timestamp, collect all pulses first. Choose the harmony, resolve the due voices, then apply articulation once to that result. Send necessary note-offs before note-ons. Coalesce coincident attacks per owned note. A global articulation must never pull a waiting voice forward. A held harmony does not veto an independent attack. A delayed voice picks up the latest target, skipping obsolete intermediates.

Keep three things inspectable together. The harmonic walk records the intended catalogue entry. Voicing assigns ordered registered notes to stable voice IDs. The voice monitor shows each voice's target, current pitch and active gate. Show a waiting voice visibly. An attack or release alone must not appear as a harmonic move. Track what was sent separately from any claim about sound heard.

## Execution and proof boundaries

Source agents own Rust implementation/tests/docs and reproducible signed local bundles only. Root owns installation and live Bitwig/Zebra UI/listening and relays exact observed settings/actions/audio/musical disposition into canonical slice records. A distinct additive `Harmonic Grid Notes` note-effect ID/name/bundle preserves `org.music-comp.harmonic-grid.preview` and its existing stereo product. The note effect defaults disarmed; simple host transport Play plus explicit arm sounds the chosen example without editor ownership. Host-accessible example selection/arm and displayed target/current/gates are required, not an editor-only demonstration.

Rendering is bounded and real-time: no heap allocation/deallocation, GUI locks, graph rebuilds or unbounded replay in audio processing. Precompute finite harmonic/voicing inputs away from callbacks; fixed-capacity state/events, explicit command/snapshot ownership and deterministic overload cleanup. Performance continues with editor closed and beyond finite trace capacity; observation gaps must be explicit without stopping or silently reconstructing playback. Stop/seek/loop/restart/bypass/panic, shared keys, stale scheduled releases and strum cancellation have exact ownership/generation policies in the slice03/04 contracts and discriminating actual-event tests.

Keep one base musical timebase, collect all source pulses before destination precedence. Source generation is independent of destination feedback: real Turing rhythm outputs must not recursively advance their own harmony decision engine. A bounded programmable source bank may give each of the six destination lanes its own division/Euclidean/Turing pulse configuration, while source sockets fan out and destination sockets expose assignments/disconnect/reset. No generalized graph editor/arbitrary feedback is required. Defaults are quarter-note harmonic decisions, unpatched articulation sustain/changed-note attacks, unpatched voice immediate target following. Precisely resolve fixed capacities and source/clock semantics in slice01; preserve every approved routing capability.

## Delivery order

1. `slice01-shared-rhythm` — **Shared engine and patchable rhythm.** Move decisions/scheduling out of egui into a shared Rust engine, drive the five panels from snapshots, and turn Euclidean logic into routable sources. Compare manual/timed replay; preserve prior studies/golden fixture and inspection limits. Playback independent of editor and trace capacity. Usable increment: inspectable independently routed common timebase and target walk through shared UI/tests/docs.
2. `slice02-voicing` — **Voicing and voice leading.** Build on actual mt-rs minimal_movement, with register/octave candidate choice separate, bounded four-voice motion, deterministic ties, stable identities and common-tone sustain. Deliver root-position/close/open settings, visible future contrary-motion/voice constraints and full locked-cycle register-drift checks. Consumes accepted shared engine.
3. `slice03-note-renderer` — **Note ownership and rendering.** Deliver timed owned-note events covering channel/velocity/duration/sustain/retrigger/detached/strum/panic, bounded work, stale-release invalidation and shared-key ownership. Exact delayed-bass/coincident/skip/hold event traces before listening. Consumes accepted1/2.
4. `slice04-clap-notes` — **CLAP note output and early host proof.** Start with the smallest actual armed output route through the distinct note effect and native CLAP note-event checker; signal root for early real Zebra host trial, then integrate full renderer/transport. Preserve preview ID/bundle/stereo. Verify discovery/frame offsets/tempo/loop/seek/restart/bypass/cleanup and real-time boundaries, ordinary checkouts and independent instances. Consumes accepted renderer; host trial precedes final musical acceptance. Keep working on ready full integration while root handles host proof.
5. `slice05-musical-acceptance` — **Actual musical acceptance.** Root uses a separate scratch Bitwig project, sustained and clear-attack Zebra patches, delayed bass/articulation versus legato variants and each independent rhythm. Confirm editor-independent playback/current reopening snapshot and stop cleanup. Deliver complete reproducible project recipe/settings/event evidence and actual observed audio/Operator musical disposition, distinct from synthetic-host checks. Consumes accepted note effect and real host proof.

## Inputs and boundaries

Harmonic Grid `7371718` includes the accepted visual patch and shared CLAP UI. mt-rs `4fdcd42d` provides the ordered harmonic walk and original members. Oxurack `f1681f49` supplies the deterministic register and pulse outputs. Keep these as regression inputs. Verify the actual branches and dependency graph again before implementation. No prerequisite Oxurack changes are assumed.

The three independently routable rhythms, exact fixture/defaults, timestamp precedence, latest-target policy, bounded stable voicing strategy and Zebra goal are approved. Slice contracts supply source-grounded implementation details without shrinking them. Standalone CoreMIDI output follows the accepted Bitwig route as a later delivery decision, not a prerequisite or substitute for this arc's CLAP route. General graph editing/arbitrary feedback/published releases remain separate. Composition rows stay open until independently exercised, including actual root/Operator listening. CDC owns slice/arc retrospectives and fresh approved composition review; stop after Arc02, no later arc/push/merge/publication authority.

## Version history

- 2027-01-01 · Draft 1. Recorded the three-rhythm decision and proposed a first audible comparison with a delayed bass.
- 2027-01-01 · Approved v1.0. Duncan approved the full draft and Arc02 Autonomous Mode through actual Zebra listening, same explicit models. Promoted proposals to binding behavior, recorded precise source/host ownership, separate note-effect product, five named usable increments and actual listening/independent gates. No approved design dropped; prior design-only status superseded.
