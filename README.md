# Comment Smash

A macOS app that listens to audio and displays a streaming transcription, using a predefined vocabulary of football player and manager names to improve recognition.

## File transcription CLI

Use the Rust CLI to compare installed oMLX models on a local WAV. It requires Cargo, a local alt-ai 6.4.0 or later checkout at the path in [Cargo.toml](Cargo.toml), and oMLX listening on `127.0.0.1:8196`. From the project root, keep the API key at `config.ai_backend.omlx.api_key` in the ignored `config/global_config.yaml`.

Copy the [example run config](examples/transcription-config.yaml) and select a model installed in oMLX. Run from the project root:

```sh
cargo run --locked -- path/to/input.wav \
  --config examples/transcription-config.yaml --output result.yaml
```

The YAML result records model settings, elapsed time, and approximate audio chunk boundaries. The input must be a nonempty PCM16 RIFF/WAVE file. The output path must be new. Decoder overrides such as `temperature` must be omitted or `null` with the stock connector. For a paired comparison, use the same WAV and settings and change only the model and output path. See the [run config and result formats](docs/phase-1/milestone-02-file-transcription-cli-architecture.md).

## License

Licensed under the Apache-2.0 license. See [LICENSE](LICENSE).

## Contributing

Contributors and AI agents: see [AGENTS.md](AGENTS.md) and [docs/contribution-guide.md](docs/contribution-guide.md).
