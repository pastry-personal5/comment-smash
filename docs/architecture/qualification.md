# Caption qualification

Status: Active

Use paired, paced replays to choose a useful live caption path. Use the reference Mac to verify that the selected path also works through real capture, permissions, display and Stop.

[Software architecture](../software-architecture.md)

## Controlled replay

Run the same samples at normal playback speed through the archived phrase approach, fixed-window Cohere, both rolling Cohere window lengths and the Voxtral realtime candidate. Keep correction off for this comparison. Use the three existing recordings and a held-out fixture with different voices. Include rapid passes, goals, crowd noise, quiet commentary, a one-word name call and a stop mid-sentence. Check full-match continuity and late speech before accepting a realtime path.

Record route, playback device, model checkpoint and runtime, requested and effective settings, readiness and final drain. Use one clock from capture through display and report cold start separately from sustained performance. [Experiment record](../research/experiment-record.md)

## Metrics

| Viewer outcome | Measure |
|---|---|
| Accurate captions | Final WER with substitutions, deletions and insertions against the designated Astra reference. Report the unlabeled highlight's word agreement separately. |
| Timely captions | On a manually timed sample, report first and stable correct display delay at median and p95. Report correct stable words within 1, 2 and 4 seconds of word end, including all missed words in the denominator. |
| Useful player names | Report mention precision and recall, correct names stable before the next player is named, wrong-player substitutions and invented names during crowd-only audio. |
| Continuity | Report revisions per minute, longest speech gap, dropped audio, queue age, suppression and finalization time. |

Use the same references and normalization for paired runs. Mark absent word timings, incomplete trials and which observations came from server, replay or live UI. Existing [saved WER and phrase timing](../research/live-commentary-strategies.md) describe the old experiments.

## Promotion and live checks

Set tolerances before scoring. Promote rolling Cohere over the phrase baseline if it improves early stable words and timely player names while maintaining final accuracy and name precision on held-out audio. Enable Voxtral only if it improves timely stable text at comparable accuracy and passes noisy and quiet commentary, full-session continuity and final drain checks.

On the reference Mac, use permitted playback and confirm microphone and supported system audio separately. Verify source and permission errors, sustained speech, display updates, Stop and restart, and that capture preserves the viewing experience. For name checking, run the same passages with no roster, a matching roster and an unrelated roster in a separate comparison. Follow the [build and validation guide](../contribution-guide.md#required-validation) for the automated and live evidence.
