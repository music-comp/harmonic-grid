# Play the harmonic walk through Zebra

Harmonic Grid Notes sends note events to an instrument. Zebra makes the sound.
This lesson compares two performances of the same walk. The articulated version
reattacks the currently held pitches while the bass waits. The legato version
keeps those pitches held until the bass adopts its new target.

## Build and discover

Follow the [local checkout instructions](harmonic-walk.md#prepare-local-checkouts)
first. They pin the sibling libraries and explain the tested Rust version.
From the Harmonic Grid checkout run

```sh
make check-notes-clap
```

The normal signed bundle is `target/Harmonic Grid Notes.clap`. The stereo
preview is a separate product, built with `make check-clap`. To check the
native editors in a graphical macOS session, run `make check-notes-editor`
and `make check-editor`. The separate `make check-notes-clap-rt` target
checks a debug allocation-guard bundle. Use the normal bundle for music.

To make Notes available in Bitwig, close existing Notes instances and copy
the normal signed bundle to your CLAP plug-in folder. On macOS the usual
user folder is `~/Library/Audio/Plug-Ins/CLAP`. Preserve any existing bundle
you need before replacing it. Verify the copied bundle with

```sh
codesign --verify --strict "$HOME/Library/Audio/Plug-Ins/CLAP/Harmonic Grid Notes.clap"
```

In Bitwig's plug-in locations, add or rescan the user CLAP folder if needed.
Create a scratch instrument track. Place **Harmonic Grid Notes** before
**Zebra** in the device chain. Notes has a native note output and no audio
ports. The preview named **Harmonic Grid** passes stereo audio through and
does not generate notes. If the instrument stays silent, check the device
order, instrument enable and track/master output before changing the walk.

## Set up the comparison

Set the project to 60 BPM, 4/4, 48 kHz and a 512-sample buffer. Use a stopped
transport and select a Zebra preset. Positive Organ gives a sustained
reference. Pop Piano 2 - bright gives a clearer attack. Let the preset finish
loading while stopped. A cold offline start has delivered the correct opening
events while missing opening audio. Allow the instrument to settle and check
the first chord when playback starts.

Open Notes' device controls or its remote-control pages. The floating editor
is optional. New instances start disarmed. Set the following values, or
verify them against the defaults.

| Page | Setting | Value |
|---|---|---|
| Performance | Arm, Bypass | Off while setting up, Off |
| Performance | Harmony source, Articulation source | 1, 2 for articulated |
| Performance | Voice 1 source, Voice 2–4 source | 3, 0, 0, 0 |
| Walk | Seed, Length, q | 42, 16, 0.5 |
| Walk | Lock, LFO | Off, Off |
| Walk | Start member, Relation | 1 (Dm7), One class apart |
| Voicing | Voicing mode, Window | Close, 3 (C3–C5) |
| Renderer | Channel, Velocity, Sustain | 1, 96, On |
| Renderer | Retrigger voice, Detached ms, Strum ms | Off, 0, 0 |

Leave the six Source pages at their defaults. Each has its own seed and
stream. The default TM length is 8 and q is 0.5 for all six.

| Source | Kind and pattern | Seed |
|---|---|---|
| 1 | Division, Span 4, Phase 0 | 43 |
| 2 | Euclidean, Span 16, Hits 1, rotation 9 | 44 |
| 3 | Division, Span 16, Phase 10 | 45 |
| 4 | Division, Span 1, Phase 0 | 46 |
| 5 | Euclidean, Span 16, Hits 5, rotation 0 | 47 |
| 6 | Turing, bit 0 | 48 |

If you have changed the bank, toggle **Reset sources** after restoring the
source settings to reprepare their streams. In the shared editor, **Reset
patch** restores the default bank and clears the routes. Restore routes
1/2/3/0/0/0 afterward. Clearing a route selects its default behavior.

Enable **Arm**, then press the host's **Play** from the start. Arm permits
notes when the host runs. The editor's Clock follows host transport, shows
tempo and status, and offers Arm, Panic and Restart. Standalone Walk has
its own Start, Stop and Step controls.
Closing the Notes editor leaves the host performance running. On reopening,
Updating remains until a newer snapshot arrives. If no notes sound, check
Play, Arm, Bypass, host tempo and beat position, then the Zebra preset and
audio route. Preparing can indicate a pending configuration.

## Hear the delayed bass

The walk starts at Dm7 and moves to Fmaj7, then Am7. C4 is MIDI 60.
At 60 BPM each sixteenth lasts 0.25 seconds. The intended chord and the
registered notes can differ while a lane waits.

| Subdivision | Time | Walk target | Current MIDI keys | Articulated events |
|---|---:|---|---|---|
| 0 | 0 s | Dm7 | 50 53 57 60 | On 50, 53, 57, 60 |
| 4 | 1 s | Fmaj7 | 50 53 57 60 | None |
| 8 | 2 s | Am7 | 50 55 57 60 | Off 53, On 55 |
| 9 | 2.25 s | Am7 | 50 55 57 60 | Off 50, 55, 57, 60, then On 50, 55, 57, 60 |
| 10 | 2.5 s | Am7 | 52 55 57 60 | Off 50, On 52 |

The current pitches at subdivision 8 form D7sus4. With Positive Organ,
listen for the held bass while the upper voice moves. With Pop Piano 2 -
bright, listen for the global reattack at 2.25 s and bass adoption at 2.5 s.
The Pitch Circle shows the intended walk chord. The voice cards show current
and target pitches, waiting lanes and gates accepted by the note sink.
Accepted gates describe sent events, and the instrument determines the sound.

Stop and let the tail decay. Change **Articulation source** to 0, return to
the start and play again. This is the legato variant. The pitch trace stays
the same and the four reattacks at 2.25 s disappear. Compare both through
the same preset and gain. Return Articulation to 2 for the first variant.
If the opening sounds incomplete, stop, allow the preset to settle and try
again. Check the beginning itself before judging the comparison.

## Change one rhythm at a time

The six Performance routes accept 0 through 6. A positive value selects a
source and 0 selects the destination's default. Multiple destinations may
share a source. In the editor, **Rhythm patch** lets you select or drag a
source to a destination. Click × to disconnect. The same routes are available
as ordinary host parameters.

1. Begin with 1/2/3/0/0/0. Change Harmony source to 4 for a decision
   opportunity on every subdivision. Leave the other routes unchanged.
   Restore Harmony to 1 to return to quarter-note opportunities.
2. Change Articulation source to 5 for the five-hit Euclidean pattern.
   This reattacks the adopted pitches on its own rhythm. Restore 2 or choose
   0 for no global articulation.
3. Voice 1 on source 3 waits for its own pulse. Set Voice 2 to 4, Voice 3
   to 1 and Voice 4 to 2 to give each lane its own adoption rhythm. Change
   one route at a time and watch the voice cards. A lane can adopt a newer
   target directly when its pulse arrives. Its pitch may already match.
4. Set two destinations to the same source to hear fanout. Disconnect either
   one with 0 and observe the other continue. Restore 1/2/3/0/0/0 for the
   delayed-bass comparison.
5. On a Source page choose Division and adjust Span and Phase. Choose
   Euclidean and adjust Hits, Span and rotation, or choose Turing and select
   bit 0–6. Phase wraps modulo Span and effective Hits is capped at Span.
   Requested fields can retain larger values when Span shrinks. Increasing
   Span can make those values effective again.

Each source advances independently of its routes. Pattern, length and q
edits preserve its stream. Editing a source seed prepares a replacement for
that source alone. **Reset sources** acts on either toggle edge and
reprepares all six using their requested settings. Watch the source revision
and seed readout for the handoff.

## Restart, save and recover

The Walk seed is pending until **Restart** changes state. Either toggle edge
applies it. The active seed and next seed are shown separately when a fresh
snapshot is available. Start, relation, voicing mode and window changes
restart using the active seed. Length, q, Lock and LFO affect subsequent
decisions. Lock suppresses inversion and LFO modulation. The optional LFO
varies q over 32 decisions.

Saving a host project retains requested settings. Reopening restores the
configuration for a fresh performance. Live random state and history are
not serialized. A seek, loop or transport restart begins a fresh seeded
epoch. Stop, disarm and Bypass release owned notes. Panic disarms Notes.
If output fails, cleanup retries acknowledged note releases. Disarm and
rearm after cleanup to recover.

Renderer Sustain holds notes until a pitch change, reattack or cleanup.
With Sustain off, Duration ms ranges from 1 to 10000. Retrigger voice
reattacks an unchanged pitch on its voice pulse. Detached ms and Strum ms
range from 0 to 250. Strum spaces new attacks by stable lane order.
Scalar edits affect future attacks and keep existing deadlines. Changing
channel releases the old channel's gates before new attacks. Shared keys
have one aggregate gate.

The host clock needs a valid beat position and 30–240 BPM, an 8–384 kHz
sample rate and blocks of 1–8192 samples. Activation prepares 64 starts.
A background worker refills in batches of eight at or below the low-water
mark of 32. Unprepared seed, start or relation changes and an exhausted reserve
can defer a start. When ready, playback begins at subdivision zero without
catching up missed time. Immediate repeated offline restarts have a bounded
reserve. Check Preparing and the resource status before retrying.

The editor reads published observations and edits host parameters. Updating
means no fresh observation is available. Snapshot loss and the bounded
history/event counts are separate. Playback continues when the editor is
closed or observations are dropped. A fresh view and accepted sent gates
help diagnose routing, while the instrument's audio output confirms sound.
