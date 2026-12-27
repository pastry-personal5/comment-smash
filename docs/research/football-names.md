# Recognizing football names

Status: Draft

P1-M1 investigates whether a predefined vocabulary improves live recognition of players and managers. The following comparison is proposed work. No accuracy measurements are available yet.

## How much context helps?

Start with pasted starters, substitutes and both managers. Keep multiword names intact. Compare a compact list of likely spoken forms against full names plus variants and a separate list of tactical terms. Use the [runtime matrix](omlx-and-models.md) to choose the supported input for each engine.

For example, compare “Rice wins the second ball” with “the white shirts press” and a crowd-only passage. Include a deliberately unrelated roster as a negative control. Count a wrong player as both a missed reference and a false prediction. Count invented names per hour of non-speech. Keep ambiguous surname mentions separate from uniquely identifiable players. Report exact display spelling alongside accent-insensitive matching.

Preserve raw text and the time span of each proposed correction. Compare a spelling-only pass with acoustic rescoring on the same errors. Reject automatic replacements when several players fit. A player entering the match can change future context, while a substitution event alone provides no evidence that the commentator spoke a name.

## Apple comparison

Apple documents short contextual phrases for DictationTranscriber through AnalysisContext. It also describes custom pronunciations through a customized language model. Start with phrases because they require only the name list. Verify support for the intended commentary locale and installed model before comparing results. [Apple contextual strings](https://developer.apple.com/documentation/speech/analysiscontext/contextualstrings)

Use SpeechTranscriber as a streaming baseline. The cited context documentation specifically describes DictationTranscriber, so verify any vocabulary effect on SpeechTranscriber independently. For the older SFSpeechRecognitionRequest API, Apple recommends at most 100 phrases. Count surname and full-name variants separately when estimating that budget. [Apple streaming example](https://developer.apple.com/videos/play/wwdc2025/277/) · [Recognition request limits](https://developer.apple.com/documentation/speech/sfspeechrecognitionrequest/contextualstrings)

## Where should names come from?

A manually reviewed list for two teams and their managers is enough for an initial comparison. Keep a canonical spelling, spoken variants, role, team and roster date for each person. Preserve accents and flag shared surnames so an ambiguous mention cannot silently identify one player.

For wider coverage, football-data.org requires visible attribution. Check manager coverage, transfers, refresh timing and redistribution rights before bundling provider data. [Provider FAQ](https://www.football-data.org/documentation/faq)

## Does context help?

Replay identical authorized commentary clips through the selected context-capable engine with context disabled, with the two teams' names, and with a broader list. Hold locale and audio format constant. Compare SpeechTranscriber separately so a change of engine cannot be mistaken for a vocabulary gain.

- Annotate spoken names and timestamps before reviewing predictions. Include managers, substitutes, similar surnames, crowd noise and passages without names.
- Divide correctly recognized mentions by annotated mentions for recall and by predicted mentions for precision. Score spelling separately from identity and review ordinary words converted into names.
- Compare [caption delays](audio-and-captions.md) and overall word error rate on the same clips. Reserve a different match for confirmation after adjusting variants.

Prefer the smallest list that improves recall on the reserved match without increasing false names or delaying captions. If results conflict, bring the measured trade-off to the owner.
