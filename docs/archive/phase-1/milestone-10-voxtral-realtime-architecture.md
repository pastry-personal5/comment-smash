# P1-M10 Voxtral Realtime experiment design

Status: Archived

Replay an identical passage at capture pace through both Voxtral Realtime checkpoints. Connect directly to the installed oMLX realtime WebSocket at its default model delay.

## Comparison

- Use EPL-0003 from 01:00 through 03:00, four complete 30-second Astra windows with football names and continuous commentary. Convert the excerpt once to 16 kHz mono PCM16 and keep correction and roster hints disabled. Test both checkpoints at the original level. If output is empty, repeat the pair with the same 8× gain after checking headroom.
- Run each checkpoint separately. Send 80 ms binary PCM packets at capture pace after the `ready` event, then send `stop` and drain through `transcript.done`. Record session startup, first text after replay starts, and time to finish after the last input. Score the saved transcripts using the project word alignment rules. Timing is for the replay path and excludes GUI rendering.
- If the paced runs finish without text, upload the same gained WAV directly to oMLX's `/v1/audio/transcriptions` endpoint for both checkpoints. Record file inference results separately from realtime results.
- For diagnosis, replay just the first 30-second window with 32× gain after checking for clipping. Run a clean speech control synthesized with macOS Samantha and the same realtime settings. Score that control against its 20-word input text.
- Keep the model revisions, passage bounds, observed settings and score evidence with the results. [Mac runner research](../../research/mac-asr-runners.md) · [Completion checklist](milestone-10-voxtral-realtime-overview.md#completion-checklist)

## Roster follow-up

Check prompt forwarding in the installed oMLX WebSocket and file routes and the bundled Voxtral checkpoint implementation. If Voxtral cannot receive names, compare Qwen3-ASR 1.7B BF16 with and without the existing [Newcastle–Manchester City compact roster](../../../assets/archive/prototype/data/epl-0000/input-text/newcastle-united-vs-manchester-city.yaml) through direct oMLX file requests. Keep the same four 30-second windows and original audio level for each condition. Score full-excerpt WER and check the two Fernandez-Pardo mentions in the first window.
