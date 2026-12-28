# P1-M3 Transcription evaluation

Status: Archived

Add structural validation, word-level comparison, and live-streaming WAV replay to the transcription CLI. Score the existing evaluation files against Whisper as an agreement baseline.

## Completion checklist

- [x] Preserve the file transcription command and verify a WAV through the file API and live API on the reference Mac.
- [x] Validate existing result files and record structural scores without changing their transcripts or provenance.
- [x] Verify word differences and counts and record the six Qwen comparisons against the matching Whisper result. Label them as agreement.
- [x] Verify optional word error rate using a supplied reference and reject comparisons between different recordings.
- [x] Pass Cargo formatting, Clippy, and tests. Document the commands and score definitions.

## Verification

Formatting, Clippy with warnings denied, and five Rust tests passed. A local 48 kHz WAV excerpt completed through both alt-ai APIs, including conversion to 16 kHz mono for live replay. Comparison rejected results from different recordings, and a temporary reference transcript exercised word error rate.

The nine existing results retain their original transcripts and provenance. All nine have structural scores. The six Qwen results also have agreement scores against the corresponding Whisper result. Total word edits across the three recordings were 9,732 for Qwen 8-bit and 9,739 for Qwen BF16.

See the [CLI architecture](../phase-1/milestone-03-transcription-evaluation-architecture-for-prototype.md) for the score definitions and interfaces.
