# Correcting live transcription

Status: Active

A second model can correct a transcribed chunk in about half a second on the reference Mac. It also invents text, so code must decide which changes to accept. This supports P1-M6.

## Published work

- Language models can invent or misapply names when asked to correct speech recognition output, especially rare names. [Entity correction with reasoning](https://arxiv.org/html/2602.12287v1)
- Supplying a relevant list of names improves correction, and filtering poor candidates matters. [Retrieval-augmented correction](https://arxiv.org/html/2409.06062v1) · [Candidate denoising](https://arxiv.org/html/2506.07510v1)
- Matching candidates by sound reduced name errors in a voice assistant. [Phonetic retrieval](https://arxiv.org/html/2409.15353v1)

These summaries come from search excerpts. The papers did not test football commentary or this model.

## Local measurements

On December 28, 2026, the installed `Qwen4-35B-A3B-oQ6e-mtp` processed 30-second windows from the saved [gain-adjusted realtime transcripts](../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-full-recordings/README.md) for `epl-0001` and `epl-0003`. Thinking was off, temperature was 0, and the model was already loaded.

| Method | Requests | Median | Maximum |
|---|---:|---:|---:|
| JSON list of name fixes | 48 | 0.24 s | 0.56 s |
| Whole-text correction, unchecked | 24 | 0.52 s | 0.95 s |
| Whole-text correction with acceptance rules, through alt-ai | 36 | 0.51 s | 0.93 s |

Unchecked correction fixed misheard words and also invented some. “Open for ball” became “One-nil, Newcastle”, and “assistant” became “Alexander Isak”. The acceptance rules rejected both. They kept “Harland” to “Haaland”, “Simeone” to “Semenyo”, “Calvin Lewis” to “Calvert-Lewin”, “turn around” to “a turnaround”, and punctuation repairs.

The rules are imperfect in both directions:

- They accepted “Priestley's” to “Prestianni's”, a name absent from the match sheet, and “Fernando” to “Fernandez-Pardo”, which is uncertain.
- With an unrelated match sheet, 12 requests produced one wrong name, “Suzuki” to “Isak”.
- They rejected plausible fixes when the model changed neighboring words too, such as “Matthew Cashman” to “Matty Cash coming in”.

No human reference transcript exists for these recordings, so plausibility was judged from the match sheet and context. Word error rate, precision, and recall remain unknown.

## Alternative considered

Transcribing each phrase again with a roster prompt could recover sounds the first pass lost. P1-M4 found that prompt text was copied into many outputs, so this milestone corrects text only.
