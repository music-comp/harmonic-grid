# Explore the shared performance clock

Run the standalone study from the workspace with

```sh
cargo run --locked -- --study walk --rhythms --windowed
```

The Rhythm patch window exposes six sources, six destinations and the
registered voice monitor below them. Close it with its title-bar close button
and reopen it from **Rhythm patch** in Walk. On a small window, scroll within
the patch to reach the monitor. This study is silent. It sends no MIDI and
generates no audio. The monitor distinguishes adopted pitches, targets,
scheduled attacks and accepted preview gates.

## Follow the clock

One quarter contains four sixteenth subdivisions. Subdivision zero initializes
the starting chord without consuming a harmonic decision. By default Harmony
makes one decision at each positive quarter boundary. Click **Step** four
times to see DAC bytes 63, 127, 255 and 254 and targets Fmaj7, Am7, Fmaj7
and Fmaj7. **Start** advances the clock one subdivision at a time. **Stop**
pauses it. Long or backward frame gaps reanchor the display. Changing the
start or relation resets the session with the active seed. **Restart** applies
the pending seed.

## Patch independent rhythms

Select a source on the left and click a destination on the right, or drag
the source to the destination. A source can feed several destinations.
The × beside a destination disconnects it. **Clear routes** restores default
destination behavior while retaining source settings. **Reset patch** also
restores source settings.

Harmony advances the decision engine once when its pulse is due. Articulation
and Voice 1–4 have independent pulse masks and cannot advance Harmony.
Unpatched voices follow new targets immediately. Unpatched Articulation has
no pulse. At subdivision zero the starting target is available without a
harmonic decision.

Choose Division for a period and phase, Euclidean for hits, steps and forward
rotation, or Turing for a register bit (0 is newest). Each Turing source has
its own seed, physical length and inversion probability q. It advances on every
subdivision independently of its connections. Editing pattern, length or q
preserves the source stream. Changing its seed prepares that source alone.
Divisions and Euclidean patterns retain phase against the clock.

## Inspect the registered voices

The Pitch Circle shows the original catalogue chord's pitch classes. The
registered monitor shows each stable voice's current pitch > latest target.
A **Waiting** lane has a different current pitch from its target. Voice
numbers remain attached to lanes even when delayed notes coincide or cross.
A pulse adopts only the latest target for its own lane. Articulation exposes
an attack on the adopted pitches and leaves pitches unchanged. Harmony is resolved first, then due
voices adopt their targets, then articulation intent is reported.

Choose **Root position**, **Close**, or **Open** and an octave window from
C0–C2 through C6–C8. C4 is MIDI key 60. The default C3–C5 window and Close
start at D3 F3 A3 C4. Changing mode or window restarts with the active seed
and aligns all lanes. Contrary motion and custom voice constraints remain
future strategies.

To reproduce the delayed bass, leave the defaults at seed 42, length 16,
q 0.5, LFO off and 1 class. Connect source 1 to Harmony, source 2 to
Articulation and source 3 to Voice 1. Start the clock and observe:

| Subdivision | Catalogue | Target MIDI keys | Current MIDI keys |
|---|---|---|---|
| 0 | Dm7 | 50 53 57 60 | 50 53 57 60 |
| 4 | Fmaj7 | 52 53 57 60 | 50 53 57 60 |
| 8 | Am7 | 52 55 57 60 | 50 55 57 60 |
| 9 | Am7 | 52 55 57 60 | 50 55 57 60 |
| 10 | Am7 | 52 55 57 60 | 52 55 57 60 |

At 8 the current pitches form D7sus4, a temporary combination outside the
selected walk. At 9 articulation alone leaves the waiting bass in place.
Disconnect Articulation for the legato comparison. The pitch streams stay
identical. A later voice pulse skips any obsolete intermediate target.

## Run the Rust examples

```sh
cargo run --locked -p harmonic-grid-engine --example rhythm_walk
cargo run --locked -p harmonic-grid-engine --example voiced_walk
cargo run --locked -p harmonic-grid-engine --example rendered_walk
```

The second example prints the fixture and observations at harmonic pulses 56
and 112. With length 8, q 0 and Lock enabled, the DAC bytes repeat
3f, 7e, fc, f9, f3, e7, cf, 9f. At pulses 56 and 112 the original member
is Dm7. Close targets 48 50 53 57, Open targets 48 50 57 65, and Root
position returns to 50 53 57 60. Open begins at 48 53 57 62. These
observations establish the stated points in the bounded register. They
do not establish a whole-voicing period of 56.

## How targets are prepared

The original mt-rs catalogue owns the chord identities. Root position uses
ascending thirds from the lowest root in the window. Close enumerates four
distinct chord classes within 12 semitones. Open uses spans of 13–24
semitones. Preparation evaluates candidates with mt-rs minimum movement,
then breaks ties by the number of moving voices and lexicographic keys.
The assignment uses the previous complete target, so delaying a lane cannot
change future target selection.

One mode and window has at most 256 prepared target states. The immutable
heap table stores the selected transition to each of seven members. Runtime
adoption and snapshots use fixed-size state and perform no allocation,
candidate search or note construction. Preparation and configuration changes
may allocate. The observation ring retains 256 decisions while the clock
continues. The silent renderer owns preview note gates. The separate Notes
product follows host transport and sends native note events to an instrument.
See the [Zebra performance lesson](zebra-performance.md) for the host route.

## Inspect rendered notes

Open the actual silent renderer controls and rhythm patch together.

```sh
cargo run --locked -- --renderer --windowed
```

The renderer starts with the current chord's preview gates. In the Rhythm
patch connect source 1 to Harmony, source 2 to Articulation and source 3 to
Voice 1. Leave the other voices unpatched. Set Clock tempo to 60, then
**Restart** and **Start** with seed 42, length 16, q 0.5, LFO off and 1 class.
The lane cards show current and target pitches, waiting state and accepted
gates or pending attacks. The renderer window shows the newest accepted
events first, in absolute samples at 48 kHz. Its bounded log reports how many
older events were overwritten. **Stop** releases preview gates. **Start**
resumes. **Panic** disables attacks and releases gates. Use **Start** to resume
after panic. **Recover** clears an output fault after successful cleanup.
**Restart** starts a new sample epoch.

At 60 BPM the two routes produce these events in order, using channel 1 and
velocity 96 for note ons. Offs have velocity 0.

| Subdivision | Sample | Delayed bass with articulation |
|---|---:|---|
| 0 | 0 | On 50, 53, 57, 60 |
| 4 | 48000 | No events, bass remains 50 with target 52 |
| 8 | 96000 | Off 53, On 55 |
| 9 | 108000 | Off 50, 55, 57, 60, then On 50, 55, 57, 60 |
| 10 | 120000 | Off 50, On 52 |

At subdivision 8 the adopted pitches form D7sus4 while the target is Am7.
Articulation at 9 reattacks the adopted pitches without moving the waiting
bass. Voice 1 adopts 52 at 10. Disconnect Articulation and restart to compare
legato. The harmony and pitches are identical, with the events at 9 absent.
The `rendered_walk` example prints both complete traces and the owned keys at
each subdivision. If the trace differs, restore the default patch and check
the seed, register, mode, tempo and three routes before restarting.

Channel is displayed as 1–16 and velocity as 1–127. Sustain holds a gate
until a change, reattack or cleanup. Clear Sustain to use a duration of
1–10000 ms. Retrigger voice reattacks an unchanged pitch on a voice pulse.
Detached ms inserts a gap before reattacks and Strum ms spaces new attacks in
stable voice order. Both range from 0 to 250 ms. Scalar changes apply to future
attacks and retain existing deadlines. Changing channel releases old-channel
gates before starting new ones. A shared key has one aggregate gate. Ordinary
owner transfers sustain it, while an explicit retrigger of one owner
reattacks the shared key. A finite duration starts at the accepted onset,
including any strum or gap delay.

The Rust renderer accepts a synchronous fallible event sink. If a sink rejects
an event, the renderer stops new attacks and retains every acknowledged gate
that still needs an off. Cleanup retries owned offs in bounded passes.
Recovery requires successful cleanup and an explicit enable. Times use the
first causal sample at or after the requested millisecond offset. Invalid
settings and backward times are rejected. The preview records events locally
and sends no MIDI or audio. The separate Notes plug-in sends native host note
events. Hearing them requires a routed instrument.

## Native Notes generator

For a complete host setup and the two delayed-bass comparisons, follow the
[Zebra performance lesson](zebra-performance.md).

Build the separate generator with `make check-notes-clap`. The signed bundle
is `target/Harmonic Grid Notes.clap`. The stereo preview remains a separate
product. Notes has no audio ports, no note input and one native CLAP note
output. Its normal host parameters are organized into Performance, Walk,
Voicing, Renderer and six Source remote-control pages. Open the Notes editor
to see the shared patch. The editor reads actual published snapshots and
edits those same host parameters. It can be closed while playback continues.
Snapshot loss is shown separately from the musical history and event limits.
After reopening, Updating remains visible until a newer snapshot arrives.

Place Harmonic Grid Notes before a compatible instrument. Set the host tempo
to 60 BPM, leave the transport stopped, enable Arm and start playback.
The default generator starts at D3 F3 A3 C4. At subdivisions 8, 9 and 10
the delayed-bass trace follows the table above. Set Articulation source to 0
and restart playback for the legato variant. If there are no notes, check Arm,
Bypass, transport playback, host tempo and beat position, and the instrument
routing. Stop or disarm to release held notes. Some instruments need time
to load a preset. For the Zebra comparison, select the preset while stopped
and let it settle before starting. A cold offline start missed opening audio
despite receiving the initial notes.

The six Performance route controls range from 0 to 6. Zero restores the
destination's default. Values 1–6 select a source. The defaults are Harmony 1,
Articulation 2, Voice 1 source 3 and Voice 2–4 source 0. A route edit takes effect
at the next subdivision without restarting the streams. Bypass and disarm
release held notes. A transport seek, loop, play restart or host reset starts
a fresh seeded epoch. The clock requires a valid host beat position and tempo
from 30–240 BPM, a rate of 8–384 kHz and blocks of 1–8192 samples.

In **Rhythm patch**, select a source and click a destination, or drag between
their sockets. A source can feed several destinations. Click × to disconnect.
Use **Clear routes** for default destination behavior and **Reset patch** to
restore the source bank as well. **Renderer controls** opens the event and
gate settings. The voice cards show current and target pitches, waiting lanes
and acknowledged gates. The circle shows the original walk chord.

For an independent reattack rhythm, route Articulation to another source,
such as Source 5. Harmony can independently use Source 4 for a decision
opportunity on every subdivision. Set any Voice route to a source to delay
or repeat its adoption. Changes are applied on subdivision boundaries.
Panic disarms Notes and releases its owned gates.

Walk exposes the pending harmonic seed, Restart, length, q, Lock, LFO, start
and relation. Toggle Restart to apply the pending seed. Start, relation,
voicing mode and window changes preserve the active seed. The three voicing
modes and seven windows use prepared tables. Saved host state restores the
requested settings and starts a fresh performance; it does not save the live
random state or history. Restart and Reset sources act on either toggle edge.

Each Source page has Kind, Span, Phase/rotation, Hits, Turing bit, TM length,
q and Seed. Phase wraps modulo Span and Hits is limited to Span. Division
uses Span as its period, Euclidean uses Span as its step count, and Turing
reads the selected bit. Pattern, length and q edits preserve the stream.
A seed edit prepares and replaces only that source. Reset sources reprepares
all six with their current settings. The host seed range is 0–65535.

Renderer exposes channel 1–16, velocity 1–127, Sustain, duration 1–10000 ms,
Retrigger voice, Detached 0–250 ms and Strum 0–250 ms. Scalar changes affect
future attacks. Channel changes release old-channel ownership before new
attacks. Output rejection retains acknowledged keys for bounded cleanup;
disarm and rearm or explicitly reset to recover.

## Preparation and limits

Activation prepares 64 fresh starts for the current configuration. A worker
refills in batches of eight at a low-water mark of 32. Requests, ready results
and retirement have capacities 8, 16 and 128 respectively. Audio never waits
for preparation. An unprepared seed, start or relation, or an exhausted
reserve, may leave the generator preparing without new attacks. Once the
matching state is ready, it starts at subdivision zero without replaying
missed time. Unlimited immediate offline resets are not guaranteed. Ordinary
playback continues beyond the 256-decision observation history limit.

Run `make check-notes-clap-rt` for the separate debug allocation-guard bundle
and native ABI checks. This build does not replace the normal signed bundle.
The generator produces events only. Hearing the result requires an instrument
and a host route.
