# Can a viewer follow English football commentary live?

Status: Draft

The 2026-12-26 Korean export football_asr_conversation.md summarizes the [shared discussion](https://chatgpt.com/share/6b2f9616-2aa0-83ec-a462-ebb67ffbbf4f). It supports a personal feasibility study on an M5 Max with 128 GB. The decisive unknowns are access to clear commentary and the delay before a correct name stays on screen.

## Research result

Proceed to a capture experiment before choosing a recognizer. The export's preferred model order changes when the viewer needs captions before the commentator pauses. The [oMLX source review](omlx-and-models.md) identifies two separate capabilities. Voxtral Realtime can consume incoming audio incrementally. Qwen3-ASR can receive a match roster with a completed file. Whether short overlapping files deliver correct names quickly enough is the central comparison.

The [model review](model-review.md) covers saved recordings. Live capture and caption delay still need a controlled comparison. Use the [experiment record](experiment-record.md) to distinguish a failed capture, a model that loads but buffers speech, and a model that produces timely but inaccurate captions.

## What the conversation established

The viewer moved playback from a separate TV to a Mac browser running Coupang Play, with TV and home theatre output. English captions come first, with microphone input as a secondary case and Korean translation if practical. The viewer observed one poor microphone result in Apple Live Captions involving the US president's name. That observation cannot rank system audio, football recognition or the Apple Speech API.

The export is an edited summary. Its delivery estimates, scores, commercial outlook, model rankings and suggested thresholds are hypotheses. Rust, Iced and Tokio supersede its SwiftUI suggestion. The [product scope](../archive/prototype/product-behavior-for-prototype.md) remains open. No need for training, a roster subscription or a second recognition pass has been demonstrated.

## Further research in decision order

1. **Can the viewer keep the existing viewing experience?** Follow the [capture comparison](audio-and-captions.md). If normal playback or permitted capture fails, report the exact route and treat microphone results as a separate use case.
2. **Can the server return useful words during play?** Follow the [runtime comparison](omlx-and-models.md). Use the same authorized 45-second excerpt with a name early, continuous crowd noise, a pause and a final name immediately before stop. Record load failures, first delta, committed text, final flush and dropped audio. A response only after stop fails the live use case.
3. **Does the lineup improve understanding?** Run the [name comparison](football-names.md) on identical PCM. Compare Apple Live Captions on Mac audio and [Chrome Live Caption](https://support.google.com/chrome/answer/10538231) on the same playback where available. If a free baseline matches names and delay, record what benefit remains.
4. **Does the result hold over a match?** Run the best configuration for 120 minutes at playback speed, including half-time, substitutions, two speakers, goals and crowd-only passages. Record queue age, dropped seconds, memory pressure, reconnects and caption gaps every minute. A rising queue with stable inference time suggests investigating scheduling or input buffering. Repeat with the actual display and audio route.
5. **Can translation keep up?** Only after English is usable, compare translating stable clauses against waiting for completed sentences. Have a bilingual reviewer score actor, action, negation and scoreline on the same events. Time from the English audio endpoint to stable Korean, including the wait for English. Track whether translation increases English tail latency.

## How to compare runs

Start with three five-minute passages covering routine play, tactics and high excitement. Reserve another match with different voices for confirmation. Use permitted material with manually aligned spoken words. Match event feeds can locate a goal but cannot supply what the commentator said. Replay at wall-clock speed and log capture time, inference start/end and Iced display time against one monotonic clock.

For rolling file inference, try a six-second trailing window every one and two seconds. A one-second hop processes roughly six times the incoming audio. A serial worker averaging 1.2 seconds per update falls behind by about 12 seconds per minute at that hop. Record skipped updates separately. Compare successive overlapping hypotheses by time and commit the agreeing prefix, keeping the rest provisional. This adapts [Whisper-Streaming's local agreement](https://github.com/ufal/whisper_streaming). Check repeated names and flush the last partial at stop.

Report raw counts by scene and match. Compute word error rate as substitutions plus deletions plus insertions divided by reference words, using identical casing, punctuation and number rules. Score football phrases separately. Measure first visible, first correct and stable correct delays from the spoken word's end. Report mean, median, P95, revisions per minute and misses. A stable word is one that survives all later revisions. Keep misses in recall even when delay is undefined.

The export suggests English WER at most 10% and name and term recall at least 95% as ambitious targets, with WER above 20% or recall below 85% prompting reconsideration. These are discussion points. Report false names and latency alongside them. A result of 19/20 names is too sparse to establish match-wide reliability. Retain the individual errors and compare paired differences across matches before selecting an engine.
