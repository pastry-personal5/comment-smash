use super::{Loaded, Recording, Reference, ReferenceAccuracy, validate_structure};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

struct Experiment {
    input: Recording,
    reference: Reference,
    excluded: Vec<bool>,
    results: Vec<ResultRow>,
}

struct ResultRow {
    path: PathBuf,
    model: String,
    score: ReferenceAccuracy,
    without_names: Option<f64>,
}

fn collect_yaml(dir: &Path, exclude: Option<&Path>, paths: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() && Some(path.as_path()) != exclude {
            collect_yaml(&path, exclude, paths)?;
        } else if kind.is_file()
            && matches!(
                path.extension().and_then(|s| s.to_str()),
                Some("yaml" | "yml")
            )
        {
            paths.push(path);
        }
    }
    Ok(())
}

fn yaml_files(dir: &Path, exclude: Option<&Path>) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    collect_yaml(dir, exclude, &mut files)
        .map_err(|e| format!("cannot scan {}: {e}", dir.display()))?;
    files.sort();
    Ok(files)
}

fn load(path: &Path) -> Result<Loaded, String> {
    let loaded = Loaded::read(path)?;
    validate_structure(&loaded.result).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(loaded)
}

fn name_mask(path: &Path, text: &str) -> Result<Vec<bool>, String> {
    let list = path.with_extension("names.txt");
    let contents = match fs::read_to_string(&list) {
        Ok(contents) => contents,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("cannot read {}: {e}", list.display())),
    };
    let names: std::collections::BTreeSet<_> = contents.split_whitespace().collect();
    let mut mask = Vec::new();
    for token in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
    {
        for _ in super::words(token) {
            mask.push(names.contains(token));
        }
    }
    Ok(mask)
}

fn references(dir: &Path) -> Result<BTreeMap<String, Experiment>, String> {
    let mut experiments = BTreeMap::new();
    for path in yaml_files(dir, None)? {
        let result = load(&path)?.result;
        let text = result.transcription.text.replace("[unclear]", " ");
        let name = result.metadata.input.file_name.clone();
        let experiment = Experiment {
            excluded: name_mask(&path, &text)?,
            input: result.metadata.input,
            reference: Reference::new(&path, &text)?,
            results: Vec::new(),
        };
        if let Some(previous) = experiments.insert(name.clone(), experiment) {
            return Err(format!(
                "duplicate ground truth for {name} in {} and {}",
                previous.reference.path.display(),
                path.display()
            ));
        }
    }
    if experiments.is_empty() {
        return Err(format!("no ground-truth YAMLs in {}", dir.display()));
    }
    Ok(experiments)
}

fn canonical(path: &Path) -> Result<PathBuf, String> {
    path.canonicalize()
        .map_err(|e| format!("cannot resolve {}: {e}", path.display()))
}

pub fn run(ground_truth: &Path, candidate: Option<&Path>) -> Result<(), String> {
    let truth = canonical(ground_truth)?;
    let mut experiments = references(&truth)?;
    let root = match candidate {
        Some(path) => canonical(path)?,
        None => truth
            .parent()
            .ok_or("missing experiment directory")?
            .to_owned(),
    };
    if root.starts_with(&truth) {
        return Err("candidate must be outside the ground-truth directory".into());
    }
    let (base, paths) = if root.is_file() {
        (root.parent().unwrap_or(Path::new("")), vec![root.clone()])
    } else {
        // Run configs and match sheets share these folders with the transcripts.
        let mut paths = yaml_files(&root, Some(&truth))?;
        paths.retain(|p| {
            p.file_stem()
                .is_some_and(|s| s.to_string_lossy().contains("--"))
        });
        (root.as_path(), paths)
    };
    let mut missing = BTreeMap::new();
    for path in paths {
        let loaded = load(&path)?;
        let input = loaded.result.metadata.input;
        let Some(experiment) = experiments.get_mut(&input.file_name) else {
            *missing.entry(input.file_name).or_insert(0usize) += 1;
            continue;
        };
        if input != experiment.input {
            return Err(format!(
                "recording metadata differs between {} and {}",
                path.display(),
                experiment.reference.path.display()
            ));
        }
        let candidate = super::words(&loaded.result.transcription.text);
        let (counts, _) = super::align(&experiment.reference.words, &candidate, false)?;
        let score = experiment.reference.accuracy(&candidate, counts);
        let retained = experiment.retained_words();
        let without_names = if retained == 0 {
            None
        } else {
            let (filtered, _) = super::align_with_exclusions(
                &experiment.reference.words,
                &candidate,
                false,
                &experiment.excluded,
            )?;
            Some(filtered.distance() as f64 / retained as f64)
        };
        experiment.results.push(ResultRow {
            without_names,
            path: path.strip_prefix(base).unwrap_or(&path).to_owned(),
            model: loaded.yaml["run_config"]["model"]
                .as_str()
                .unwrap_or("-")
                .into(),
            score,
        });
    }
    for (name, count) in missing {
        eprintln!("{name} has no ground truth ({count} skipped)");
    }
    if experiments.values().all(|e| e.results.is_empty()) {
        return Err(format!(
            "no results match ground truth in {}",
            truth.display()
        ));
    }
    let mut out = io::stdout().lock();
    for experiment in experiments.values_mut() {
        if !experiment.results.is_empty() {
            experiment
                .write(&mut out)
                .map_err(|e| format!("cannot write error rates: {e}"))?;
        }
    }
    Ok(())
}

impl Experiment {
    fn retained_words(&self) -> usize {
        self.excluded.iter().filter(|&&name| !name).count()
    }

    fn write(&mut self, out: &mut impl Write) -> io::Result<()> {
        writeln!(
            out,
            "{}  |  {} reference words  |  {}",
            self.input.file_name,
            self.reference.words.len(),
            self.reference.path.display()
        )?;
        if !self.excluded.is_empty() {
            writeln!(
                out,
                "{} reference words excluding proper nouns",
                self.retained_words()
            )?;
        }
        writeln!(
            out,
            "     WER  Edits    Sub    Del    Ins  No names  Result (model)"
        )?;
        self.results.sort_by_key(|r| r.score.words.word_edits);
        for row in &self.results {
            let words = &row.score.words;
            writeln!(
                out,
                "{:7.2}%  {:5}  {:5}  {:5}  {:5}  {:>8}  {} ({})",
                row.score.word_error_rate * 100.0,
                words.word_edits,
                words.counts.substitutions,
                words.counts.deletions,
                words.counts.insertions,
                row.without_names
                    .map_or_else(|| "n/a".into(), |rate| format!("{:.2}%", rate * 100.0)),
                row.path.display(),
                row.model,
            )?;
        }
        Ok(())
    }
}
