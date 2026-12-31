# P1-M43 Architecture

Status: Active

How posts travel from the Guardian to the screen and nowhere else.

[Milestone overview](milestone-43-live-text-overview.md)

## Modules

| File | Change |
|---|---|
| `src/domain/live_text.rs` | Blog, posts, formatted text, merging and removal rules |
| `src/app/live_text.rs` | The live text source port and its schedule, apart from the match data so either can fail alone |
| `src/adapters/guardian.rs` | Search, posts and tags |
| `src/adapters/markup.rs` | Reader for the markup of a post |
| `src/adapters/config.rs` | The Guardian key |
| `src/ui/info.rs` | The Live text tab and links |

## Decisions

| Question | Decision |
|---|---|
| How is the markup read? | Into a short list of our own text kinds: paragraph, heading, list, bold, italic and link. Everything else is reported as content the app cannot show. |
| Is an HTML library needed? | No. The real markup needs only a short list of elements, so a small reader of our own is enough. |
| How are links opened? | With the link opener from P1-M40, for HTTPS addresses only. |
| How is a post kept out of models and logs? | Post text has its own type, which only the Info snapshot carries and which does not print its content. |
| Where does the logo come from? | The Guardian's own file, checked in under its terms. |

## Order of work

1. Write merging, removal and stopping rules with tests.
2. Add the adapter against made-up replies on the stub server.
3. Build the tab and links.
4. Follow a real blog.

## Risks and open points

- The terms do not clearly cover a desktop app. Personal use is the plan, so ask the Guardian before sharing the app with anyone.
- Real posts must not be saved as test data.
- Not every match has a blog. The live check needs one that does.
