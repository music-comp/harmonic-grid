# CC evidence — Slice 02

## Intake before edits

Assignment cc-prompt.md, slice02-generative-patch. Source HG worktree .worktrees/arc01/harmonic-grid, feat/arc01-harmonic-walk, clean at 910a4de35304e5420558e03990b3471e9d3b896e. No source AGENTS.md exists. Planning AGENTS.md read in full. Accepted mt-rs 4fdcd42d8403995258faa91d58588c58fd5420b2 per slice01 cdc-verification.md, Oxurack f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7 (clean main). Sibling aliases resolve to these read-only inputs.

Read full prompt, slice-plan, ledger, planning AGENTS, source lib.rs (1–265), studies.rs (1–184), interactions.rs (1–183), canvas.rs (1–83), patch.rs (1–504), widget.rs (1–345), src/main.rs (1–114), root and UI manifests, Makefile (1–38), README (1–59). Source AGENTS absent, to be added as authorized. Read parent arc Binding patch behavior and Acceptance and composition, project Authority and current preflight, slice01 CDC verdict and complete walk.rs. Read Oxurack engine construction, tick, reset, canonical inversion/physical-length setters, outputs.rs and length.rs. Loaded installed collaboration-framework and rust-guidelines entrypoints in full in this session, prompt-authoring Required reading and CC intake, API-02/06/20/23/27, identity-and-equivalence and boundaries-and-knowledge. No structured-data query or extra investigation assigned. Other examples and prior design review are reference-only.

Contract readback: The fixed mt-rs space owns original chords and graph, so UI decisions use real choices and retain each visit. A tick produces the actual Oxurack snapshot before gate and byte select a move or explicit hold. Directional thirds apply only to OneClassApart; other relations select from ordered neighbours by byte fraction. Restart reconstructs the engine from the selected seed, preserving reproducibility. The UI model owns controls, bounded 4096-pulse session, and a visual clock with no catch-up, while rendering reads current state after each action. Lock forces q=0 and suppresses LFO; phase follows pulse count. Shared UI must stop on study switch and preserve separate layouts and instances. Existing studies and CLAP pass-through stay intact. G1–G6 require real engine tests, pointer interaction, native image and all named gates. No sibling edits, audio/MIDI generation, installation or publication.

Reading and interpretation are CC attestations. CDC owns independent acceptance.

## Iteration 01 intake

Read cc-prompt-iteration01.md in full, current slice-plan and ledger in full, and retained the initial complete binding model and falsifiable checks. Planning f7cddeb. The optional locked fixture counts third choices separately from catalogue degrees. Eight pulses give indices [3,3,3,1,6,4,2,0] and net −8 degrees, equivalent to −1 modulo seven. The projected recurrence makes no claim about the entire engine. The default fixture and implementation contract remain unchanged.

## Iteration 02 intake

Read cc-prompt-iteration02.md, current slice-plan and ledger in full. Planning 719bcc4. The new AGENTS.md will contain only durable planning pointers and source/documentation facts. Rust-only helpers and both trailers remain task constraints without becoming permanent HG policy. Initial behavior and gates and iteration 01 units remain binding. Return identifies iteration02.

## Iteration 03 intake

Read cc-prompt-iteration03.md and current slice-plan and ledger in full. `rustc --version` exited 0 with `rustc 1.100.1 (20ddd0171 2026-11-25)`. The locked egui-0.36.2 and eframe-0.36.2 registry Cargo.toml manifests each declare rust-version 1.95. This is a dependency floor only. The workspace was tested with 1.100.1; earlier versions remain unvalidated. Generic shipped guidance will use sibling local clones and pinned inputs, with session launch paths reserved for the closing report. Retained prior behavior and gates.

## Repair 04 intake

Read cc-prompt-iteration04.md and current slice plan/ledger in full, retaining the initial binding model and earlier clarifications. Current source aabb9f307b33834772ff32019dd07f9b869bf65f was clean. Confirmed WalkPatch::select called restart, so a pending seed silently replaced the active seed on relation/start changes. The repair will reset from active_seed for selection, and use the pending seed only for explicit restart. Compare full real-engine outputs for both seeds after the control sequence. Re-run all native gates; the default-frame screenshot remains applicable to this seed lifecycle change.

## Repair 05 intake

Read cc-prompt-iteration05.md and current slice plan/ledger in full. Root and CDC observed the Space-to-Walk cable hidden behind other panels and coincident with the TM input. The inspected pre-routing-fix framebuffer is retained as a historical observation in this account. Repair 04 changed only seed reset semantics and its real-engine test. All four native make gates passed again after repair 04, with 23 UI tests. The default Space route will use the TM/Circle corridor and its own right-hand Walk input. Preserve the module/control geometry and drag fallback. Refresh and inspect the native framebuffer, then run all gates again.

## Candidate and validation

HG source aabb9f307b33834772ff32019dd07f9b869bf65f introduced the patch. Repair commit 26aa97178775fcb0212d825c23b9ce4a676ada9a preserves the active seed on selection and routes the default Space cable through the TM/Circle gap to a distinct Walk input. Both commits have the required trailers. The source worktree is clean at the latter commit.

Inputs are mt-rs 4fdcd42d8403995258faa91d58588c58fd5420b2 and Oxurack f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7. `cargo tree -p harmonic-grid-ui -e features --locked` exited 0. The complete 455-line tree contains oxurack-mod-turingmachine and no rack or MIDI-I/O feature or midir dependency. mt-rs uses its default features.

Initial `make check` exited 2 after Clippy reported manual_contains in interactions.rs and field_reassign_with_default in walk.rs. Both tests were corrected. The subsequent checks passed. A first short-context git apply failed before any changes; the same patch applied with --unidiff-zero --recount. Initial native screenshots showed the ambiguous cable routing. They were inspected as pre-repair observations. The canonical screenshot now reflects the final routing.

| Final command | Exit | Observation |
|---|---:|---|
| `make check` | 0 | fmt and Clippy pass, 23 UI tests pass, other workspace test groups 0 |
| `make check-clap` | 0 | signed local bundle, two instances and stereo separate/in-place pass |
| `make check-editor` | 0 | Cocoa two editors, host hit testing, hide/destroy/reopen pass; stereo check passes |
| `make app` | 0 | release app built and locally signed |
| `cargo run --locked -- --study walk --windowed --preview /private/tmp/hg-harmonic-walk-final05.png` | 0 | native 1120 × 720 point window; inspected framebuffer and copied to artifacts/harmonic-walk.png |

The final image shows the Space output and continuous cable in the gap with a separate Walk input. The default screenshot is stopped at Dm7. The pointer and rendered-frame tests exercise live stepping, controls, layout, switching and instance isolation. Model tests compare full real-engine snapshots for active seed 42 and pending seed 99 after selection and explicit restart.

The documented local clone sequence was exercised in /private/tmp/hg-portable-check. Local `git clone --branch feat/arc01-harmonic-walk` of the source worktree, `git clone` of each local dependency, and `git -C ... checkout --detach` at each pinned input exited 0. `cargo check --locked` from the cloned harmonic-grid exited 0. No remote publication, installation or sibling mutations occurred.

All checks are CC attestations. The clock is UI-time only, output is silent, and editor state is per-instance and unsaved. No host synchronization or Bitwig installation was tested. CDC independently reviews the candidate.

## Repair 06 intake and result

Read cc-prompt-iteration06.md and retained predecessors. At clean source 26aa97178775fcb0212d825c23b9ce4a676ada9a, confirmed global numeric shortcuts intercepted the seed DragValue and the 680-point toolbar overlapped zoom out. Commit d5c32cd707ab4fd8d93c2a0287e4c550cd5d6de4 guards keyboard actions with egui_wants_keyboard_input and compresses tabs below 840 points. Normal 1120-point geometry is unchanged, so the inspected routing-05 framebuffer remains applicable.

The first focused compile exposed the egui 0.36 API spelling and Study lacking Debug. The first running seed test expected Recipe for Num2, which selects Neighbours. Corrected the test expectation and restored an accidentally changed existing assertion before the full suite. Both focused tests passed with real widget pointer, Key and Text events. The seed test enters 12345, checks active seed 42 until Restart, checks F is suppressed, then releases focus and verifies Num2. The narrow test clicks Walk and zoom out at 680 × 490.

| Final command | Exit | Observation |
|---|---:|---|
| `cargo test --locked -p harmonic-grid-ui seed_editor_owns_numeric_keys_until_restart -- --nocapture` | 0 | real seed editor and shortcut negative control |
| `cargo test --locked -p harmonic-grid-ui narrow_toolbar_keeps_last_tab_and_zoom_out_separate -- --nocapture` | 0 | narrow tab and zoom hit regions |
| `make check` | 0 | 25 UI tests pass, fmt and Clippy pass |
| `make check-clap` | 0 | two instances and stereo buffers pass |
| `make check-editor` | 0 | Cocoa two editors, hit testing, hide/destroy/reopen and stereo pass |
| `make app` | 0 | release app built and locally signed |

Source worktree clean at d5c32cd707ab4fd8d93c2a0287e4c550cd5d6de4. Earlier native screenshot and gate observations above remain historical evidence. CDC independently reviews this candidate.

