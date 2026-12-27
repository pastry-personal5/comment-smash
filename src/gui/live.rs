use crate::{
    capture,
    credentials::{CREDENTIAL_ID, KeyResolver},
};
use alt_ai::{
    Client, ConnectorConfig, CredentialRef, Event, FinalStatus, Limits, LiveTranscriptionOptions,
    OmlxConfig, Outcome, Profile,
};
use std::{sync::Arc, time::Duration};
use tokio::sync::{mpsc, oneshot};

pub enum Update {
    Listening,
    Caption(String),
}

pub async fn run(
    mut stop: oneshot::Receiver<()>,
    updates: mpsc::UnboundedSender<Update>,
) -> Result<Option<String>, String> {
    let client = Client::with_credentials(Arc::new(KeyResolver::load()?));
    let mut limits = Limits {
        startup: Duration::from_secs(90),
        no_progress: Duration::from_secs(120),
        ..Limits::default()
    };
    limits.wall_time.default = Duration::from_secs(3 * 60 * 60);
    limits.wall_time.ceiling = limits.wall_time.default;
    let profile = Profile {
        id: "comment-smash-live-gui".into(),
        revision: 1,
        model: "Qwen3-ASR-1.7B-bf16".into(),
        config: ConnectorConfig::Omlx(OmlxConfig {
            credential: Some(CredentialRef(CREDENTIAL_ID.into())),
            ..OmlxConfig::default()
        }),
        limits,
    };
    let mut options = LiveTranscriptionOptions::default();
    options.language = Some("en".into());
    let (audio, operation) = tokio::select! {
        biased;
        _ = &mut stop => return Ok(None),
        opened = client.transcribe_live(profile, options) => {
            opened.map_err(|e| format!("Cannot open the oMLX live session: {e}"))?
        }
    };

    let mut events = operation.events().map_err(|e| e.to_string())?;
    let first_event = tokio::select! {
        biased;
        _ = &mut stop => {
            drop(audio);
            operation.cancel().await;
            return Ok(None);
        }
        event = events.recv() => event,
    };
    if !matches!(first_event, Some(Event::Progress)) {
        drop(audio);
        return Err(outcome_error(&operation.result().await));
    }

    let (samples_tx, mut samples) = mpsc::channel(64);
    let (errors_tx, mut errors) = mpsc::channel(1);
    let stream = match capture::start(samples_tx, errors_tx) {
        Ok(stream) => stream,
        Err(error) => {
            drop(audio);
            operation.cancel().await;
            return Err(error);
        }
    };
    let _ = updates.send(Update::Listening);

    // A stop interrupts even a blocked send. Keep any PCM already taken from the queue
    // so the graceful drain can retry it after releasing the input device.
    let mut pending = None;
    let send_live = async {
        while let Some(chunk) = samples.recv().await {
            pending = Some(chunk);
            audio
                .send(pending.as_ref().unwrap().clone())
                .await
                .map_err(|e| e.to_string())?;
            pending = None;
        }
        Err::<(), String>("The audio input closed unexpectedly.".into())
    };
    let drain_events = async {
        while let Some(event) = events.recv().await {
            if let Event::Text(delta) = event {
                let _ = updates.send(Update::Caption(delta));
            }
        }
        operation.result().await
    };
    tokio::pin!(drain_events);

    let delivery = tokio::select! {
        biased;
        error = errors.recv() => Err(error.unwrap_or_else(|| "The audio input closed unexpectedly.".into())),
        _ = &mut stop => Ok(()),
        outcome = &mut drain_events => return Err(outcome_error(&outcome)),
        sent = send_live => sent,
    };
    drop(stream);
    if let Err(error) = delivery {
        drop(audio);
        let outcome = operation.result().await;
        if outcome.status == FinalStatus::Failed || outcome.status == FinalStatus::Rejected {
            return Err(outcome_error(&outcome));
        }
        return Err(error);
    }

    samples.close();
    let finish = async {
        if let Some(chunk) = pending {
            audio.send(chunk).await.map_err(|e| e.to_string())?;
        }
        while let Some(chunk) = samples.recv().await {
            audio.send(chunk).await.map_err(|e| e.to_string())?;
        }
        audio.finish();
        Ok::<_, String>(())
    };
    let outcome = tokio::select! {
        outcome = &mut drain_events => outcome,
        finished = finish => {
            finished?;
            drain_events.await
        }
    };
    if outcome.status == FinalStatus::Completed {
        Ok(Some(outcome.text))
    } else {
        Err(outcome_error(&outcome))
    }
}

fn outcome_error(outcome: &Outcome) -> String {
    format!(
        "oMLX session ended ({:?}): {:?}",
        outcome.status, outcome.diagnostics
    )
}
