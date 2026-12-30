# Live match information sources

Status: Active

Reviewed 2026-12-31 for P1-M22. This compares sources for lineups, scores, match times and live text in the **Info** panel. The owner limited the choice to free sources: Highlightly's free plan and the Guardian's developer key. Both were checked during live matches on one evening.

## Decision

- **Highlightly Basic** also supplies the match list in Match setup. The owner dropped web search for this in P1-M23.
- **Highlightly Basic** supplies the match, score, minute, events and lineups. It is free, with 100 requests a day.
- **Guardian Open Platform** supplies live-blog posts for the **Live text** tab. The owner registered a developer key and chose to use it.
- **BBC Sport** opens in the viewer's browser from a button.

The [match info design](../architecture/match-info.md) follows from these facts.

## Highlightly

| Need | What the documentation says |
|---|---|
| Cost and quota | [Basic is $0 with 100 requests a day](https://highlightly.net/football-api/), and lists live scores, lineups and live events. Pro is $9.49 a month with 7,500 requests a day. |
| Finding a match | [Matches](https://highlightly.net/football-api/documentation/matches/) filters by date, home team and away team. |
| Score and minute | [Match by ID](https://highlightly.net/football-api/documentation/matches/by-id/) returns the state, minute, score and events in one response. |
| Events | Goals, own goals, penalties, cards, substitutions and VAR decisions, with a minute and names. The [event feed](https://highlightly.net/football-api/documentation/events/) refreshes once a minute. |
| Lineups | [Starting eleven by row, substitutes and formation](https://highlightly.net/football-api/documentation/lineups/), requested from 40 minutes before kickoff and refreshed every 15 minutes. No manager. |
| Start and end times | A scheduled date and a match state such as First half or Finished. No actual start or end time. |
| Remaining quota | Every response carries [`x-ratelimit-requests-remaining`](https://highlightly.net/football-api/documentation/getting-started/authentication/). |
| Terms | [Storing and displaying the data in your own app is allowed](https://highlightly.net/terms/). Supplying it to others as data is not. The provider says the data comes from public sources and can be late or wrong. |

A match takes about 85 of the 100 requests: about 72 for the match state, 4 for lineups, 2 to find the match and 4 for the table and form. The free plan therefore covers one match a day. This is a limit on requests, not on matches: listing a whole day costs two.

### Check with a live match

Checked on 2026-12-30 (UK date) with the owner's key, during Aston Villa v Liverpool.

- One request with both club names and the UK date found the match. The reply said all data is available on the free plan.
- One request for the Premier League and the date returned seven matches with their state, minute and score.
- The match had its score, minute, goals and both lineups with formation and nine substitutes each.
- The match reply also held about 40 statistics for each club, the venue, referee and weather.
- A goal appeared in one reply and was gone in the next, so the score can go down.
- Most lineup names are shortened, such as “Z. Suzuki”, and one had a double space. Full names matched only 4 of 40 players to the Wikipedia squads. An initial and surname matched another 34.
- The two misses were “Alysson Edward”, listed as “Alysson” on Wikipedia, and W. Wright, who is not on the club page.

### Delay during live matches

Seven Premier League matches were watched for 40 minutes the same evening, at one Highlightly request every 90 seconds and one Guardian request every 60 seconds.

- Eight goals that stood appeared. For the seven outside added time, the source's match clock was 0 to 2 minutes past the goal's minute when the goal was first seen. This compares the source with itself. Nobody timed the goals against the video.
- One more goal was shown, then removed by the next request.
- Half time was seen in two matches and full time in three. The full-time changes came 114 to 117 minutes after the scheduled kickoff.
- The minute stays at 45 or 90 during added time.
- 24 new Guardian posts were seen 1 to 53 seconds after their publication time, with a median of 24 seconds.
- No request failed.

### Check of the match list

Checked on 2026-12-31 with the owner's key, using eight requests.

- Future dates work. The Premier League on 2 January returned all seven matches with kickoff times.
- One request for England on a date covers the Premier League, FA Cup and League Cup, along with lower leagues and youth competitions. The four dates tried held 4 to 59 matches, within the 100 of one reply.
- European matches are listed under the country “World”. 20 January returned nine Champions League matches. Europa League and Conference League dates were not tried.
- So two requests list every match with a Premier League club for a day.
- The list gives no stadium or home country. A Champions League match three weeks away had an empty venue in its own reply, and the team reply had no country.
- Each match in the list carries its score field, so the app must remove it.

### Items for the Info sidebar

Each was requested once during the same match.

| Item | Extra requests for a match | Refresh | Choice |
|---|---|---|---|
| Events | None, in the match reply | [Every minute](https://highlightly.net/football-api/documentation/events/) | Include |
| Statistics | None, in the match reply | [Every 5 minutes](https://highlightly.net/football-api/documentation/statistics/) on its own route | Include |
| Venue, referee, weather | None, in the match reply | Not stated | Include as Match details |
| Lineups | About 4 | Every 15 minutes | Include |
| [League table](https://highlightly.net/football-api/documentation/standings/) | 1 | Up to an hour after a match ends | Include as Table |
| [Last five games](https://highlightly.net/football-api/documentation/last-five-games/) | 2, one for each club | When a game finishes | Include in Form |
| [Head-to-head](https://highlightly.net/football-api/documentation/head-2-head/), last ten games | 1 | Not stated | Include in Form |
| [Player figures](https://highlightly.net/football-api/documentation/box-score/) | About 24 at its refresh rate | Every 5 minutes | Leave out. It does not fit the daily quota. |
| Top players | None, in the match reply | Not stated | Leave out. Only three players for each club, with three figures each. |
| Win predictions | None, in the match reply | Not stated | Leave out. A computed guess does not help the viewer follow the match. |
| News links | None, in the match reply | Not stated | Leave out. They were articles from other sites, and headlines can reveal the score. |
| [Video highlights](https://highlightly.net/football-api/documentation/highlights/) | 1 or more | Every minute | Leave out. Clips can reveal goals. |

The head-to-head reply listed the match in progress first, with its current score. The app must remove it, or it would defeat the Info delay.

## Guardian

Checked on 2026-12-31 with the owner's key. Only structure, times and counts were read, not the text of the posts.

| Need | Finding |
|---|---|
| Cost and quota | [Free for non-commercial use](https://open-platform.theguardian.com/access/). The key allows 500 requests a day and 60 a minute, reported in reply headers. |
| Finding a blog | Searching minute-by-minute pages by date and both club tags finds a blog about one match. |
| Shared blogs | A blog covering several matches had no club tags, although its title named the clubs. Some matches may have no blog. |
| Newest posts | `show-blocks=body:latest:20` returns the 20 newest posts with IDs, times, titles and key-event marks. In two live blogs they covered about 25 and 45 minutes. |
| Format | Those 40 posts held only text, with paragraphs, bold, italics, headings and lists. Other posts may hold images or embeds. |
| Live flag | `liveBloggingNow` was true during a match and false for older blogs. |

The [terms](https://www.theguardian.com/open-platform/terms-and-conditions) set these limits:

- Show posts unaltered, with the headline, byline, copyright notice, links, a link to the article and the “Powered by The Guardian” logo.
- Do not translate posts, combine them with AI, or use them for text analysis.
- Delete or fetch again within 24 hours. Personal, non-commercial use only.

The terms are written for registered websites and broadly bar automated tools, while the access page names app developers as intended users of the free key. They do not clearly cover a desktop app. Ask licensing@theguardian.com before sharing the app with anyone else.

## Sources ruled out

| Source | Why |
|---|---|
| BBC live pages | The [BBC's rules](https://www.bbc.co.uk/robots.txt) bar scraping, AI search and summaries, including for your own use. Opening the page in a browser is ordinary use. |
| General web search | Reviewed again for the match list in P1-M23. Brave costs [$5 per 1,000 requests with $5 of monthly credit and needs a card](https://api-dashboard.search.brave.com/documentation/pricing), and documents no structured fixtures. Returns links and extracts instead of a live feed, so scores could be old and would need a model to read them. [Brave](https://api-dashboard.search.brave.com/terms-of-service) also bars storing results. |
| Sportmonks | Documents all the data, including [text commentary](https://docs.sportmonks.com/v3/endpoints-and-entities/endpoints/commentaries), [updates every 10 seconds](https://docs.sportmonks.com/v3/tutorials-and-guides/tutorials/livescores-and-fixtures/livescores) and [period start and end times](https://docs.sportmonks.com/v3/tutorials-and-guides/tutorials/includes/periods). Paid, at a reported €29–34 a month. |
| openfootball | A [public-domain file](https://github.com/openfootball/football.json) with all 380 matches of 2026/27 and kickoff times. Its latest score was from 20 September, so it may miss rescheduled matches. |
| football-data.org | [Free scores and schedules are delayed](https://www.football-data.org/pricing). Lineups need the €29 plan. |
| TheSportsDB | [Live scores need the $9 plan](https://www.thesportsdb.com/pricing). The free lineup is [limited to 5 entries](https://www.thesportsdb.com/documentation). |
| API-Football | Users report that its free plan covers only past seasons. Not confirmed with the provider. |
| ESPN and Fantasy Premier League | Ruled out earlier by [their terms](roster-providers.md#comparison). |

If the free data proves too late or incomplete, Sportmonks is the first alternative to try. It also documents text commentary.

## What was not confirmed

- When lineups appear before kickoff. They were first read during the match.
- How far the score runs ahead of or behind the owner's video stream.
- Whether the data stays complete over a whole match and on other days.
- When its daily quota resets.
- How many matches have a Guardian blog.
