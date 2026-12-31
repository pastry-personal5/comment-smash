# Roster providers

Status: Active

Reviewed 2026-12-30 for P1-M18. The owner chose Wikipedia for v1.0.0. The comparison and the original recommendation, a TheSportsDB Premium trial, are kept as the record behind that choice.

## Decision

v1.0.0 reads each club's current squad and manager from its English Wikipedia page. It needs no account or payment. The [roster design](../architecture/rosters-and-storage.md) follows these constraints:

- **Clubs, not fixtures.** Wikipedia supplies no fixtures. P1-M23 later added a [match list from Highlightly](live-match-info.md#check-of-the-match-list), which sets the two clubs. The roster is the full squad, with no matchday lineup. P1-M22 later added [lineups from Highlightly](live-match-info.md#decision), which narrow the squad on match day.
- **Two squad templates at least.** Seven of the eight sampled pages use `fs player` and Nottingham Forest uses `football squad player`. A page with no readable squad or manager must report a failure so the viewer can load the local YAML.
- **First-team section only.** Some pages also list reserve or loaned players. The coverage check below counted every squad entry on the page, so repeat it once the parser selects sections.
- **Few requests.** Fetch both clubs in one API request, and handle HTTP 429. Separate requests in quick succession were throttled during this review.
- **Identification.** Wikimedia asks for a User-Agent with contact details. The owner chose the project URL, [kept in the local config](../architecture/rosters-and-storage.md#wikipedia-source).
- **Attribution.** Credit Wikipedia with links to the source pages and the CC BY-SA license.
- **Open editing.** Pages can be out of date or wrong, so the local YAML stays available as the correction.

## Opponents outside the Premier League

Checked on 2026-12-31 for P1-M23. English Wikipedia was searched for 15 cup and European opponents by their Highlightly names, limited to pages with the football club infobox.

- The first result was the right club for 13, including “Viking”, “Como” and “York”.
- For “Lens”, the women's team came first and the right page second.
- For “Sabah FA”, an Azerbaijani club, the first results were Malaysian clubs, and the right page was not among the four returned.
- The 14 right pages all had squad entries and a manager. A real parser has not read them.
- Three requests in quick succession were refused with HTTP 429, and worked when spaced six seconds apart.

## Original recommendation

1. **Trial TheSportsDB Premium for one month.** It is the cheapest option with an official API for fixtures, squads and managers together. Its terms allow local storage and ask for no attribution.
2. **If its squads are incomplete, use API-Football or football-data.org with Deep Data.** Both document starters, substitutes and the coach in one match response. API-Football has the lower reported price. football-data.org has clearer published terms.
3. **Keep the local match-sheet YAML as the fallback**, as the [product specification](../product-spec.md#match-rosters-and-name-checking) already requires.

Fetch the squads and use the lineup only when it is available. Lineups appear at most about an hour before kickoff, and a squad already meets the product's definition of a roster. A squad is a longer list than a lineup, so it gives name checking more chances to pick a wrong name.

### Checks for a TheSportsDB trial

Use a Premium key on at least the four saved fixtures:

- Every matchday player appears in the squad list, and each club has exactly one current manager.
- Staff are filtered out by position. The list mixes players with coaches and executives.
- The lineup is complete, and note when it appears before a live kickoff.
- Recent transfers and accented names are correct.

## Comparison

| Provider | Squads and managers | Matchday lineup | Cost for this data | Terms that matter here |
|---|---|---|---|---|
| **TheSportsDB** | Team list includes players and staff, with the manager marked by position. Free key returns 10 per team, Premium up to 3,000. | Lineup lookup by match. Free key returns 5 entries, Premium up to 100. Publication time is not documented. | [$9 a month](https://www.thesportsdb.com/pricing) | [Local storage allowed, attribution optional](https://www.thesportsdb.com/docs_terms_of_use.php). Free key is for development and testing. |
| **API-Football** | Squads updated several times a week, coaches daily. | Starters, substitutes and coach, [20–40 minutes before kickoff](https://www.api-football.com/documentation-v3) where covered. | About $19 a month, reported by third parties. The free plan limits seasons. | [Reselling data needs permission](https://api-sports.io/terms). Local storage rules not confirmed. |
| **football-data.org** | [Team response](https://docs.football-data.org/general/v4/team.html) has squad, coach and staff. | [Match response](https://docs.football-data.org/general/v4/match.html) has lineup, bench and coach. Publication time is not documented. | [€29 a month](https://www.football-data.org/pricing) for Free + Deep Data. The free plan lists no squads or lineups. | [Visible attribution required](https://www.football-data.org/documentation/faq). Data may not be shown on your own service after cancelling. |
| **Sportmonks** | Season squads and a coach endpoint. | [About 1 hour before kickoff](https://docs.sportmonks.com/v3/tutorials-and-guides/tutorials/lineups-and-formations). | [€29 a month](https://www.sportmonks.com/football-api/plans-pricing/) for Starter. The free plan covers the Danish and Scottish leagues. | Its [terms](https://www.sportmonks.com/terms-of-service/) and [support page](https://www.sportmonks.com/integrity-support/) reportedly disagree on storage. Ask first. |
| **Wikipedia** | Squad and manager on each club page. No account. | None | Free | [CC BY-SA](https://creativecommons.org/licenses/by-sa/4.0/) attribution. Automated requests need [contact details](https://foundation.wikimedia.org/wiki/Policy:Wikimedia_Foundation_User-Agent_Policy). |
| **Fantasy Premier League** | Squads, no managers. No account. | None | Free | Undocumented API. Premier League [site terms](https://www.premierleague.com/en/terms-and-conditions) allow personal downloads but bar building a database without approval. |
| **ESPN** | Not checked | Matchday squad, no manager found. No account. | Free | Undocumented API. Disney's [terms](https://disneytermsofuse.com/english/) bar automated extraction. |

Fantasy Premier League and ESPN are ruled out by terms and the lack of a supported API. Wikipedia is a workable free alternative, but has no structured fixtures. Its club pages use at least two squad templates, so a parser would need upkeep.

## Coverage check

The check looked for each name from the four [saved match sheets](../../assets/archive/prototype/data/epl-0000/input-text/), ignoring accents. The sheets hold 179 distinct players across eight clubs, so this is a sample of the league. One sheet also lists a wider squad with academy players.

| Source | Players found | Managers found | Misses |
|---|---|---|---|
| Wikipedia, eight club pages | 171 of 179 | 8 of 8 | Young or fringe players |
| Fantasy Premier League | 173 of 179 | 0 of 8 | Four fringe players, plus Andy Robertson and Chema Andrés, probably listed under another form of their name |
| ESPN, Newcastle–Manchester City only | 40 of 40 | 0 of 2 | None |
| TheSportsDB free key, Newcastle–Manchester City only | 35 of 40 | 1 of 2 | See below |

TheSportsDB's free lists are cut to 10 people per team and gave 14 of the 40 players. Searching by name found another 21 at the correct club. The search for Nico González returned a different player at Juventus. Rico Lewis, Nico O’Reilly, Iliman Ndiaye, Rayan Cherki and manager Matthias Jaissle went unchecked because the free key hit its rate limit. This shows good coverage but does not prove that the Premium squad list is complete.

## Check with the real parser

P1-M44 repeated the check on 2026-12-31 with the app's own parser, which reads the first team only. Every one of the 20 club pages gave a squad and a manager.

- The four match sheets name 160 starters and substitutes. Ignoring accents, 156 are in the squads. The four others are young players: Alfie Cresswell, Callum Mills, Luca Gunter and Reece Munro. All eight managers match.
- 396 of the 595 players and managers have a Korean page with a usable name. The share runs from 10 of 34 at Hull City to 36 of 39 at Tottenham Hotspur.
- Searches for Lens, Wrexham, Viking and Real Madrid each put the right club first. A second or third result was usually a reserve team.

## What was not confirmed

- API-Football and Sportmonks refused automated page reads. Their rows rely on search extracts of their own pages, their public docs where linked, and third-party reports for the API-Football price. Check both sites in a browser before paying.
- No paid endpoint was called, and no lineup was observed before a live kickoff.
- Prices exclude any VAT.
