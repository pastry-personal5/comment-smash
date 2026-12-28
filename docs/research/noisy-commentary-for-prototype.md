# Noisy commentary

Status: Active

Live captions failed on real commentary because a fixed loudness threshold discarded it. The speech model itself handles the same audio, faint or amplified.

## Loudness

Loudness was measured over 0.1-second frames in up to 10 minutes of each saved match recording. The threshold was 0.01.

| Recording | Median | 95th percentile | Frames above 0.01 |
|---|---:|---:|---:|
| `epl-0001` | 0.0010 | 0.0028 | under 1% |
| `epl-0002` | 0.0015 | 0.0038 | under 1% |
| `epl-0003` | 0.0020 | 0.0056 | under 1% |

Earlier tests missed this because they amplified the recordings eight times or used clear synthesized speech. In two 120-second clips, amplifying 16 times gave transcripts of similar quality, so the app does not adjust volume.

## Speech relative to the background

The background is the quietest tenth of the last 30 seconds. Phrases from three clips, 330 seconds in total, were transcribed with name hints and compared with the saved 30-second transcripts from the same model. Those are not human transcripts, so the numbers show agreement rather than accuracy.

| Speech threshold | `epl-0001` at 120 s | `epl-0003` at 120 s | `epl-0001` at 480 s |
|---|---:|---:|---:|
| 1.3 × background | 0.27 | 0.40 | 0.23 |
| 1.5 × background | 0.27 | 0.42 | 0.28 |
| 2 × background | 0.28 | 0.51 | 0.27 |

Values are word differences divided by saved words; lower is closer. In a simulation, steady noise produced no phrases at any setting.

## Runaway replies

In crowd noise the model sometimes repeats “Oh, oh, oh” without end. One such request ran past 60 seconds, and the next request waited behind it. A scan of 88 requests found two, both in the same stretch of `epl-0001`. The outcome changes with tiny differences in the samples.

Closing a streamed request frees the server: the next one finished in 0.16 seconds. alt-ai streams file transcriptions but does not expose the server's `max_tokens` field.

## Live check

On December 28, 2026, the built-in microphone listened for 50 seconds to what appeared to be a match playing at output volume 13 of 100. Captions kept arriving and Stop responded, but the text had clear errors, such as “Why our internet works so”. The replayed recording, which has no room between speaker and microphone, read much better.
