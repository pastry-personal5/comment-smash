# Korean translation models

Status: Active

Reviewed 2026-12-31 for P1-M20. The owner chose Hy-MT3-7B after a local comparison with the installed Qwen4. A Korean speaker's review and a full-match run are still needed.

[Settings](translation-settings.md) · [Translation contract](../architecture/caption-assembly.md#optional-korean-translation) · [Qualification](../architecture/qualification.md#translation-qualification)

## Decision

**Use Hy-MT3-7B, 8-bit.** It put no foreign text into any Korean caption, while Qwen4 did so in about one caption in eight to one in six. It is slower and makes some football mistakes, but its captions are clean without extra repair work. Send it the [recommended prompt and settings](translation-settings.md), because the basic prompt gave clearly worse results.

Keep Qwen4 as the fallback, with every reply checked. Try Hy-MT3-1.8B only if the 7B slows transcription in a full-length test.

## Candidates

Sizes are download sizes from Hugging Face. Memory use while running will be higher.

| Model | Size | License | Fit |
|---|---|---|---|
| [Hy-MT3-7B](https://huggingface.co/tencent/Hy-MT3-7B) ([8-bit](https://huggingface.co/Xylolabs/Hy-MT3-7B-MLX-8bit), [4-bit](https://huggingface.co/Xylolabs/Hy-MT3-7B-MLX-4bit)) | 8.0 or 4.4 GB | Apache-2.0 | Chosen. The 8-bit conversion by [playstonex](https://huggingface.co/playstonex/Hy-MT3-7B-MLX-8bit) is installed and tested. Supports supplied terms, style instructions and background text. |
| [Hy-MT3-1.8B](https://huggingface.co/tencent/Hy-MT3-1.8B) ([8-bit](https://huggingface.co/Xylolabs/Hy-MT3-1.8B-MLX-8bit), [4-bit](https://huggingface.co/Xylolabs/Hy-MT3-1.8B-MLX-4bit)) | 1.9 or 1.0 GB | Apache-2.0 | Light fallback with the same prompts. |
| [Hy-MT3-30B-A3B](https://huggingface.co/tencent/Hy-MT3-30B-A3B) ([4-bit](https://huggingface.co/Xylolabs/Hy-MT3-30B-A3B-MLX-4bit)) | 17.8 GB | Apache-2.0 | Best of the family by its authors' scores. The installed oMLX has no MLX code for its `hy_v3` type that we could find, so it may not load. |
| Qwen4-35B-A3B (installed) | 51 GB, already loaded | Apache-2.0 | General model. No download, but see the local results. |
| [Gemma 4 26B-A4B, 4-bit](https://huggingface.co/mlx-community/gemma-4-26B-A4B-it-qat-4bit) | 15.6 GB | Listed as Apache-2.0 on other Gemma 4 conversions. Confirm for this one. | General alternative if Hy-MT3 disappoints. |
| [TranslateGemma 12B, 4-bit](https://huggingface.co/mlx-community/translategemma-12b-it-4bit) | 6.7 GB | Gemma terms | Older, January 2026. Its [paper](https://arxiv.org/abs/2601.09012) reports gains over Gemma 3, but the 4B model did worse than Hy-MT2 in a [small Korean test](https://github.com/kargnas/cctrans/blob/main/docs/local-translation-benchmark-2026.md). |
| [North Small Translate](https://cohere.com/blog/north-small-translate) | 218B parameters | Non-commercial | Ruled out by size. |

The MLX conversions of Hy-MT3 come from third parties. Record the exact revision before testing. The tested one was made from revision `f83bea8` of the original model.

## What the evidence shows

- **Hy-MT3 is new.** Tencent released it on 2026-11-24 and recommends it over Hy-MT2. Its [report](https://arxiv.org/pdf/2611.27673) claims 43% fewer samples with mistranslations and 74% fewer with omissions or additions than Hy-MT2. These are the authors' own measurements, across many languages.
- **Its predecessor did well in Korean.** Hy-MT2-1.8B was the best pick in a [developer's English-to-Korean test](https://github.com/kargnas/cctrans/blob/main/docs/local-translation-benchmark-2026.md) of small local models, using only three short inputs. An earlier Tencent system won the open, under-20B category for English to Korean at [WMT25](https://machinetranslate.org/wmt25).
- **Quantization costs little for the 7B.** The converter reports nearly equal English-to-Korean scores for 4-bit and 8-bit (35.64 and 35.58 chrF++). The 1.8B loses more (33.05 and 34.14). The 8-bit 7B stays much closer to the original model's predictions.
- **The best Korean results come from cloud models.** Gemini 3.1 Pro led English to Korean at WMT26, according to a [summary of the results](https://www.1stopasia.com/blog/ai-translation-asian-languages-2026-research/). Cloud translation is [out of scope](../product-spec.md#out-of-scope-for-v100).

macOS also has on-device translation, which macOS 27 uses for [video subtitles](https://support.apple.com/guide/mac-help/mchlc1cb8d54/mac). Using it would change the decision to send translation only to local oMLX, so it was not evaluated.

## Local test

Run on the reference Mac on 2026-12-31 with oMLX 0.8.9, both models already loaded, at temperature 0. The input was up to 48 sentences from the reference transcript of `epl-0001`, Aston Villa against Leeds United. The best prompt for Hy-MT3 included the match, a style instruction and the Korean spelling of each name in the caption. Qwen4 received a style rule and the same names.

| Check | Hy-MT3-7B, 8-bit | Qwen4-35B-A3B |
|---|---|---|
| Captions with foreign text | 0 of 48 | 6 of 48, and 8 of 48 without names |
| Names correct when supplied | 37 of 37 | 37 of 37 |
| Polite sentence endings | 46 of 48 | 47 of 48 |
| Median time, same 24 sentences, one at a time | 0.74 s with the basic prompt | 0.51 s |
| Slowest of those | 1.81 s | 0.96 s |
| Memory while loaded | 8.6 GB | 49 GB |
| First request, including loading | 2.3 s | Not measured |

### Effect on transcription

Cohere transcribed a six-second window once a second.

| Load | Cohere median | Cohere maximum |
|---|---|---|
| Transcription alone | 0.15–0.17 s | 0.19–0.20 s |
| Hy-MT3 translating one caption every 3 s | 0.18 s | 0.38 s |
| Hy-MT3 translating without a pause | 0.35 s | 0.43 s |
| Qwen4 translating without a pause | 0.15 s | 0.17 s |

All of these stay well under the one-second gap between windows. Each run lasted only 10 to 14 seconds, so repeat it over a full match.

### Quality

Neither model was clearly better at football language. Claude reviewed the Korean, not a bilingual person.

- **Hy-MT3 needs to be told it is football.** With the basic prompt, “Cash beating Bard in the air” became “hitting Bard”, and endings switched between casual and polite. The match background and style instruction fixed both.
- **Hy-MT3 still gets some terms wrong.** “Flick on” became a through pass, and one “long ball” became a cross.
- **Qwen4 mixes scripts,** as in “杰克슨” for Jackson. Without supplied names it also spelled Jackson three ways.
- **Misheard names carry through.** Cohere wrote “Vogel” for Bogle and “Parker” for Farke, and the Korean repeated both mistakes. A misheard name also matches nothing in the name list. This favors [After correction](../architecture/caption-assembly.md#optional-korean-translation) mode when name checking works well.

Foreign text was counted automatically as any Chinese, Japanese or Cyrillic character, or three or more lowercase Latin letters in a row. Meaning errors were not counted.

## Remaining checks

1. Have a Korean speaker compare both models without knowing which wrote which, for meaning, names, scores and negation. Done on 2027-01-01: Hy-MT3 had serious mistakes in 13.5% of captions and Qwen4 in 26.9%, so Hy-MT3 [missed its 10% limit](../phase-1/milestone-46-korean-translation-overview.md#blind-review).
2. Run Hy-MT3 beside transcription for a full match and check caption delay and memory. This is in P1-M64.
3. Repeat the name check with Korean Wikipedia spellings. The test used a list written by hand, with some different spellings.

If Hy-MT3 fails these checks, bring the results to the owner before changing models.
