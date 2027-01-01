# CDC verification — Slice02 registered voicing

Accepted V1–V4 at HG `8b1ec0c08e5f24585f64523beb7da5ee1f02a26d`, branch feat/arc02-performance, feature worktree .worktrees/arc02/harmonic-grid. CDC Sol6.1 high independently reviewed/reproduced after original CC Luna6 high relinquished source/index. mt-rs4fdcd42d/Oxurackf1681f49 remain inputs; no sibling/source-primary changes were authorized or made.

## Independent review and execution

Read actual VoicingTable/Voicing/Register/VoiceSnapshot, all new owner/golden/allocation/pointer tests, WalkPatch/controller/monitor/source view integration, both runnable examples, current lesson/README links and CC close/evidence. Each immutable table covers one mode/window's complete target transitions. Preparing a different mode/window is explicitly outside runtime and restarts from active seed. Private state IDs/table ownership prevent cross-table misuse. Actual mt-rs minimal_movement supplies costs; sorted complete target candidates make its original-source rank assignment equal the selected sorted keys, explicitly asserted against the returned owner assignment. Realised delayed lanes are never sorted or used for future target selection.

| Independent command/check | Result |
|---|---|
| make check | exit0; fmt, Clippy,43 tests:3 engine unit+2 allocation+12 performance+4 voiced integration+22 UI; zero failed/ignored |
| make check-clap | exit0; signed preview bundle, two instances/stereo preserved |
| make check-editor | exit0; two native Cocoa editors, host subclass hit testing, hide/destroy/reopen |
| make app | exit0; release standalone built/signed |
| rhythm_walk and voiced_walk | both exit0; actual default decisions, exact delayed bass and bounded cycle observations |
| release native --study walk --rhythms --windowed --preview | exit0; own actual framebuffer inspected, all mode/register/lane controls visible |

Logs `/private/tmp/cdc-arc02-slice02-{check,clap,editor,app,rhythm,voiced,preview}.log`. Own image `/private/tmp/cdc-arc02-slice02-voices.png` is byte-identical to retained artifacts/voices.png, SHA256afb0ec1197724b6956201c684f71063dec6e7c7f52d158c7194419bd93e76e34. Native view visibly distinguishes current>target, original Dm7, Close/C3–C5, four stable IDs, aligned/waiting vocabulary, future strategies and silent gate boundary. Scroll support keeps the monitor reachable at small window heights. Prior footer ambiguity is resolved: quarter Harmony, no Articulation, voices follow. Actual default capture is aligned; real-engine tests/example prove delayed/waiting states, not a fake image fixture.

## Row disposition and limits

V1 accepted: independently enumerated pitch-class octave products equal all candidate tables in all3 modes at default window, and every transition matches actual owner cost/tie/assignment. Validated octave windows12..84, bounded256-state capacity, original member classes, typed malformed-frame/start/register rejection and immutable table. V2 accepted: exact current/target stream at0/4/8/9/10; articulation at9 never adopts waiting bass; legato has identical pitches; q1 obsolete bass target skipped at18; every lane's route leaves target/harmonic sequence unchanged; coincidence/fanout/default recovery and explicitly identified shared/crossed table-state fixture retain lane IDs. V3 accepted: actual4000 voiced ticks/snapshots/fanout have zero allocation/free under the detecting guard; all21 mode/window configurations run112 harmonic decisions with every current/target bounded. V4 accepted: real pointer controls preserve pending/active seed, examples/lesson/native/studies/preview pass.

Independent example agrees with the earlier separate Rust owner probe: default Close50/53/57/60→52/53/57/60→52/55/57/60 while delayed current at8/9 is50/55/57/60, then52/55/57/60 at10. Root initial50/53/57/60, Open initial48/53/57/62; at pulses56 and112 original member1 has Root50/53/57/60, Close48/50/53/57 and Open48/50/57/65. These observations and fixed register do not establish whole-voicing period56. Candidate exhaustive ranking is at default window; all seven windows' transposed targets/bounds are exercised in actual full-cycle tests.

No note renderer, owned gate, actual host or acoustic claim is accepted here. Gates are accurately future in UI/docs. Arc A1–A5 remain open for assembled renderer/CLAP/fresh independent composition/root listening. Both attribution trailers/source cleanliness verified. No blocking finding remains; slice03 may consume this source.
