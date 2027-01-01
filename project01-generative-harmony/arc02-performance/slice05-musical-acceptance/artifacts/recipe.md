# Slice05 trial recipe

**Final status2027-01-01:** all M1–M5 and Arc02 accepted at c10/native3a/installed d98af78c. Trial01, exact Operator verdict and trial02 complete the live evidence; fresh final Sol composition review accepted. P3 remains separate. Historical recipe/setup below is retained; final actual state was stopped1.1.1/30BPM/Arm On/routes restored/window On/solo/loop Off/unsaved, sustained timbre/current preset unclaimed.

## Candidate and evidence

The documentation commit is cadce22ff5f2109eb27822de7c53eaee7ce2e1b2.
Its four Markdown changes leave the executable source at
3a558cdfc14a215ef9d753678b8bd6d80f68f9ca unchanged. The normal frozen
Notes executable SHA256 is
d98af78caa295728c3c6fb3b6254a12a5076358c850e3702fd00f57d8d2e17fa.
The root-verified frozen bundle is
/private/tmp/harmonic-grid-arc02-current-3a558cd/Harmonic Grid Notes.clap.
The root installation receipt and actual-synth comparisons are in
root-zebra-current.md. The tested sibling revisions are mt-rs
4fdcd42d8403995258faa91d58588c58fd5420b2 and Oxurack
f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7.

The source lesson is docs/zebra-performance.md. The native/editor checks
at 3a558cdf passed 70 workspace tests and the specified native gates.
Root's installed Notes to actual Zebra retest produced 34 matching events.
Five warmed actual-synth takes matched 116/116 events. Root reports the
corrected frozen takes byte-identical to 555's takes and at most one
16-bit PCM code different from the early takes. The installed comparison
has the specific differences recorded in root-zebra-current.md.
These observations do not establish live Bitwig playback or Operator
acceptance.

## Live setup for root

Use the prepared scratch project in Bitwig 6.1.10 with Zebra 3.0.2
(`com.u-he.Zebra3`). Verify discovery of Harmonic Grid Notes
(`org.music-comp.harmonic-grid.notes`) and place it before Zebra on an
instrument track. Keep the stereo preview unchanged. Record the actual
host settings, device order, preset, gain and controls before the trial.
The prepared settings are 60 BPM, 4/4, 48 kHz and 512 samples.
Select Positive Organ or Pop Piano 2 - bright while stopped and allow
Zebra to settle. The original cold offline attempt missed opening audio
despite correct initial events. Check the opening itself.

## Exact comparison

Start disarmed, Bypass off. Use the Performance page with Harmony 1,
Articulation 2, Voice 1 3, Voice 2–4 0. Walk uses Seed 42, Length 16,
q 0.5, Lock off, LFO off, Start member 1 (Dm7), Relation One class apart.
Voicing is Close, Window 3 (C3–C5). Renderer uses Channel 1, Velocity 96,
Sustain on, Retrigger voice off, Detached ms 0 and Strum ms 0.
Leave the six source pages at their defaults.

| Source | Kind | Span / phase or hits / rotation | Seed |
|---|---|---|---:|
| 1 | Division | 4 / 0 | 43 |
| 2 | Euclidean | 16 / 1 / 9 | 44 |
| 3 | Division | 16 / 10 | 45 |
| 4 | Division | 1 / 0 | 46 |
| 5 | Euclidean | 16 / 5 / 0 | 47 |
| 6 | Turing bit 0 | Span16 unused by Turing; bit0 | 48 |

All source TM lengths are 8 and q is 0.5. Enable Arm and Play from
the start. For the legato variant stop, change only Articulation to 0,
then Play from the start. Let tails decay between takes. Compare through
the same preset and gain before changing the sound.

| Subdivision | Sample | Expected note events with articulation |
|---:|---:|---|
| 0 | 0 | On 50, 53, 57, 60 |
| 4 | 48000 | None, bass 50 waits for 52 |
| 8 | 96000 | Off 53, On 55 |
| 9 | 108000 | Off 50, 55, 57, 60, then On 50, 55, 57, 60 |
| 10 | 120000 | Off 50, On 52 |

At subdivision 8 the walk target is Am7 and current pitches form D7sus4.
At 9 the articulated variant reattacks the current pitches. The legato
variant omits those events. At 10 both adopt the bass target. Native
events establish this fixture. Record actual heard attacks and tails
separately.

## Remaining live observations

- [x] Trial01 records actual discovery/pre-Zebra order, fresh piano disarmed
  default, Arm/play and direct organ/piano hearing. See live-bitwig-2027-01-01-trial01.md.
  User-modified organ Relation/LFO do not establish the exact default fixture.
- [x] Accepted Arc02 listening: organ/piano heard, same-piano Articulation2→0 A/B
  observed, and Duncan explicitly accepted both variants after comparison. No
  controlled organ A/B or independent live pitch/event-time measurement claimed;
  fresh final A5 review accepts the recorded coverage. See trial01/M5 receipt.
- [x] Trial02 independently read-back H→4, Art→5, V1→6, V2→4 sharedH,
  V4→2, V3→1, V2→0 alone, restored all defaults; continuous changing sound.
  Inner source settings/seeds not inspected; exact law/independence in native proof.
- [x] Trial02 closed-window playback continued; reopened during playback and
  Duncan directly confirmed fresh targets/waiting voices/gates. Root saw arranger only.
- [x] Trial02 disarm/rearm, actual HG device-power bypass/re-enable, two bounded
  start-stop-reset cycles, actual two-bar wrap/opening repeat and final silence.
  No host offline stress/Preparing/counter claim; native exact bounds retained,
  no unlimited immediate offline guarantee.
- [x] Post-comparison2027-01-01: “I heard the difference and accept both for Arc 02”.
  See operator-acceptance-2027-01-01.md. M5 satisfied; remaining M3/M4 evidence
  still required before final closure. Earlier pre-A/B feedback retained separately.

The checked live dispositions above are backed by the named root/Operator
receipts and are separate from the expected native trace. Audio and the
Bitwig project remain outside the repositories.

Wording followup cc-prompt-iteration01.md is committed at
c10cedd595d997238f03f47ac402145a103af761. It clarifies the Clock's
transport/tempo/status display and the refill threshold at or below 32.
The native candidate and live checklist remain unchanged.
