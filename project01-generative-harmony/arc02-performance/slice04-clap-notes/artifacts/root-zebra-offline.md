# Root actual Notes → Zebra offline evidence

Root relayed this completed actual-synth run while Mac lock prevented live Bitwig control. Source Notes `d2526547f99224a924e7a5990561addcbc9894cd`, installed executable SHA256 `97b260b7d055ac7ef0da60b16fa0701665243fed0bb90692745a2faee2b73a12`, verified by root. Actual target `com.u-he.Zebra3` CLAP3.0.2, factory07 Keys & Classics patches,48kHz, blocks≤512,60BPM. Temporary Rust native host `/private/tmp/hg-zebra.XB9yGjhP` passes Notes' native event structs unchanged into Zebra,8seconds play then3seconds stop/decay. No audio asset is stored in either source/planning repo.

| Take in user Documents/ChatGPT/Bitwig 2/Harmonic Grid - Arc 02 | Actual preset | Harmony/Articulation/Voice1 | Evidence log |
|---|---|---|---|
| 01 - Positive Organ - delayed bass.wav | Positive Organ.h2p | 1/0/3 | sustain.log |
| 02 - Pop Piano - legato.wav | Pop Piano 2 - bright.h2p | 1/0/3 | tied.log |
| 03 - Pop Piano - reattack.wav | Pop Piano 2 - bright.h2p | 1/2/3 | attack.log |
| 04 - Positive Organ - immediate bass.wav | Positive Organ.h2p | 1/0/0 | follow.log |
| 05 - Positive Organ - faster harmony.wav | Positive Organ.h2p | 4/0/3 | sixteenths.log |

Other voices0; seed42,length16,q.5,LFOoff,Close,C3–C5,velocity96,Sustain,zero strum. Common saved gain0.5 (−6dB); source logs retain raw peaks/tails. User folder also contains Listening guide.md and Note events.csv. Root reported hearing organ, legato/articulated piano, reattack2.25seconds and bass2.5seconds. In piano comparisons reattacks108000/300000 occur only for articulated take. All four held keys release at stop8seconds; saved audio falls below−65dBFS by8.95seconds. These are root's actual-synth/audio observations, not a CDC re-render or Duncan's personal musical verdict.

Cold-start negative control retained: initial runs without stopped preroll delivered notes at0 but missed opening audio. Root preserved cold-start.rs and cold logs. Warmed saved runs process64 stopped blocks after preset load before starting transport. This settles actual Zebra while the disarmed/stopped Notes controller consumes no harmonic decision; musical relative0 still starts with seed42 and four initial notes. Document this practical warmup for final live recipe; do not relabel cold failure as a successful opening.

CDC read the listening guide, enumerated actual saved files and inspected selected PRESET OK/PEAK/tail log lines. Native host main.rs SHA256 `460480988ec933fd597aee18cea7c7cc30d7857a911684c0b35e4339d8d3db0e`; cold-start.rs SHA256 `e02a89650e42754845c53afbc578e1b5da34c60918952f509d5dae5de38d9209`. Full logs/temp source remain at the root path above. This supports the real NoteEffect→synth boundary beyond the synthetic checker.

Root additionally saw installed Notes metadata reading in BitwigStudio.log at2027-01-01 04:14:34.426CST. Direct Bitwig playback/discovery interaction, final assembled source retest and Operator acceptance remain open C4/slice05/A5. Supplemental offline rendering does not close them. Root is coordinating unlock and live host work; source agents continue complete Part B.
# B1 supplement relayed by root

Root tested the actual normal d99dcad53f0b8cfe75496e605cf35df36d4f5612 Notes bundle, executable69b14dafa11790910ae1d7248449827a96fa1a1067610a3bc7ae0154ce6b4b39, against the same actual Zebra route. Warm piano produced the same34 events and a byte-identical WAV versus early candidate, SHA256 da44a7d5c8bcf7ae2c5854340ba220832a034f9ec6fac41d55868aa307a1bde0. Also two twelve-bar90BPM actual Zebra tracks, organ routes1/0/3 and piano1/5/3 (Harmony/Articulation/Voice1; other voices0), shared delayed bass and no hanging tail reported. Logs /private/tmp/hg-zebra.XB9yGjhP/{b1,ground,five}.log. Root heard/tested these; CDC did not claim rerender/hearing. Direct Bitwig remains locked/pending. This supplemental actual-synth result leaves actual Bitwig and Duncan's musical acceptance open; no audio files copied into Git.

