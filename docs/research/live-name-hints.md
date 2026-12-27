# Name hints for live transcription

Status: Active

oMLX's live route accepts no names, but its file route does. On clear synthesized speech, sending phrases with the squad list raised recognized names from 5 to between 26 and 28 of 36.

## Version check

On December 28, 2026, the local alt-ai checkout matched its remote `main` and the latest tag, 6.5.0. Its live options have no prompt. The installed oMLX was 0.8.9. The newest release was the development build 0.8.10.dev1, and the live route on the [main branch](https://github.com/jundot/omlx/blob/main/omlx/api/audio_routes.py) still read only the model, key, and language.

For Qwen3-ASR, oMLX's live session waits for a pause and transcribes the whole phrase, so uploading phrases uses the same kind of decoding.

## Known speech

Eleven sentences were synthesized with two macOS voices and transcribed by `Qwen3-ASR-1.7B-bf16`. They contained 36 name mentions from the Manchester United–Nottingham Forest squads.

| Names sent | Names recognized | Median time |
|---|---:|---:|
| None | 5/36 | 0.13 s |
| Sentence introducing the full names | 28/36 | 0.15 s |
| Full names, comma-separated | 26/36 | 0.14 s |
| Surnames | 26/36 | 0.14 s |

With the sentence prompt, one phrase came back as only “Ola Aina”.

## Match recordings

Up to 200 seconds each of `epl-0003` and `epl-0001` were amplified eight times and split at pauses. The sentence prompt was copied in 8 of 16 and 3 of 28 phrases. In a separate run, full names alone were copied in 4 of 16 phrases of `epl-0003`. The app's list also includes clubs and nicknames, and was copied in 8 of 16 and 4 of 28 phrases. The detection rules caught all 12, checked in a script that follows the app's rules. Median time including repeats was 1.42 and 0.24 seconds, and the longest was 2.62 seconds.

Names helped some phrases, such as “Fernandez Baro” to “Fernandez-Pardo”, and harmed others, such as “Danbury” to “Newcastle”. These recordings have no human transcript, so their accuracy is unknown.

## Long sentences

Four readings of three long synthesized sentences, 346 words in total, were cut at different maximum lengths. Each was tested clean and with added noise.

| Longest phrase | Word errors, clean | Word errors, noise |
|---|---:|---:|
| 15 s | 3.5% | 3.5% |
| 10 s | 4.6% | 4.6% |
| 7 s | 4.3% | 5.2% |

Shorter phrases did not help, so 15 seconds stayed. Transcribing two seconds on each side of a cut told real sentence ends from false ones in 11 of 14 cuts. The other three did not match and stay separate unless a lost word explains the difference, as it did in one of them. The request took about 0.2 seconds.

In the live run on December 28, 2026, a 100-word sentence and an 80-word passage played through the speakers into the microphone. Before the change, the first was split into three captions with false full stops. Afterwards, both read as continuous text, and the corrected column had every name right.

The same run showed the window redrawing every 80 ms while listening, which used 68–100% of a CPU core and stopped clicks from registering. Without polling, the debug build used 1–2%.
