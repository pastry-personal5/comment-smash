# P1-M37 Audio Capture

Status: Active

Capture the Mac's own sound or the microphone for a session. [Architecture](milestone-37-audio-capture-architecture.md)

## Scope

In scope: both audio sources through CPAL, gaps for lost audio, macOS permission text and failure reasons.

Out of scope: a button that opens the macOS permission setting, choosing one app's sound, and outputs other than the Mac speakers.

## Completion checklist

- [x] A test covers positions and gaps when audio is lost.
- [x] The formatting, Clippy, test and build gate passes.
- [x] **System audio** gives captions from the Mac speakers, and playback sounds the same. The owner confirmed this on 2026-12-31.
- [ ] **Microphone** gives captions.
- [ ] Refusing permission gives the right message. For System audio, macOS may deliver silence instead.
- [ ] Stop and restart work with both sources. System audio passed on 2026-12-31. Microphone is open.
- [ ] Changing or removing the audio device during a session gives a reason or keeps working. Changing the output during System audio passed on 2026-12-31. Microphone is open.
- [x] If sound starts long after Start, the first caption time matches the toolbar. Checked on 2026-12-31 with System audio and 40 seconds of silence.

On 2026-12-31 the owner deferred the open items to P1-M64, so this milestone stays Active until then. They need the owner at the Mac, because macOS asks for permission and someone must listen.
