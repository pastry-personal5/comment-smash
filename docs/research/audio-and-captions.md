# Audio input and live captions

Status: Draft

P1-M1 asks which audio reaches the recognizer and when a displayed word can change. The [prototype](../../assets/archive/prototype/README.md#live-captions-prototype) captures the default macOS input or system playback. Capture scoped to a particular browser or process remains a research option.

## Can browser playback reach the recognizer?

Start with Mac system audio. [Core Audio taps](https://developer.apple.com/documentation/coreaudio/capturing-system-audio-with-core-audio-taps) select processes and feed an aggregate device. Apple's sample requires NSAudioCaptureUsageDescription. [Rust bindings](https://docs.rs/objc2-core-audio/latest/objc2_core_audio/fn.AudioHardwareCreateProcessTap.html) expose the tap operation. Browser audio may come from a helper shared by tabs. Play speech in a second tab and another app separately to establish what the tap actually includes. Repeat after a browser restart.

[ScreenCaptureKit](https://developer.apple.com/documentation/screencapturekit/capturing-screen-content-in-macos) offers application filtering with screen recording permission. Compare it if process selection fails. For the secondary microphone case, use the same passage played through the home theatre at a fixed volume and distance. Record room conditions. Compare [Apple Live Captions](https://support.apple.com/guide/mac-help/get-live-captions-of-spoken-audio-mchldd11f4fd/mac) on both inputs.

First use a known permitted speech file. Check permission denial, silence, channel levels, clipping, sample rate and device changes. Listen for speech loss after downmixing a multichannel source. Preserve the playback mix and convert only the recognition copy to the [server format](omlx-and-models.md).

Then check permitted Coupang Play playback with and without capture on the same browser, English track and HDMI route. Record resolution, HDR, frame cadence, channel layout, audible dropouts and lip sync. A working control with silent service input leaves that route unproven. Stop if access is restricted or viewing quality drops. No cited API guarantees access to this broadcast.

## When can a caption change?

Apple distinguishes volatile results from finalized segments and provides audio timing. A partial surname may become a full name as more speech arrives. Appending every result would duplicate words. Evaluate replacement of the affected time range while retaining finalized text. [Apple SpeechAnalyzer walkthrough](https://developer.apple.com/videos/play/wwdc2025/277/)

For a future playback comparison, record the end of each spoken name, its first correct appearance and its finalization. Report median and 95th percentile delays separately, plus names that never appear correctly. Include rapid consecutive names and a stop in mid-sentence to expose duplicated or lost text.
