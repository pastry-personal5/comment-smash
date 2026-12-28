pub mod error_rates;

use serde::{Deserialize, Serialize};
use serde_yaml::{Mapping, Value};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct ResultData {
    schema_version: u32,
    metadata: ResultMetadata,
    transcription: Transcription,
}

#[derive(Deserialize)]
struct ResultMetadata {
    input: Recording,
}

#[derive(Deserialize, PartialEq, Eq)]
struct Recording {
    file_name: String,
    bytes: u64,
    duration_ms: u64,
    sample_frames: u64,
    sample_rate_hz: u32,
    channels: u16,
    encoding: String,
}

#[derive(Deserialize)]
struct Transcription {
    text: String,
    chunks: Vec<crate::report::TimedText>,
}

struct Loaded {
    yaml: Value,
    result: ResultData,
}

impl Loaded {
    fn read(path: &Path) -> Result<Self, String> {
        let source = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let yaml: Value = serde_yaml::from_slice(&source)
            .map_err(|e| format!("invalid YAML in {}: {e}", path.display()))?;
        let result = serde_yaml::from_value(yaml.clone())
            .map_err(|e| format!("invalid transcription result {}: {e}", path.display()))?;
        Ok(Self { yaml, result })
    }

    fn add_evaluation(&mut self, key: &str, value: &impl Serialize) -> Result<(), String> {
        let document = self
            .yaml
            .as_mapping_mut()
            .ok_or("result is not a YAML mapping")?;
        let evaluation = document
            .entry("evaluation".into())
            .or_insert_with(|| Value::Mapping(Mapping::new()));
        let evaluation = evaluation
            .as_mapping_mut()
            .ok_or("evaluation is not a YAML mapping")?;
        evaluation.insert(
            key.into(),
            serde_yaml::to_value(value).map_err(|e| e.to_string())?,
        );
        Ok(())
    }
}

#[derive(Serialize)]
struct Validation {
    duration_ms: u64,
    covered_ms: u64,
    coverage_ratio: f64,
    spans: usize,
    spans_with_text: usize,
    span_text_ratio: f64,
    transcript_words: usize,
}

fn validate_structure(result: &ResultData) -> Result<Validation, String> {
    if result.schema_version != 1 {
        return Err(format!(
            "unsupported result schema version {}",
            result.schema_version
        ));
    }
    let recording = &result.metadata.input;
    let duration_ms = recording.duration_ms;
    if recording.sample_rate_hz == 0
        || recording.channels == 0
        || recording.sample_frames == 0
        || u128::from(recording.sample_frames) * 1000 / u128::from(recording.sample_rate_hz)
            != u128::from(duration_ms)
    {
        return Err("input duration or PCM metadata is inconsistent".into());
    }
    let chunks = &result.transcription.chunks;
    if chunks.is_empty() {
        return Err("result has no timed spans".into());
    }
    let mut end_ms = 0;
    let mut text = Vec::new();
    for (index, chunk) in chunks.iter().enumerate() {
        if chunk.start_ms != end_ms || chunk.end_ms < chunk.start_ms || chunk.end_ms > duration_ms {
            return Err(format!("invalid timing in span {}", index + 1));
        }
        end_ms = chunk.end_ms;
        if !chunk.text.trim().is_empty() {
            text.push(chunk.text.trim());
        }
    }
    if end_ms != duration_ms {
        return Err("timed spans do not cover the input duration".into());
    }
    if result.transcription.text != text.join("\n") {
        return Err("full transcript differs from the timed span texts".into());
    }
    Ok(Validation {
        duration_ms,
        covered_ms: end_ms,
        coverage_ratio: 1.0,
        spans: chunks.len(),
        spans_with_text: text.len(),
        span_text_ratio: text.len() as f64 / chunks.len() as f64,
        transcript_words: words(&result.transcription.text).len(),
    })
}

#[derive(Clone, Copy, Default, Serialize)]
struct Counts {
    matches: usize,
    substitutions: usize,
    deletions: usize,
    insertions: usize,
}

impl Counts {
    fn distance(self) -> usize {
        self.substitutions + self.deletions + self.insertions
    }

    fn with(mut self, step: Step) -> Self {
        match step {
            Step::Match => self.matches += 1,
            Step::Substitute => self.substitutions += 1,
            Step::Delete => self.deletions += 1,
            Step::Insert => self.insertions += 1,
        }
        self
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Step {
    Match,
    Substitute,
    Delete,
    Insert,
}

#[derive(Serialize)]
struct Edit<'a> {
    kind: Step,
    baseline_word: Option<&'a str>,
    candidate_word: Option<&'a str>,
}

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn align<'a>(
    baseline: &'a [String],
    candidate: &'a [String],
    show_edits: bool,
) -> Result<(Counts, Vec<Edit<'a>>), String> {
    align_with_exclusions(baseline, candidate, show_edits, &[])
}

fn align_with_exclusions<'a>(
    baseline: &'a [String],
    candidate: &'a [String],
    show_edits: bool,
    excluded: &[bool],
) -> Result<(Counts, Vec<Edit<'a>>), String> {
    let trace_alignment = show_edits || !excluded.is_empty();
    let columns = candidate.len() + 1;
    let mut previous: Vec<_> = (0..columns)
        .map(|insertions| Counts {
            insertions,
            ..Counts::default()
        })
        .collect();
    let mut current = vec![Counts::default(); columns];
    let mut trace = Vec::new();
    if trace_alignment {
        let cells = columns
            .checked_mul(baseline.len() + 1)
            .ok_or("alignment is too large")?;
        trace
            .try_reserve_exact(cells)
            .map_err(|_| "cannot allocate word alignment")?;
        trace.resize(cells, Step::Insert);
    }
    for (row, left) in baseline.iter().enumerate() {
        current[0] = Counts {
            deletions: row + 1,
            ..Counts::default()
        };
        if trace_alignment {
            trace[(row + 1) * columns] = Step::Delete;
        }
        for (column, right) in candidate.iter().enumerate() {
            let step = if left == right {
                Step::Match
            } else {
                Step::Substitute
            };
            let choices = [
                (previous[column].with(step), step),
                (previous[column + 1].with(Step::Delete), Step::Delete),
                (current[column].with(Step::Insert), Step::Insert),
            ];
            let (counts, step) = choices
                .into_iter()
                .min_by_key(|(counts, _)| (counts.distance(), std::cmp::Reverse(counts.matches)))
                .unwrap();
            current[column + 1] = counts;
            if trace_alignment {
                trace[(row + 1) * columns + column + 1] = step;
            }
        }
        std::mem::swap(&mut current, &mut previous);
    }

    let mut counts = previous[columns - 1];
    let mut edits = Vec::new();
    if trace_alignment {
        let (mut row, mut column) = (baseline.len(), candidate.len());
        while row > 0 || column > 0 {
            let kind = trace[row * columns + column];
            let baseline_word = if matches!(kind, Step::Insert) {
                None
            } else {
                row -= 1;
                Some(baseline[row].as_str())
            };
            let candidate_word = if matches!(kind, Step::Delete) {
                None
            } else {
                column -= 1;
                Some(candidate[column].as_str())
            };
            if baseline_word.is_some() && excluded.get(row) == Some(&true) {
                match kind {
                    Step::Match => counts.matches -= 1,
                    Step::Substitute => counts.substitutions -= 1,
                    Step::Delete => counts.deletions -= 1,
                    Step::Insert => unreachable!(),
                }
            } else if show_edits && !matches!(kind, Step::Match) {
                edits.push(Edit {
                    kind,
                    baseline_word,
                    candidate_word,
                });
            }
        }
        edits.reverse();
    }
    Ok((counts, edits))
}

#[derive(Serialize)]
struct WordScore {
    baseline_words: usize,
    candidate_words: usize,
    #[serde(flatten)]
    counts: Counts,
    word_edits: usize,
}

impl WordScore {
    fn new(baseline: &[String], candidate: &[String], counts: Counts) -> Self {
        Self {
            baseline_words: baseline.len(),
            candidate_words: candidate.len(),
            counts,
            word_edits: counts.distance(),
        }
    }
}

const NORMALIZATION: &str = "lowercase_alphanumeric_words_v1";

#[derive(Serialize)]
struct ReferenceAccuracy {
    reference_file: String,
    normalization: &'static str,
    #[serde(flatten)]
    words: WordScore,
    word_error_rate: f64,
}

struct Reference {
    path: PathBuf,
    words: Vec<String>,
}

impl Reference {
    fn new(path: &Path, text: &str) -> Result<Self, String> {
        let words = words(text);
        if words.is_empty() {
            return Err(format!(
                "reference transcript {} contains no words",
                path.display()
            ));
        }
        Ok(Self {
            path: path.to_owned(),
            words,
        })
    }

    fn score(&self, text: &str) -> Result<ReferenceAccuracy, String> {
        let candidate = words(text);
        let (counts, _) = align(&self.words, &candidate, false)?;
        Ok(self.accuracy(&candidate, counts))
    }

    fn accuracy(&self, candidate: &[String], counts: Counts) -> ReferenceAccuracy {
        ReferenceAccuracy {
            reference_file: file_name(&self.path),
            normalization: NORMALIZATION,
            words: WordScore::new(&self.words, candidate, counts),
            word_error_rate: counts.distance() as f64 / self.words.len() as f64,
        }
    }
}

#[derive(Serialize)]
struct Agreement {
    baseline_file: String,
    normalization: &'static str,
    #[serde(flatten)]
    words: WordScore,
    word_agreement_ratio: Option<f64>,
}

#[derive(Serialize)]
struct Comparison<'a> {
    agreement: Agreement,
    #[serde(skip_serializing_if = "Option::is_none")]
    edits: Option<Vec<Edit<'a>>>,
}

pub fn validate(path: &Path, reference: Option<&Path>, update: bool) -> Result<(), String> {
    let lock = update.then(|| UpdateLock::take(path)).transpose()?;
    let mut loaded = Loaded::read(path)?;
    let validation = validate_structure(&loaded.result)?;
    let accuracy = if let Some(reference) = reference {
        let text =
            fs::read_to_string(reference).map_err(|e| format!("cannot read reference: {e}"))?;
        Some(Reference::new(reference, &text)?.score(&loaded.result.transcription.text)?)
    } else {
        None
    };
    if let Some(lock) = lock {
        loaded.add_evaluation("validation", &validation)?;
        if let Some(accuracy) = &accuracy {
            loaded.add_evaluation("reference_accuracy", accuracy)?;
        }
        lock.publish(path, &loaded.yaml)?;
    }
    #[derive(Serialize)]
    struct Output {
        validation: Validation,
        #[serde(skip_serializing_if = "Option::is_none")]
        reference_accuracy: Option<ReferenceAccuracy>,
    }
    print_yaml(&Output {
        validation,
        reference_accuracy: accuracy,
    })
}

pub fn compare(
    baseline_path: &Path,
    candidate_path: &Path,
    show_edits: bool,
    update: bool,
) -> Result<(), String> {
    let lock = update
        .then(|| UpdateLock::take(candidate_path))
        .transpose()?;
    let baseline_result = Loaded::read(baseline_path)?;
    let mut candidate_result = Loaded::read(candidate_path)?;
    validate_structure(&baseline_result.result)?;
    validate_structure(&candidate_result.result)?;
    if baseline_result.result.metadata.input != candidate_result.result.metadata.input {
        return Err("results describe different input recordings".into());
    }
    let baseline = words(&baseline_result.result.transcription.text);
    let candidate = words(&candidate_result.result.transcription.text);
    let (counts, edits) = align(&baseline, &candidate, show_edits)?;
    let words_in_longer_result = baseline.len().max(candidate.len());
    let agreement = Agreement {
        baseline_file: file_name(baseline_path),
        normalization: NORMALIZATION,
        words: WordScore::new(&baseline, &candidate, counts),
        word_agreement_ratio: (words_in_longer_result > 0)
            .then(|| counts.matches as f64 / words_in_longer_result as f64),
    };
    if let Some(lock) = lock {
        candidate_result.add_evaluation("agreement", &agreement)?;
        lock.publish(candidate_path, &candidate_result.yaml)?;
    }
    print_yaml(&Comparison {
        agreement,
        edits: show_edits.then_some(edits),
    })
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn print_yaml(data: &impl Serialize) -> Result<(), String> {
    let mut out = io::stdout().lock();
    serde_yaml::to_writer(&mut out, data).map_err(|e| format!("cannot write evaluation: {e}"))?;
    out.flush()
        .map_err(|e| format!("cannot flush evaluation: {e}"))
}

struct UpdateLock {
    lock_path: PathBuf,
    _file: File,
}

impl UpdateLock {
    fn take(path: &Path) -> Result<Self, String> {
        let name = path.file_name().ok_or("result path has no file name")?;
        let mut lock_name = OsString::from(".");
        lock_name.push(name);
        lock_name.push(".evaluation.lock");
        let lock_path = path.with_file_name(lock_name);
        let file = File::create_new(&lock_path)
            .map_err(|e| format!("cannot lock result {}: {e}", path.display()))?;
        Ok(Self {
            lock_path,
            _file: file,
        })
    }

    fn publish(self, path: &Path, data: &Value) -> Result<(), String> {
        let metadata = path
            .symlink_metadata()
            .map_err(|e| format!("cannot stat result: {e}"))?;
        if !metadata.is_file() {
            return Err("updates require a regular result file".into());
        }
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut temp = tempfile::NamedTempFile::new_in(parent)
            .map_err(|e| format!("cannot prepare update: {e}"))?;
        serde_yaml::to_writer(temp.as_file_mut(), data)
            .map_err(|e| format!("cannot serialize update: {e}"))?;
        temp.as_file()
            .set_permissions(metadata.permissions())
            .map_err(|e| format!("cannot preserve result permissions: {e}"))?;
        temp.as_file()
            .sync_all()
            .map_err(|e| format!("cannot sync update: {e}"))?;
        temp.persist(path)
            .map_err(|e| format!("cannot publish update: {}", e.error))?;
        Ok(())
    }
}

impl Drop for UpdateLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.lock_path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_each_kind_of_word_edit() {
        let baseline = words("The CAT stayed by the gate.");
        let candidate = words("Oh, the dog by the gate!");
        let (counts, edits) = align(&baseline, &candidate, true).unwrap();
        assert_eq!(
            (
                counts.matches,
                counts.substitutions,
                counts.deletions,
                counts.insertions
            ),
            (4, 1, 1, 1)
        );
        assert_eq!(counts.distance(), edits.len());
        assert_eq!(
            align(&[], &candidate, true).unwrap().1.len(),
            candidate.len()
        );
        assert_eq!(align(&baseline, &[], true).unwrap().1.len(), baseline.len());
    }
}
