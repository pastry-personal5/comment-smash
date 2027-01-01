# Caption assembly, name checking and translation

Status: Active

Caption assembly turns window-level recognition results into confirmed captions followed by a provisional caption. Optional name checking and Korean translation attach results to confirmed caption spans.

[Software architecture](../software-architecture.md) · [Caption terms](../ux-terms.md#caption-terms)

## Rolling agreement

1. Consume current-session results in request order. Compare successive usable readings whose sample intervals overlap in the same contiguous segment. A failed, empty or suppressed reading cannot confirm text or erase the visible tail.
2. Align the readings using normalized words and surrounding context. Locate the end of any already confirmed text in the alignment so each occurrence is committed once. Keep the display spelling and punctuation from the reading used for commitment. If repeated words make the alignment ambiguous, leave the disputed portion provisional.
3. Commit the consecutive matching prefix of the unconfirmed text. If a few words after it differ, but both readings then share at least three words in a row, commit the newest reading of the disputed words, at most five, and the shared words after them. Otherwise a name that is read differently every second, such as “Gamora”, “Ngamor” and “Engamoa” for Ngumoha, would hold back everything after it until it leaves the window. [Measurements](../phase-1/milestone-49-gui-polish-overview.md#stalled-captions) Replace the remaining provisional text where the alignment supports it. For example, if `Saka finds Rice` is confirmed, an overlapping `finds Rice, Rice shoots` contributes the second `Rice` only when its position after the confirmed `Rice` is clear.
4. If a gap or loss of overlap prevents further agreement, close the old segment, preserve its last readable tail as an unconfirmed caption, record the boundary and start a new provisional tail. Apply any usable final reading on Stop before closing the remaining tail. Confirmed captions keep their text and order through recovery.

Whole-window audio intervals do not give word timestamps. Measure word-to-screen delay using a reference sample with [word times](qualification.md#metrics). When a realtime adapter supplies committed text only, report provisional timing as unavailable. [Qualification metrics](qualification.md#metrics)

## Optional name checking

Start with name checking off. Snapshot the selected match roster at Start and use spoken forms from that match. A [lineup](rosters-and-storage.md#matchday-lineup) can replace it with a newer revision during the session. Each check uses the revision current when it is submitted. Submit only confirmed caption spans when enabled. Key each proposal by session, span, original revision and roster revision. Bound name check work independently so it cannot delay or reorder original English captions or hold the session open during Stop. Ignore completions once the terminal snapshot is published or the target is obsolete. Record whether the check produced corrected English, kept the original English, or could not complete so downstream translation can select its input.

Keep the original English when a proposal is ambiguous or changes a score, negation, actor or action. The [prototype's text similarity rules](../research/live-correction-for-prototype.md#local-measurements) can reject suspicious spellings, but acoustic evidence is needed to show what was actually said. Keep the original English accessible and evaluate checked names separately. Compare no roster, matching roster and unrelated roster, including one-word calls and crowd-only audio. Base Cohere requests remain unprompted. [Name-recognition evidence](../research/live-commentary-strategies.md#3-use-the-roster-to-check-a-disputed-name)

The model proposes pairs of heard words and a roster name, in a fixed JSON form. Code in `src/domain/names.rs` decides, and accepts a pair only if all of these hold:

- The heard words are in the caption exactly once, are at most four, start with a capital, and have no digit or sentence mark between them.
- They are not a roster name already, and none of them is part of another person's name.
- None of them is a word for a score, a negation, an action or one of the clubs.
- The proposed name belongs to one person, and of all names in the roster, the words sound most like that person's. The form that sounds closest is shown, so a surname stays a surname.
- The likeness is at least 0.6 of 1, or 0.68 for a single word. A single word that sounds exactly the same, like “Fernandez” for “Fernandes”, is left alone.
- Leaving out the first or last word does not make the likeness as good or better, and no other accepted pair shares a word with it.

A caption with no words that could pass these rules is not sent, and counts as checked and kept.

## Auto-correction entries

The viewer's entries of both teams are fixed at Start as `Rules`. They change a confirmed caption before its name check, and name checking cannot change those words or propose them as misheard. They are kept beside the result of the check, so they also apply when the check fails or is off. Translation uses the corrected text in both modes. A caption whose check fails still gets no Korean with **After correction**. A Korean entry goes to the model like a Korean name, and replaces the roster's spelling of that player, also in the check for wrong names. An entry for a word in Hangul does not go to the model. It replaces the word in the translation after that check, and the caption keeps the places of the replaced words for the underline. [Behavior](../ux-gui.md#auto-correction) · [Storage](rosters-and-storage.md#auto-correction-entries)

## Optional Korean translation

Phase 1 v1.0.0 supports English-to-Korean text translation. Korean translation defaults to **Off**. The viewer selects a [translation mode](../ux-terms.md#korean-translation-modes) before Start, and the session keeps that choice through Stop.

| Mode | English input for each confirmed caption span |
|---|---|
| Off | No translation requests. |
| From transcription | Translate the original English as soon as the caption is confirmed. Apart from the viewer's own entries, the input remains original English when name checking is also enabled. |
| After correction | Requires name checking. Wait for the name check and translate corrected English when it accepts a change, or original English when it completes and keeps it. If the check cannot complete, mark the Korean caption unavailable for that span. |

Send text directly to Hy-MT3-7B in local oMLX with the [recommended prompt and settings](../research/translation-settings.md). Include the [Korean names](rosters-and-storage.md#korean-names) of only the roster members named in that caption, because a full list led to wrong players. Send the Korean of the football phrases in the caption the same way. Check each reply, and mark it unavailable if it [fails the checks](../research/translation-settings.md#check-every-reply). Keep translation work bounded and subordinate to recognition so a slow or unavailable translation model cannot prevent English caption startup, stall English captions or extend Stop. Mark skipped or failed work as unavailable for the affected span. Key results by session, span, mode and input revision. Attach each result to its English span in transcript order, including when replies arrive out of order. Ignore stale replies and cancel remaining translation work by terminal snapshot publication. Keep completed Korean captions with the final English transcript.

## Presentation contract

Send a self-contained snapshot with the session ID, increasing snapshot revision, session state, audio source, ordered caption spans, the current provisional tail, boundaries, optional name check results and proposals, translation mode and per-span translation state, and the terminal outcome. Present the current provisional tail as a provisional caption. Distinguish confirmed captions from retained unconfirmed captions. The UI can skip intermediate snapshots and render the newest one on the UI thread. Keep the original English accessible. When Korean translation is enabled, distinguish pending, available and unavailable Korean captions. Resolve pending translation states by the terminal snapshot. Give each span its elapsed start time. This is approximate, because recognition gives no word times. A word keeps the time from the reading where it first appeared, and is never placed before the end of the reading before that. Every caption panel, docked or floating, renders the same snapshot, and each corrected or Korean caption keeps the span ID of its English source so the UI can match them. Hiding, floating or docking a panel does not affect the session. The Info panel renders separate [match info snapshots](match-info.md#boundaries). [Panels](../ux-gui.md#captions)
