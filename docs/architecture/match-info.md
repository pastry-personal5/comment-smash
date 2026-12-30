# Match info

Status: Active

Match info supplies the **Info** panel with the score, match times, events, lineups and live text of the chosen match. It runs independently of the caption session. Its only effect on captions is an optional lineup for name checking.

[Software architecture](../software-architecture.md) · [Source research](../research/live-match-info.md) · [Panel design](../ux-gui.md#info)

## Components

| Component | Responsibility |
|---|---|
| Match info rules (`domain`) | Define the match values. Decide the next request, which observation the viewer may see, and whether a lineup is usable. |
| Match info service (`app`) | Own the switch, the current match, the observations, the live posts and the outstanding requests. Publish match info snapshots and usable lineups. |
| Match info source (port in `app`) | Find a match, read its current state and read its lineups. |
| Highlightly source (`adapters`) | Implement the port. The only component that knows Highlightly's addresses, JSON, team IDs, state names and quota header. |
| Live text source (port in `app`) | Find the match's live blog and read its newest posts. |
| Guardian source (`adapters`) | Implement the port. The only component that knows the Guardian's addresses, tags, JSON and markup. |
| Info panel (`ui`) | Render the newest match info snapshot. |

No new layer is needed. The ports keep the providers at the edge, so another provider means a new adapter and a change in `main`. They are separate because either source can fail or be replaced without the other.

## Boundaries

```mermaid
flowchart LR
    Source["Match info source"] -->|Observations and failures| Info["Match info service"]
    Text["Live text source"] -->|Posts and failures| Info
    Info -->|Match info snapshots| Panel["Info panel"]
    Info -->|Usable lineup| Rosters["Roster library"]
    Rosters -->|New roster revision| Session["Session coordinator"]
```

- Values flow one way. The match info service does not know about rosters or sessions, and the session coordinator does not know where a roster came from. `main` connects the outputs to the inputs.
- Match info snapshots are separate from session snapshots, so an Info update never changes or delays a caption.
- Web data never enters transcription or translation requests, except that names from a lineup follow the same path as any [match roster](rosters-and-storage.md#matchday-lineup). Live posts never leave the match info service except to the Info panel.
- A failure, slow reply or used-up quota affects only Info. Captions, and name checking with its current roster, carry on.

## Values

| Value | Holds |
|---|---|
| Match | The provider's opaque match ID, home and away clubs, and scheduled kickoff |
| Observation | When it was received, match state, minute, score, events and statistics |
| Event | Minute, club, kind and the people named. Kinds are our own, and an unknown kind is dropped and counted. |
| Statistics | For each club, a value for each kind we know. A kind the source omits is absent, not zero. |
| Match details | Competition, round, venue, referee and weather |
| Background | The league table, each club's last five games and the last ten games between them |
| Lineup | For each club: starting formation, starters by row, and substitutes |
| Live blog | Headline, byline, copyright notice and article link |
| Live post | Post ID, published time, title, key-event mark and formatted text with its links |
| Snapshot | Match, match details, background, visible observation, lineups, approximate start and end times, live blog and visible posts, and each source's status and last update time |

Each port returns its values or a typed failure: not configured, no match today, no live blog, not available yet, quota used up, rejected key, unreachable, or unreadable reply. Successful replies also carry the number of requests left.

## Finding the match

Match info needs two clubs. The [checked-in club list](rosters-and-storage.md#choosing-a-roster) gives each club an ID of our own, and the adapter maps it to Highlightly's.

1. Ask for today's match with one club at home, then the other way round. Use the date in the UK, which can differ from the Mac's. This takes at most two requests and covers any competition.
2. If there is no match, say so. Ask again only on **Try again**, a change of clubs or a new day.
3. A new pair of clubs cancels the earlier work. Results for another match are ignored.

With a match sheet, use its two teams if both names are in the club list. Otherwise Info asks the viewer to choose clubs.

## Request schedule

A plain function takes the match state, the time and the requests left, and returns the next request and when to send it.

| Period | Request |
|---|---|
| Once the match is found | Table, last five games for each club, and head-to-head: four requests, once for each match |
| From 40 minutes before kickoff | Lineups every 15 minutes, until both are usable or 20 minutes after kickoff |
| Scheduled kickoff until the end | Match state every 90 seconds, and every 3 minutes at half time |
| Finished, postponed, cancelled, abandoned or awarded | None |

- Match state and lineups come first. Skip the background requests if fewer than 90 requests are left before kickoff, or if the match has already started with too few left to reach the end. The affected items then say so.
- Remove the chosen match from the last five and head-to-head games before publishing them, because the source includes its live score.
- Each match state reply also carries the events, statistics and match details, so choosing another sidebar item never sends a request. Tab and sidebar selection belong to `ui` alone.
- Send one request at a time, with a deadline and a response size limit.
- Read the requests left from each reply. If they would run out before the expected end, lengthen the interval to spread them. Extra time normally needs this.
- After a temporary failure, wait for the next scheduled request. After a rejected key or a used-up quota, stop until the viewer chooses **Try again** or the next day.
- Send nothing while the switch is off. Hiding the panel does not stop requests.

## Live text

1. Search today's Guardian minute-by-minute pages for both club tags. If there is none, look for a Premier League blog whose title names both clubs. Search every 10 minutes until one is found.
2. Ask for the 20 newest posts every 60 seconds. Merge them by post ID, so an edited post replaces its earlier version.
3. Stop 10 minutes after the match finishes, or after 60 minutes without a new post.

A match uses about 200 of the 500 daily requests. If the match info source fails, live text carries on by itself.

Follow the [Guardian's terms](../research/live-match-info.md#guardian):

- Show each post complete and unaltered, with the required credits and links. If a post holds something the panel cannot show, such as an image or embed, say so and link to the article.
- Never send posts to oMLX, translate them, search them for names or write them to disk or logs.
- Remove posts when the match changes, when the switch is turned off, and within 24 hours.
- Treat the markup as untrusted. Accept a short list of text elements and HTTPS links, and ignore scripts and styles.

## Delay

Web data can arrive before the same moment on a delayed stream. The viewer sets a delay, and a plain function returns the newest observation that is at least that old.

- The delay covers the score, minute, events, statistics, live posts, and start and end times. Lineups, match details, background and source problems are shown at once.
- A longer delay never takes back something already shown. A newer observation can, for example when a goal is cancelled.
- Measure age with the monotonic clock. Use wall-clock time only for kickoff and for display.

## Start and end times

The source gives the scheduled kickoff but no actual times. When the state changes between two observations, record the later one as the approximate start or end. If the app did not see the change, leave the time out.

## Lineups

A lineup is usable for name checking when it belongs to the chosen match and names 11 different starters for both clubs. Pass usable lineups to the roster library without the viewing delay. If the formation does not fit the rows, show the players as a list.

Treat all text from the source as untrusted. Keep plain text only, and bound its length and number. Do not load club logos.

## Privacy, credentials and storage

- Send Highlightly only the club IDs, date, time zone, match ID and its key. Send the Guardian only club tags, the date, article ID and its key. Never send audio, captions or translations.
- Read the keys from `config.info.highlightly.api_key` and `config.info.guardian.api_key` in the ignored `config/global_config.yaml`. If one is missing or malformed, report it and send that source no request. The other still works.
- The Guardian key travels in the request address, so never log addresses.
- Keep match data in memory. After a relaunch, fetch it again. Save only the switch, the delay, and the selected tab and sidebar item with the [viewer's settings](rosters-and-storage.md#saved-settings).
- Follow the [log rules](logging.md#logs).

## Tests

- Drive the schedule, delay, lineup and start-time rules with plain values and times.
- Drive the service with a stub source: late replies after a change of clubs, failures, and a used-up quota.
- Test both sources against replies on a local stub server, including unknown states, missing fields, shared blogs and unsafe markup. Write made-up Guardian posts for this, because real ones cannot be kept.
- Check that the chosen match never appears in the background games.
- Check that no live post reaches an oMLX request.
- Check that captions are identical with Match info off, working and failing.

P1-M22 already [checked both sources](../research/live-match-info.md#check-with-a-live-match) during live matches. Once the real sources are connected, follow one Premier League match from an hour before kickoff to full time. Record when lineups appear, how the score compares with the video, the requests used and the names that do not match Wikipedia.
