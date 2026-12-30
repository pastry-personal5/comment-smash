# Live caption UX

Status: Active

Reviewed 2026-12-31 for P1-M20. This looks at how macOS 27 Golden Gate and other products present live and translated captions, and what that suggests for P1-M21. The suggestions are proposals. The resulting design is in [UX GUI](../ux-gui.md).

[UX GUI](../ux-gui.md) · [UX terms](../ux-terms.md) · [Presentation contract](../architecture/caption-assembly.md#presentation-contract)

## Live Captions in macOS 27

From Apple's [Live Captions guide](https://support.apple.com/guide/mac-help/mchldd11f4fd/mac) and [settings page](https://support.apple.com/guide/mac-help/mchla0b36db8/mac) for macOS 27 Golden Gate. The feature was not turned on or tried on the reference Mac, which runs 27.2.1.

| Behavior | How it works |
|---|---|
| Window | Stays on screen, can be moved and resized from any edge, and has **Restore Default Position** |
| No audio | Hides itself, unless **Keep Onscreen** is chosen |
| Pause | A button in the window, or **Stop Live Captions** in the menu bar |
| Audio source | A button in the window's corner, or **Computer Audio** and **Microphone** in the menu bar |
| Appearance | Font family, font size, font color and background color |
| Shortcuts | Available for turning captions on or off and changing the source |

The guide describes no translation, caption history, or marking of text that may still change. That leaves three gaps Comment Smash fills.

Translation in macOS 27 is in a different feature. [Supported video apps](https://support.apple.com/guide/mac-help/mchlc1cb8d54/mac) can translate a video's existing English subtitles into another preferred language on the Mac. The viewer picks one language in the player.

## Other products

| Product | Worth noting |
|---|---|
| [Windows 11 live captions](https://support.microsoft.com/en-us/windows/use-live-captions-to-better-understand-audio-b52da59c-14b8-4031-aeeb-f6a47e6055df) | Can sit above or below the screen in reserved space, or float. A bigger window shows more lines. Translates into English on Copilot+ PCs, not into Korean. |
| [Android Live Caption](https://support.google.com/accessibility/android/answer/9350862) | A box that is dragged to move and double-tapped to grow from 2 to 12 lines. |
| [Google Meet](https://support.google.com/meet/answer/10964115) | The viewer picks “translate from” and “translate to”, and can scroll back through earlier translated captions. |
| [Microsoft Teams](https://support.microsoft.com/en-us/office/use-live-captions-in-microsoft-teams-meetings-4be2d304-f675-4b57-8347-cbd000a21260) | Font, size, color, number of lines and position can all be changed. |
| [LiveCaptions Translator](https://github.com/SakiRinn/LiveCaptions-Translator) | Adds model-based translation to Windows captions, with a separate transparent overlay window. The closest product to ours. |
| [Live Captions & Translation](https://chromewebstore.google.com/detail/live-captions-translation/ckpgjpenbhnkhcalechemlifbcinneen) | A Chrome extension that offers chat, subtitle, side-by-side and translation-only views. |

## What research says

- **Changing text is tiring.** In a [Google study](https://research.google/blog/modeling-and-improving-text-stability-in-live-captions/) with 123 people, more flicker went with more distraction and fatigue. Steadier captions with smooth scrolling and fading rated better. In early tests, people preferred stable text over corrections to words already shown.
- **Live translation makes flicker worse** when each update is translated again. [MeetDot](https://arxiv.org/abs/2109.09577) reduced it by holding back the last few words and scrolling smoothly. Comment Smash translates only confirmed captions, which avoids this problem at the cost of a later start.
- **Two languages together need not be harder to read.** In an [eye-tracking study](https://www.cambridge.org/core/journals/studies-in-second-language-acquisition/article/examining-the-effectiveness-of-bilingual-subtitles-for-comprehension-an-eyetracking-study/D3E6D4CDE5C5023CE085E95CA4D18ACE) of 112 Chinese learners of English, two-language subtitles helped understanding as much as native-language ones. That was a recorded documentary with both lines together, not live captions in two windows.
- **Korean reads best in short lines.** Netflix's [Korean guide](https://partnerhelp.netflixstudios.com/hc/en-us/articles/216001127-Korean-Timed-Text-Style-Guide) allows 16 characters per line and 12 characters per second for adults. It is written for prepared subtitles, so use it as a reference point.

No study was found on two separate caption windows, or on the delay between a caption and its translation.

## Suggestions for P1-M21

**Both windows**

1. Let the viewer change text size, and offer dark and light backgrounds. Remember each window's size and position.
2. Follow new captions while the viewer is at the bottom. If they scroll up, stay there and show a way back to the latest caption.
3. Never move or rewrite confirmed text. Show provisional text in a quieter style that does not rely on color alone.
4. Use gentle scrolling, and respect the macOS Reduce Motion setting.
5. Keep the window visible during silence, and show that the app is still listening.

**Korean window**

6. Show a short English line above each Korean caption, with an option to hide it. **Not adopted:** in P1-M21 the owner asked for English and Korean not to be shown together in one window. The design uses matching times and highlighting instead.
7. Add the caption's place when its English is confirmed, then fill in the Korean, so late replies do not push text around. Mark an unavailable translation quietly in the same place.
8. Leave out linked scrolling between windows at first. Matching times should make it unnecessary.

**Controls**

9. Keep Start, Stop and the audio source in the main window. A menu bar item like Apple's would be an addition to the v1.0.0 scope.

## Questions for the owner

- Should the Korean window show the English line by default? **No**, from the owner's P1-M21 request.
- Should the Korean window open by itself when translation is on? The P1-M21 design shows the panel when the viewer turns translation on.
- How many lines should be readable from the viewing distance, and on which display? Still open. Caption size is adjustable, and the starting size needs a check at the real distance.
- Should either window be able to stay on top? No. An always-on-top caption strip is [out of scope](../product-spec.md#out-of-scope-for-v100).

## Limits

This is based on published guides and papers. Apart from the Google article, papers were read as abstracts or excerpts. No product was tried by hand, so details such as animation, contrast and how original and translated text are paired were not checked.
