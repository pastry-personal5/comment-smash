# P1-M36 Architecture

Status: Active

How audio becomes requests to oMLX, and what happens when they fail. The design is in [Recognition and direct oMLX integration](../architecture/recognition-and-omlx.md).

[Milestone overview](milestone-36-rolling-transcription-overview.md)

## Modules

| File | Holds |
|---|---|
| `src/domain/windows.rs` | Which audio to send next, and which was missed |
| `src/adapters/rolling.rs` | The recognizer: one request at a time, failure limits and logs |
| `src/adapters/omlx.rs` | HTTP requests to oMLX |
| `src/adapters/config.rs` | `config/global_config.yaml` |
| `src/qualify.rs` | A test, run only on request, that plays a recording through real oMLX |

## Decisions

| Question | Decision |
|---|---|
| Which YAML library? | `serde-saphyr`, under MIT or Apache-2.0. It was updated in December 2026. `serde_yaml` is deprecated, and `serde_norway` and `serde_yaml_ng` have had no release since 2024. |
| How is the model checked at Start? | The app looks for it in the model list, then sends one second of silence. This also loads the model, so Start waits up to 60 seconds. |
| When does a failure end the session? | At once for a refused key or a missing model, after 3 unreachable requests in a row, or after 6 other failures in a row. A reply too long to be speech never does. |
| How long may a request take? | 5 seconds. Its audio is then left to the next window. |
| How are Debug logs turned on? | `config.logging.debug: true` in the local config. |
| Where is the config file? | In the repository the app was built from, so the app can start from any folder. |
