# P1-M43 Live Text

Status: Active

Show the Guardian's live posts about the chosen match, complete and unchanged. [Architecture](milestone-43-live-text-architecture.md)

Design: [Live text](../architecture/match-info.md#live-text) · [Guardian terms](../research/live-match-info.md#guardian)

## Scope

In scope: finding the live blog, the Live text tab, credits and links, **Read on the Guardian**, **Open BBC Sport** and the Guardian's request count in Status.

Out of scope: images and embeds inside posts, and any BBC content in the app.

## Completion checklist

- [x] Tests cover finding a blog by tags and by title, a match without a blog, and edited posts.
- [x] Tests cover when requests stop, and that posts are removed on a new match, on switching off and within 24 hours.
- [x] Tests with made-up posts show that scripts, styles and links other than HTTPS are dropped, and that content the app cannot show is announced with a link to the article.
- [x] A test shows that no post reaches an oMLX request, a log or a file.
- [x] The key and request addresses appear in no log.
- [x] The headline, byline, copyright notice, link and “Powered by The Guardian” logo are shown.
- [x] Live text follows the Info delay, and new posts do not move the text being read.
- [x] Live text carries on when Highlightly fails, and the reverse.
- [ ] A real live blog was followed during a match, and its posts matched the article.
- [x] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Notes

- Checked in the app on 2026-12-31 with the finished blog about Aston Villa – Liverpool. The tab showed the headline, byline, logo, posts and links, and the search found the blog by its club tags. Following a blog during a match is still open. The links were not pressed, because they open a browser in front of other work.
- No HTML library was needed. Our own reader keeps a short list of elements and drops the rest with its content.
- Posts cannot reach a file or a model by mistake: their type cannot be saved or printed, and only Info holds them. Tests check the printing and the log.
- The logo files are the Guardian's own “Powered by” PNGs for light and dark backgrounds, unchanged, from its [logo page](https://www.theguardian.com/open-platform/logos).
