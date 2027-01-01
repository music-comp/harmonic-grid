# Live Bitwig trial01 — partial musical acceptance

Root relayed actual UI/log/system-loopback observations from approximately11:02–11:04 CST on2027-01-01 after Duncan resumed: “Okay, Mac's unlocked! Let's hear this thing in Bitwig!! :-D”. CDC records/disposes this scoped evidence; CDC did not operate Bitwig or independently listen to this recording. No source/CC/UI action, settings reset or audio copy into Git.

## Candidate and session

Root verified installed strict signature and executable SHA256 **d98af78caa295728c3c6fb3b6254a12a5076358c850e3702fd00f57d8d2e17fa**, native source3a558cdf, docs/source headc10cedd5. Actual user CLAP path ~/Library/Audio/Plug-Ins/CLAP/Harmonic Grid Notes.clap; engine log11:00:15.601 identifies org.music-comp.harmonic-grid.notes. Actual Bitwig Studio6.1.10, scratch project New3,60BPM,4/4,48kHz/512 as prepared. Zebra tracks Positive Organ and Pop Piano2-bright are at−10dB.

## Organ — root transport action and direct hearing

Duncan had already inserted Notes and altered Relation and LFO on the Positive Organ track before root visited. Inspected controls: LFO On, Harmony1, Articulation2, Voice1=3, Voice2=0, Arm On; Notes before Positive Organ. The particular Relation value, active/requested seed and other uninspected fields are not established by this receipt.

Root pressed Play from1.1.1. The first organ chord was clearly audible promptly through system loopback, followed by a sustained harmony change and swell, with live track/master meters. Root stopped at about6.5seconds; meter became quiet before the next take, then transport returned to start. This establishes real end-to-end operation and one observed stop/quiet recovery. It does not establish default seed/relation, exact pitches or the approved subdivision timing; LFO was explicitly On.

## Piano — routing correction, user takeover and direct hearing

Initial Everything-search double-click appended Notes **after** piano. Root corrected insertion using + before piano, Note FX search Harmonic Grid Notes and double-click result; verified pre-instrument Notes with **disarmed default**. A duplicate disappeared while Duncan took controls (engine log11:03:49); root then verified a single Notes before Zebra piano, with piano Solo On. Retain this placement/duplicate attempt; it is not evidence that the final intended route failed.

Duncan took over Arm/play. Engine log11:04:14.004 records Change Arm. UI: Arm On, Harmony1, Articulation2, Voice1=3, Voice2=0; yellow note indicators, actual track/master audio. Root's actual loopback at approximately20–26seconds in the capture heard several clear piano attacks, including a stronger chord and ringing tails. These capture-relative times are not asserted as musical subdivision positions. Uninspected seed/relation/remaining controls and exact pitches/timing are not inferred.

Recording outside Git: /Users/oubiwann/Documents/ChatGPT/Bitwig 2/Harmonic Grid - Arc 02/Live in Bitwig - Pop Piano.wav. CDC readback:605056bytes; SHA256 **34bb355708c27b4ec9bafc072b54cc4dd42f76544b171fa2830c6e1fe4aea320**. File existence/hash verified; no CDC acoustic/pitch analysis claimed.

## Piano A/B and exact user feedback — subsequent root receipt

Duncan replied **“Sounds good! Go ahead with the comparison”** when root asked how the live organ and piano sounded. This positive feedback and permission predate the following A/B; they are not a post-comparison verdict.

Root completed the real A/B on solo Pop Piano2-bright, using the same piano and fresh Notes with visible defaults Harmony1/Articulation2/Voice1=3/Voice2=0. Reattack take played from bar1: prompt first chord, clear single motion, full chord reattack, then a single bass change and upper movement; stopped at5.99seconds. Root changed **only Articulation source to0** (engine log11:06:42.936), replayed from bar1 and heard the opening chord followed by two clearly separated new single attacks without the intervening chord reattack, decay; stopped at10.63seconds, meters quiet, transport back to1.1.1. Articulation restored to2 (log11:08:19.824). This is an actual same-piano two-variant audible comparison consistent with the intended native fixture, not independent live note/pitch/event-timestamp measurement. Only reported controls are asserted as visually checked.

Root repeated the legato capture while toggling the plug-in window button off/on during the same Play. Transport advanced0.458→2.719→4.330 with clean uninterrupted piano; stopped at5.407. No floating editor contents were available, so this does **not** verify actual Bitwig snapshot freshness or current readouts on reopening.

Saved user recordings, outside Git:

- Live - 01 Piano reattack.wav: root-reported7.52s, acoustic onset0.260s, below−62dBFS at6.480s.
- Live - 02 Piano legato.wav: root-reported7.38s, acoustic onset0.850s, below−62dBFS at6.484s.
- Live in Bitwig - Reattack then legato.wav: combined comparison.

CDC file/hash readback (no acoustic analysis): reattack **b346dfc0c5e7da56fd0e37baa8c07a52a309fe9c1a36bff2d943d6fd8206f8a5**; legato **46386da8c89c749539470c6522dfb604f3245785cb02a87bb8686e14d73f4d32**; combined **b5d25b16ec38076d3bf30177fcdd350bf5016a865fed2ddc7fc1223a5c23b9a6**.

These acoustic times are relative to each capture file, not generator event offsets/latency measurements. Files live alongside the earlier Pop Piano recording in the user folder named above. Root left transport stopped at1.1.1, piano Solo, Arm On and Articulation2. Duncan took controls and requested a short comparison; root paused further interventions. No further trial by CDC.

## Scoped disposition and remaining work

- **M1 done:** actual Bitwig discovery/pre-Zebra routing, observed new-instance disarm and user Arm/play produce heard organ/piano through the installed Notes effect. **C4 done:** root has now demonstrated the actual isolated Bitwig→Zebra route before final musical acceptance.
- **M2 done for the two-variant piano comparison:** same-piano Articulation2→0 A/B actually heard; visible route defaults recorded, behavior consistent with intended fixture. No independent live pitch/timestamp measurement or controlled organ A/B is claimed. Earlier modified organ settings remain separately labelled.
- **M3 open:** device controls and window-button-toggle continuity observed; independent-rhythm/fanout/default recovery and actual current-snapshot reopening remain unverified.
- **M4 open:** organ/piano stops, decay and quiet meters observed; bypass, seek/loop and bounded-repeat/live preparation checks remain.
- **M5/A5/P2/P3 open:** positive user feedback applies to initial live sounds and authorized the comparison. No post-A/B verdict or whole-arc/project acceptance is inferred. Remaining agreed live observations also remain open; root has paused interventions while Duncan uses the controls.

No whole-arc/project closure, source change, test rerun, push or merge. Earlier native/offline evidence remains separately labelled. Continue root/user live coordination and append subsequent actual receipts rather than overwrite this modified-settings trial.
