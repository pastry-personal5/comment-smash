# P1-M3 Transcription evaluation architecture

Status: Active

The CLI extends file mode without changing its defaults or adding Rust dependencies. The [milestone overview](../archive/milestone-03-transcription-evaluation-overview-for-prototype.md) records acceptance evidence.

- `transcribe INPUT.wav --config RUN.yaml --output RESULT.yaml` accepts `--api file` or `--api streaming`. The original positional WAV invocation remains supported. File mode uses the current alt-ai WAV upload and streamed responses. Streaming replays one WAV through alt-ai's live API in one continuous session, using macOS `afconvert` when necessary for 16 kHz mono PCM16. Report one approximate session interval and record the API in connector metadata. File-mode `chunk_seconds` does not split live sessions.
- `validate RESULT.yaml` reports timing coverage and the share of spans with text. `--update` adds the evaluation to the existing YAML. `--reference REFERENCE.txt` additionally scores word error rate against a supplied UTF-8 reference transcript.
- `compare BASELINE.yaml CANDIDATE.yaml` counts word edits between results for the same recording. `--show-edits` prints the aligned changed words. `--update` records agreement in the candidate YAML. Use Whisper as the baseline for the existing runs.
- Preserve existing report fields when updating. Publish a complete replacement atomically and refuse symlinks and concurrent CLI updates. Keep accuracy scores based on a supplied reference separate from model agreement.

Normalize text to lowercase alphanumeric words. Use minimum word edit distance and prefer alignments with more exact matches when distances tie. Count substitutions, deletions, and insertions relative to the baseline. Agreement divides matches by the larger of the two word counts. Word error rate divides total edits by the number of supplied reference words. A timed span with text contributes to the structural text score even if its words are inaccurate.
