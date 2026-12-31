# Caption qualification

Status: Active

Use paired, paced replays to choose a useful live caption path. Use the reference Mac to verify that the selected path also works through real capture, permissions, display and Stop.

[Software architecture](../software-architecture.md)

## Controlled replay

Run the same samples at normal playback speed through the archived phrase approach, non-overlapping fixed windows with Cohere and both rolling Cohere window lengths. Use the [three scored recordings](../research/live-commentary-strategies.md#what-limits-accuracy-today) and a held-out fixture with different voices. Choose the held-out fixture and lock the run settings before scoring it. Include rapid passes, goals, crowd noise, quiet commentary, a one-word name call and a stop mid-sentence. Check late speech and changes of connection before accepting a realtime path. Full-match runs are in [P1-M64](../phase-1/phase-1.md#milestones).

Keep name checking off and input processing identical across runs, including gain. Record the fixed-window length and cadence, phrase detector settings and [rolling window settings](recognition-and-omlx.md#rolling-window-scheduling). Run candidates separately and measure at the same observation point for each pair. Record route, playback device, model checkpoint and runtime, requested and effective settings, readiness and final drain. Use one clock from capture through display and report cold start separately from sustained performance. A comparison measured at replay snapshot publication should label that endpoint and record display timings separately. [Experiment record](../research/experiment-record.md)

## Metrics

| Viewer outcome | Measure |
|---|---|
| Accurate captions | Final WER with substitutions, deletions and insertions against the designated Astra reference. Score visible final text, including any retained unconfirmed captions, and report the amount of unconfirmed text. Report the unlabeled highlight's word agreement separately. [Scoring procedure](../archive/phase-1/milestone-04-match-context-architecture-for-prototype.md#ground-truth-scoring) |
| Timely captions | On a sample with word times, align each reference word occurrence to the displayed text. First correct display can be provisional. Stable correct display starts when the correct word is confirmed. Report median and p95 for observed delays and correct stable words within 1, 2 and 4 seconds of word end, with all reference words in the denominator. |
| Useful player names | Report mention precision and recall, correct names stable before the next player is named, wrong-player substitutions and invented names during crowd-only audio. Count repeated mentions as separate occurrences and use the same accepted spoken forms across runs. |
| Continuity | Report provisional revisions per minute, the longest interval of reference speech without a corresponding caption, capture loss, uncovered recognition intervals, queue age, suppression and time from Stop or replay end to the terminal snapshot. |

The word times come from ChatGPT Astra, so they are estimates. Check some by ear, record the errors found, and treat smaller differences between runs as no difference. No milestone plans to make them, because [P1-M47](../phase-1/milestone-47-voxtral-decision-overview.md) was dropped. Without them, compare two paths by when each confirmed the same word of the same recording.

Use the same references and normalization for paired runs. For append-only baselines, count each correct word as stable from its first display. A provisional revision changes or removes words already shown. Mark absent word timings, incomplete trials and which observations came from server, replay or live UI. Existing [saved WER and phrase timing](../research/live-commentary-strategies.md) describe the old experiments.

## Promotion and live checks

These thresholds select the recognition path. The owner makes the [release decision](../product-spec.md#release-decision).

Before scoring, record the tolerances for final WER and name precision, the required gains in timely stable words and names, and the continuity and drain limits. Use those thresholds to decide whether rolling Cohere improves over the phrase baseline on held-out audio. Compare any realtime candidate with the strongest Cohere baseline. Enable it only if it improves timely stable text within those accuracy tolerances and passes noisy and quiet commentary, continuity and final drain checks on the recordings. Record the outcome for each criterion and keep failed or incomplete trials in the run record.

On the reference Mac, use permitted playback and verify **Microphone** and supported **System audio** separately. Verify audio source and permission errors, sustained speech, display updates, Stop and restart, and that capture preserves the viewing experience. For name checking, run the same passages with no roster, a matching roster and an unrelated roster in a separate comparison. Also switch from the full squads to the lineup partway through a replay, and check that only later name checks use it. Confirm that captions and their timing do not change with [Match info](match-info.md#tests) off, working or failing. Follow the [build and validation guide](../contribution-guide.md#required-validation) for the automated and live evidence.

## Translation qualification

Qualify the chosen Hy-MT3-7B with its [recommended settings](../research/translation-settings.md), starting with the [remaining checks](../research/korean-translation-models.md#remaining-checks).

Replay identical English commentary with Korean translation set to **Off**, **From transcription** and **After correction**. Verify the text sent for each confirmed caption span, including corrected English after an accepted change, original English after a completed check that keeps it, and the handling of a failed check. In a separate run, keep name checking enabled for both translation modes to isolate the effect of the input choice. Have a bilingual reviewer check Korean meaning, player and team names, scores, negation and football terminology against the audio and the selected English input. Record the translation checkpoint and latency from English caption confirmation to Korean caption display, including time spent waiting for name checking. Compare English caption timing and Stop duration with Korean translation set to **Off**.

Simulate slow, failed and out-of-order responses and restart with requests still outstanding. Verify that Korean captions stay with the right English spans, pending states resolve at Stop, and the English captions continue when translation is unavailable. Exercise both modes on the reference Mac before release. [Translation contract](caption-assembly.md#optional-korean-translation)
