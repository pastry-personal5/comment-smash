# P1-M37 Audio Capture

Status: Active

Capture the Mac's own sound or the microphone for a session. [Architecture](milestone-37-audio-capture-architecture.md)

## Scope

In scope: both audio sources through CPAL, gaps for lost audio, macOS permission text and failure reasons.

Out of scope: a button that opens the macOS permission setting, choosing one app's sound, and outputs other than the Mac speakers.

## Completion checklist

- [x] A test covers positions and gaps when audio is lost.
- [x] The formatting, Clippy, test and build gate passes.
- [ ] **System audio** gives captions from the Mac speakers, and playback sounds the same.
- [ ] **Microphone** gives captions.
- [ ] Refusing permission gives the right message. For System audio, macOS may deliver silence instead.
- [ ] Stop and restart work with both sources.
- [ ] Changing or removing the audio device during a session gives a reason or keeps working.

The open items need the owner at the Mac, because macOS asks for permission and someone must listen.
