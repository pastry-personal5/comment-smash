# P1-M43 Live Text

Status: Planned

Show the Guardian's live posts about the chosen match, complete and unchanged. [Architecture](milestone-43-live-text-architecture.md)

Design: [Live text](../architecture/match-info.md#live-text) · [Guardian terms](../research/live-match-info.md#guardian)

## Scope

In scope: finding the live blog, the Live text tab, credits and links, **Read on the Guardian**, **Open BBC Sport** and the Guardian's request count in Status.

Out of scope: images and embeds inside posts, and any BBC content in the app.

## Completion checklist

- [ ] Tests cover finding a blog by tags and by title, a match without a blog, and edited posts.
- [ ] Tests cover when requests stop, and that posts are removed on a new match, on switching off and within 24 hours.
- [ ] Tests with made-up posts show that scripts, styles and links other than HTTPS are dropped, and that content the app cannot show is announced with a link to the article.
- [ ] A test shows that no post reaches an oMLX request, a log or a file.
- [ ] The key and request addresses appear in no log.
- [ ] The headline, byline, copyright notice, link and “Powered by The Guardian” logo are shown.
- [ ] Live text follows the Info delay, and new posts do not move the text being read.
- [ ] Live text carries on when Highlightly fails, and the reverse.
- [ ] A real live blog was followed during a match, and its posts matched the article.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.
