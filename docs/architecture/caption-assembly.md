# Caption assembly and name checking

Status: Active

Caption assembly turns window-level recognition results into a stable prefix and a provisional tail. The viewer can follow evolving text while established words stay in place. Optional name checking produces separate proposals for finalized spans.

[Software architecture](../software-architecture.md)

## Rolling agreement

1. Order results by session and request sequence. Keep the covered sample interval alongside each reading. Only use successive usable readings with known audio overlap as agreement evidence.
2. Compare normalized text using enough surrounding words to anchor the overlap. Keep original spelling and punctuation for display. Preserve repeated words and names when context distinguishes the occurrences.
3. Commit only a consecutive prefix that agrees between two readings after an unambiguous alignment. Replace later text within the provisional tail as new readings arrive. If the overlap is ambiguous, keep the disputed portion provisional. When the needed overlap ages out, record a discontinuity.
4. At a boundary or Stop, preserve the last readable tail as unconfirmed when agreement is unavailable. Keep confirmed captions through gaps and recoverable failures.

Whole-window audio intervals do not give word timestamps. Measure word-to-screen delay using manually timed reference words. When a realtime adapter supplies committed text only, report provisional timing as unavailable. [Qualification metrics](qualification.md#metrics)

## Optional name checking

Start with correction off. Snapshot the selected fixture roster at Start and use spoken forms from that match. Submit finalized spans only when enabled. Key each proposal by session, span and original revision. Bound correction work independently so it cannot delay or reorder raw captions. Ignore completions for an obsolete session or revision.

Keep the original when a proposal is ambiguous or changes a score, negation, actor or action. The [prototype's text similarity rules](../research/live-correction-for-prototype.md#local-measurements) can reject suspicious spellings, but acoustic evidence is needed to show what was actually said. Keep the raw transcript accessible and evaluate checked names separately. Compare no roster, matching roster and unrelated roster, including one-word calls and crowd-only audio. Base Cohere and Voxtral requests remain unprompted. [Name-recognition evidence](../research/live-commentary-strategies.md#3-use-the-roster-to-check-a-disputed-name)

## Presentation contract

Send session state, source, ordered stable spans, provisional text, gaps, optional proposals and a terminal outcome to Iced. Render the most recent snapshot on the UI thread. Preserve the raw caption order even when name checks finish out of order.
