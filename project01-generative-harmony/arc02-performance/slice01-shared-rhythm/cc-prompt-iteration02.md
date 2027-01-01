# CC clarification02 — Preserve positive regression oracles

Current assignment: slice01-shared-rhythm/cc-prompt-iteration02.md; predecessor iteration01, original full contract and native-entry allowance retained. Same source/index ownership, explicit models, scope and return gates. This is a bounded in-flight CDC regression review before proposed-done, with no new feature authority.

CDC compared the removed original walk.rs tests against the ten new engine integrations and19 UI tests. The approved new256-observation continuous performance correctly supersedes the old4096-cap test. Several other positive behaviors lost their actual discriminating assertions and must be retained/adapted, as already required by the original prompt. Restore the real tests in the appropriate engine/UI owner rather than deleting coverage to green:

- Exact golden output replay after restart, retaining routes/source configurations where specified.
- Actual RootFifth index1 first choice→4, byte63/ascending choices, in addition to the existing no-neighbours Semitone assertion.
- Harmonic seed99 differs from42; seed42/length8/q0 locked bytes3f,7e,fc,f9,f3,e7,cf,9f and indices3,3,3,1,6,4,2,0, six actual moves.
- LFO q values .5/.625/.5/.375 at decision counts0/8/16/24; lock suppresses LFO and length/q edits consume no extra harmonic RNG decisions. Compare actual Oxurack outputs for lock/length8 then unlock/q.8, as the old test did.
- WalkPatch pending seed99 remains pending when selecting a new start/relation; active42 feeds actual next output, explicit Restart applies99 and stops/clears session. Preserve the existing real-key seed test too.
- VisualClock/WalkPatch pause/manual reanchor/long AND backward gaps/BPM edit/restart outcomes at the new sixteenth timebase. Explicitly assert no catch-up/RNG overrun, and timed/manual harmonic equality at matching quarter boundaries. Use the owner suitable for each behavior.

Required full reads before these edits: this clarification/current plan/ledger and the actual original source via `git show 7371718:crates/ui/src/walk.rs`, plus current affected engine/UI test files. Record lost→restored mapping and results in the existing evidence, retaining the earlier passes honestly as before this restoration. No unrelated additions. Run fmt/Clippy/tests and engine example; refresh native check/check-clap/check-editor/app and final framebuffer at the final candidate. If already committed, retain that source commit and add a narrow follow-up; otherwise include with current slice commit. Canonical proposed close/current assignment must identify this prompt and final source hash, read back paths and relinquish source/index. No sibling/install/Bitwig work.
