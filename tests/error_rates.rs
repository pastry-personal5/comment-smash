use std::{fs, path::Path, process::Command};

fn transcript(path: &Path, recording: &str, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        format!(
            r#"schema_version: 1
metadata:
  input:
    file_name: {recording}
    bytes: 32044
    sample_frames: 16000
    duration_ms: 1000
    sample_rate_hz: 16000
    channels: 1
    encoding: pcm_s16le
transcription:
  text: "{text}"
  chunks:
    - start_ms: 0
      end_ms: 1000
      text: "{text}"
"#
        ),
    )
    .unwrap();
}

fn error_rates(dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_comment-smash-transcribe"));
    command.current_dir(dir).arg("error-rates");
    command
}

#[test]
fn ranks_default_experiments_per_recording_and_reports_missing_references() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("data/epl-0000/output-text");
    let truth = root.join("openai-astra-6.3-high");
    transcript(&truth.join("a--truth.yaml"), "a.wav", "The [unclear] goal!");
    transcript(&truth.join("sub/b--truth.yaml"), "b.wav", "Ball");
    transcript(&root.join("run/a--silent.yaml"), "a.wav", "");
    transcript(&root.join("run/a--words.yaml"), "a.wav", "the GOAL");
    transcript(&root.join("run/b--extra.yaml"), "b.wav", "Ball in play");
    transcript(&root.join("run/c--other.yaml"), "c.wav", "Goal");
    fs::write(root.join("run/config.yaml"), "model: test").unwrap();

    let output = error_rates(temp.path()).output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    assert!(stdout.contains("2 reference words"));
    let rows: Vec<_> = stdout
        .lines()
        .filter(|line| line.contains('%'))
        .map(|line| line.split_whitespace().collect::<Vec<_>>())
        .collect();
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[0][..7],
        ["0.00%", "0", "0", "0", "0", "n/a", "run/a--words.yaml"]
    );
    assert_eq!(rows[1][..5], ["100.00%", "2", "0", "2", "0"]);
    assert_eq!(rows[2][..5], ["200.00%", "2", "0", "0", "2"]);
    assert!(stderr.contains("c.wav") && stderr.contains("no ground truth"));
}

#[test]
fn scores_one_result_by_metadata_without_modifying_either_file() {
    let temp = tempfile::tempdir().unwrap();
    let reference = temp.path().join("truth/reference.yaml");
    let candidate = temp.path().join("result.yaml");
    transcript(&reference, "a.wav", "The CAT stayed by the gate.");
    transcript(&candidate, "a.wav", "Oh, the dog by the gate!");
    let before = [fs::read(&reference).unwrap(), fs::read(&candidate).unwrap()];
    let output = error_rates(temp.path())
        .args(["--ground-truth", "truth", "result.yaml"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let row = text.lines().last().unwrap();
    assert_eq!(
        row.split_whitespace().take(5).collect::<Vec<_>>(),
        ["50.00%", "3", "1", "1", "1"]
    );
    assert_eq!(fs::read(&reference).unwrap(), before[0]);
    assert_eq!(fs::read(&candidate).unwrap(), before[1]);
}

#[test]
fn rejects_unusable_references_and_mismatched_recordings() {
    let temp = tempfile::tempdir().unwrap();
    let reference = temp.path().join("truth/a.yaml");
    let candidate = temp.path().join("run/a--test.yaml");
    let check_error = |path: &str, message: &str| {
        let output = error_rates(temp.path())
            .args(["--ground-truth", "truth", path])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(message), "{stderr}");
    };
    transcript(&reference, "a.wav", "[unclear]");
    transcript(&candidate, "b.wav", "Ball");
    check_error("run", "contains no words");
    transcript(&reference, "a.wav", "Ball");
    check_error("truth/a.yaml", "outside the ground-truth directory");
    check_error("run", "no results match");
    transcript(&candidate, "a.wav", "Ball");
    let yaml = fs::read_to_string(&candidate).unwrap();
    fs::write(&candidate, yaml.replace("32044", "32046")).unwrap();
    check_error("run", "recording metadata differs");
    fs::write(&candidate, yaml.replace("end_ms: 1000", "end_ms: 900")).unwrap();
    check_error("run", "do not cover");
    transcript(&temp.path().join("truth/b.yaml"), "a.wav", "Goal");
    check_error("run", "duplicate ground truth");
}

#[test]
fn excludes_reference_names_but_counts_extra_words_and_lowercase_verbs() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    transcript(&root.join("truth/a.yaml"), "a.wav", "Dan Burn can burn");
    fs::write(root.join("truth/a.names.txt"), "Dan Burn").unwrap();
    transcript(&root.join("result.yaml"), "a.wav", "Byrne can run now");
    let output = error_rates(root)
        .args(["--ground-truth", "truth", "result.yaml"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("2 reference words excluding proper nouns"));
    assert_eq!(
        text.lines().last().unwrap().split_whitespace().nth(5),
        Some("100.00%")
    );
}
