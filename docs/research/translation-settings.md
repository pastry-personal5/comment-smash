# Translation settings

Status: Active

Reviewed 2026-12-31 for P1-M20. This covers the settings that matter when a local model translates short live captions into Korean, with starting values to test. Send every setting explicitly, because the oMLX defaults on the reference Mac are wrong for translation.

[Models](korean-translation-models.md) · [Translation contract](../architecture/caption-assembly.md#optional-korean-translation)

## Recommended starting settings

Both columns were tested on the reference Mac. [Results](korean-translation-models.md#local-test)

| Setting | Hy-MT3-7B | Qwen4 |
|---|---|---|
| `temperature` | 0 | 0 |
| `top_p`, `top_k`, `min_p` | No effect at temperature 0 | No effect at temperature 0 |
| `repetition_penalty` | 1.05 | 1.0 |
| `presence_penalty`, `frequency_penalty` | 0 | 0 |
| `max_tokens` | 200 | 200 |
| `enable_thinking` | Omit | `false` |
| Names sent | Only those in the caption | Only those in the caption |
| Earlier captions sent | 3, English only | Compare 0 and 3 |
| Requests at once | 1 | 1 |
| `structured_outputs` pattern | Not needed so far | Korean letters, digits and punctuation |

The Hy-MT3 authors recommend sampling, with temperature 0.7, top-p 0.6 and top-k 20. In our test that gave no cleaner output and was not repeatable, so use 0. The saved oMLX settings for the model use top-p 0.8, which differs from its model card.

## Why the defaults are wrong

The saved oMLX settings for Qwen4 turn thinking on and use temperature 0.7 and a presence penalty of 1.5. A request that relied on them took 2.11 s and 262 tokens for one short sentence. The explicit settings took about 0.3 s and 20 tokens. These settings are also shared with other apps and can change at any time.

## What each setting does

**Temperature** controls randomness. At 0 the model picks its most likely word every time. For Qwen4, two runs at 0 matched on 16 of 16 sentences, and two at 0.7 matched on 4 of 16. For Hy-MT3, two runs at 0 matched on 24 of 24 when sent one at a time. Sending two at once lowered that to 39 of 48, and temperature 0.7 to 16 of 48. Repeatable output makes problems easier to investigate, so start at 0.

**Top-k, top-p and min-p** limit which words can be sampled. They matter only above temperature 0.

**Repetition penalty** discourages repeating words. Commentary really does repeat (“very, very close”), and names must repeat, so keep it at or near 1.0. **Presence and frequency penalties** push toward new words, which is the wrong goal for translation. At temperature 0, a presence penalty of 1.5 changed only 1 of 16 captions, so its effect here was small.

**Maximum tokens** is a safety limit. The median caption needed about 20 tokens with Qwen4 and 30 to 40 with Hy-MT3. One Qwen4 request in 48 repeated a word until it reached 200. Treat a reply that stops for `length` as failed.

**Thinking** adds seconds of delay. Turn it off for live captions.

**Seed** makes sampling more repeatable, and is not needed at temperature 0.

## Context

Two different things are called context:

- **The model's context window** is the most text it can handle at once. Hy-MT3 documents 8,192 tokens and the installed Qwen4 is set to 65,536. A caption request needs a few hundred, so this does not limit the choice.
- **The context we send** is how much earlier commentary goes with each caption. This is the setting to tune.

Earlier captions can help with pronouns, consistent names and tone. With Qwen4, adding three earlier captions with their translations changed 14 of 16 results and made no clear difference to speed. Some improved: sentence endings became more consistent. Others got worse: Leeds became “레즈” in two captions, and one mistake can carry into the next. With Hy-MT3, three earlier English captions helped with unclear references and caused no wrong names in 24 captions. Sending English only also avoids repeating an earlier translation mistake.

Send only confirmed captions as context, from the same session. Leave out their translations.

## Prompt

- Ask for the translation only, and mark which text to translate.
- Ask for one sentence ending. Requesting polite “-습니다” endings reduced other endings from 5 of 48 to none.
- Say that the text is live commentary, and name the two clubs. Hy-MT3 misread football phrases without this.
- **Send only the names that appear in the caption.** With a full list of 16 names, Hy-MT3 put the wrong player in 2 of 48 captions. In one, Calvert-Lewin became Barkley. With only the names present, it made no such mistake in 48 captions and got all 37 names right.
- **Send the Korean of football phrases the same way**, and only those in the caption. This corrected phrases such as “swings it in” and “near post”. Instructions such as “never add a goal” made no clear difference. A verb needs its finished form, because the model copies “올리다” as it is. Leave out phrases the model already knows: “booked” became worse. [Results](../phase-1/milestone-46-korean-translation-overview.md#second-review)
- Match names after any name correction. A misheard name will not match the list.
- Take Korean spellings from [Korean Wikipedia titles](../architecture/rosters-and-storage.md#korean-names).

This Hy-MT3 prompt gave the best results. It follows the formats on the [model card](https://huggingface.co/tencent/Hy-MT3-7B), sent as one user message with no system message:

```text
Reference the following translations:
Barkley translates to 바클리

[Background Information]
This is live TV commentary of a Premier League football match, Aston Villa against Leeds United. Earlier commentary: <up to three captions>

Please translate the following text into Korean, taking the provided background information into consideration. Use natural Korean football broadcast terms and end every sentence in the polite -습니다 style. Only output the translated result without any additional explanation.

[Source Text]
<caption>
```

Leave out the first section when the caption has no known names or football phrases.

## Check every reply

Hy-MT3 produced no foreign text, but keep the check because the test was small. For Qwen4, a prompt instruction did not stop it: 8 of 48 captions had it both with and without the instruction. Limiting the output with this pattern reduced it to 1 of 48:

```json
{"structured_outputs": {"regex": "[가-힣0-9 .,!?%:\\-]{1,160}"}}
```

One reply still contained “quite”, so oMLX did not enforce the pattern fully. The pattern also blocks legitimate Latin text such as “VAR”, and forcing Korean letters does not make a name correct.

Check each reply in code as well. Reject it if it is empty, stopped for `length`, contains characters outside the allowed set, or names a listed player who is not in the English. A player whose surname sounds like another capitalized word of the caption is not a wrong name: the recognizer writes “Dan Byrne” for Dan Burn, and the model spells both the same way. Then mark that Korean caption unavailable, as the [translation contract](../architecture/caption-assembly.md#optional-korean-translation) already allows. Whether one retry is worth the delay is worth testing.

## Limits

The tests used 14 to 48 sentences from one match, mostly clean reference text. Only 14 came from real Cohere output, and none broke mid-sentence as live captions can. The prompt was tuned on the same sentences used to score it, so check it on another match.
