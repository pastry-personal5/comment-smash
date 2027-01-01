# Rosters and persistent storage

Status: Active

The roster library supplies the match roster used by name checking. It fetches two clubs from Wikipedia or reads a local match sheet, and keeps fetched clubs on disk for reuse. This document also covers the viewer's saved settings.

[Software architecture](../software-architecture.md) · [Product behavior](../product-spec.md#match-rosters-and-name-checking) · [Provider decision](../research/roster-providers.md#decision)

## Components

| Component | Responsibility |
|---|---|
| Roster rules (`domain`) | Define a club roster and a match roster. Derive spoken forms, and mark a form shared by several people as ambiguous. |
| Roster library (`app`) | Handle the viewer's choice, apply the freshness rule and return a match roster or a typed failure. Build a new revision when a lineup arrives. |
| Wikipedia source (`adapters`) | Fetch and parse club pages. [Match info](match-info.md) has its own source. |
| Match-sheet reader (`adapters`) | Read and validate the viewer's YAML file. It never modifies or copies the file. |
| Roster store (`adapters`) | Load and save fetched club rosters. |

## Roster values

A **club roster** holds the club, its players, its manager and its source. The club can have other spoken names. Each person has a display name, a surname, a role and an optional Korean name. A Wikipedia source records the page title, page link, revision ID, fetch time and license for attribution.

A **match roster** combines two different clubs. It has a revision and is fixed once built. The session keeps the copy it received at Start until a [lineup](#matchday-lineup) supplies a newer revision for the same clubs. Later refreshes affect only later sessions.

## Choosing a roster

1. The viewer picks a match in [Match setup](../ux-gui.md#match-setup), or two clubs by hand. A checked-in list maps each Premier League club to its Wikipedia page and its Highlightly team ID. Update the list each season. An opponent outside the list is [found by name](#opponents-outside-the-premier-league).
2. The library loads both clubs from the store. It uses copies fetched within the last 24 hours without a request.
3. It fetches the missing or older clubs in one request. The viewer can also ask for a refresh.
4. If a club's fetch fails, the library uses its stored copy and reports the fetch date. With no stored copy, it returns the reason so the viewer can load a match sheet.

Name checking needs both clubs. Roster work happens before Start and never delays an English-only session. A newer choice cancels the earlier one, and late results are ignored.

A match sheet replaces both clubs. Accept the [saved match-sheet format](../../assets/archive/prototype/data/epl-0000/input-text/aston-villa-vs-leeds-united.yaml), reading the team names, spoken names, managers, starters and substitutes. It has no Korean names, so the translation model spells them. Report an unreadable file, an unsupported schema version or a missing team.

## Opponents outside the Premier League

Cup and European opponents are not in the club list, so the library finds their page.

1. Search English Wikipedia for the source's club name and “football club”, limited to pages with the football club infobox.
2. Skip women's, reserve and youth teams. Take the first remaining page with a readable squad and manager.
3. Match setup shows the page's title and link, and offers the other remaining pages under **Change…**. The viewer's choice replaces the roster before Start, and is remembered for that club until the app quits. If no page qualifies, or the viewer picks **None of these**, the club has no squad.

In a [check of 15 opponents](../research/roster-providers.md#opponents-outside-the-premier-league), one search returned a different club with the same name. The right club was not among the results either, so **None of these** and a match sheet remain necessary.

Keep these rosters in memory only, because most opponents are met once. The search returns the pages it finds in the same reply, so it takes one request.

## Matchday lineup

When [Match info](match-info.md#lineups) supplies a usable lineup for the chosen clubs, the library builds a new revision of the match roster. A plain function in `domain` does this:

1. Keep only the starters and substitutes of both clubs, and the managers from Wikipedia.
2. Match each lineup player to that club's squad, ignoring case, accents and extra spaces. Try the full name, then the first initial and surname, because the source [shortens most names](../research/live-match-info.md#check-with-a-live-match). Accept a match only when one squad player and one lineup player fit.
3. A matched player keeps the squad entry's display name, surname and Korean name. An unmatched player keeps the lineup's name without its initial, and has no Korean name.
4. Derive spoken forms and ambiguous surnames again from the shorter list.

If a lineup is ready before Start, the session starts with it. If it arrives later, the library sends the new revision to the session coordinator. The coordinator accepts it only for the same clubs and only if it is newer. Name checks submitted afterwards use it. Finished and outstanding checks keep the roster they started with, and captions already shown do not change.

A lineup refines a fetched roster and never replaces a match sheet. Without a roster, a lineup alone does not make name checking available. Do not save the lineup revision with the club rosters.

## Wikipedia source

- Request the wikitext of the needed pages from the English Wikipedia API over HTTPS in one call. Send page titles only, or the opponent's club name when [searching for its page](#opponents-outside-the-premier-league).
- Set a deadline and a response size limit. On HTTP 429, report the failure and honor `Retry-After` before another request. Do not retry in the background.
- Read the first-team section and the manager. Support both known squad templates, and skip reserve and loan sections.
- Treat a page with no readable squad or manager as a failure for that club. Never save a partial roster.
- Treat page text as untrusted. Keep plain names only, and bound their length and number.
- Identify the app in the User-Agent with the project URL from `config.roster.wikipedia.contact` in the ignored `config/global_config.yaml`. If it is missing or not valid in a header, report a configuration failure and send no request. Stored rosters and match sheets still work.

The first team is the first section of the page with squad entries. All 20 club pages [were read this way](../research/roster-providers.md#check-with-the-real-parser).

## Korean names

Korean captions use the title of each person's Korean Wikipedia page. After fetching a squad, ask the English Wikipedia API for the Korean language links of its player and manager pages. It accepts up to 50 pages per request and returns the titles, so the app does not contact Korean Wikipedia.

- Remove any note in parentheses, such as “무릴루 (2002년)”.
- For a surname alone, use the last word of the Korean title. Use the first word for Japanese, Chinese and Hungarian players, whose family name comes first in Korean, as in “스즈키 자이온” and “소보슬러이 도미니크”. A surname of two words, such as “van Dijk”, takes two. The squad template gives the nationality.
- If the English and Korean names have different numbers of words, use the Korean title only for the full name. “Morato” links to his full legal name, which should not replace the short one.
- If two people in the match share a surname, supply only their full names.
- If there is no Korean page, leave the Korean name empty and let the translation model spell it.
- If this request fails, keep the roster without Korean names and try again at the next fetch.

Store the Korean names with the club roster, and credit the Korean pages along with the English ones.

On 2026-12-31, 396 of 595 players and managers of the 20 clubs [had a Korean name](../research/roster-providers.md#check-with-the-real-parser). The Korean spelling of the others may vary between captions.

## Persistent storage

| Data | Location | Lifetime |
|---|---|---|
| Fetched club rosters | `~/Library/Application Support/Comment Smash/comment-smash.sqlite3` | Until replaced by a newer fetch |
| Viewer settings | The same database | Until changed |
| Auto-correction entries | The same database | Until deleted in the app |
| Index of recordings | The same database | Until deleted in the app |
| Recordings | `data/recordings/` in the project folder | Until the viewer deletes them |
| Damaged files | `*.damaged-<time>.*` in the same folder | Until the viewer deletes them |
| oMLX key | `~/Library/Application Support/Comment Smash/omlx-key` | Until removed in Settings |
| Highlightly key | `~/Library/Application Support/Comment Smash/highlightly-key` | Until removed in Settings |
| Match information and live posts | Memory only | Until the match changes, Match info is turned off or the app quits. Live posts last [24 hours at most](match-info.md#live-text). |
| Status measurements and problem list | Memory only | [15 minutes, and until quit](status.md) |
| Traces and logs | `~/Library/Logs/Comment Smash/` | [One day](logging.md#rotation-and-retention) |
| Audio, captions, translations and name checks | Memory only, unless **Record** is on | [Until the next Start or quit](../product-spec.md#privacy-and-data) |

### Database

One SQLite database holds the settings, entries, rosters and the index of recordings. [Tables and decisions](../phase-1/milestone-50-sqlite-storage-architecture.md)

- Only this account can read it.
- Every save is one transaction. An interrupted save leaves the earlier data intact.
- The schema version is in the database, and the app upgrades an older one at launch.
- Treat a club roster that cannot be read as missing and fetch it again. Take club IDs from the checked-in club list, never from page or viewer text.
- If a roster cannot be saved, use the fetched one for this run and log the failure.
- Open the database before the window. Read rosters and write settings and rosters off the UI thread.

If the database is damaged, rename it and start a new one, and [tell the viewer](../ux-gui.md#damaged-data). Never delete it. If it is locked, not permitted or from a newer version, leave it as it is and run without saving.

Earlier versions used `settings.yaml`, `auto-correction.yaml` and `rosters/<club-id>.yaml`. At launch the app imports each of them once, and deletes it after its data reads back the same. Settings or entries that cannot be read are renamed like a damaged database.

### Recordings

While **Record** is on, a session is saved in a folder such as `2027-01-01-2005-hull-city-vs-liverpool`. [Files and decisions](../phase-1/milestone-51-recordings-architecture.md)

| File | Holds |
|---|---|
| `audio.wav` | What the model hears: 16 kHz mono, about 115 MB an hour. Silence takes the place of missed audio. |
| `captions.yaml` | Each caption with its start, English, corrected English, Korean and the results of its checks |
| `metadata.yaml` | The match, models, settings, full squads and auto-correction entries |

- A recorder thread writes the files. The session passes its audio and captions on and never waits. If a write fails or a minute of audio is waiting, that recording stops, and [the viewer is told](../ux-gui.md#recordings).
- Times count from the first audio of the recording. Turning Record off and on begins another one.
- The captions of a recording are updated until its session ends, because corrections and translations can come late.
- The files are saved every 10 seconds and when a recording, session or the app ends.
- Only this account can read them. Never save keys, Guardian posts, Match info or the matchday lineup, and never log a folder name.
- The list comes from the index and the folders on disk. A folder that is not in the index is added from its `metadata.yaml`.
- Deleting moves a folder to the Trash. It must be directly inside `data/recordings/`, not a link, and not in use.

## Auto-correction entries

The entries of every team are saved under the team's name. Every change saves all of them. A Korean entry whose heard word is in Hangul is [replaced after translation](caption-assembly.md#auto-correction-entries). If the database cannot be used, the app uses no entries and none can be added. Logs get only the number of entries.

## Saved settings

Save the audio source, the Record switch, transcription model, two clubs or match-sheet path, name checking setting, Korean translation mode, Match info setting, Info delay, and Info tab and sidebar item when the viewer changes them. Restore them at launch and wait for the viewer to press **Start**. The clubs or match sheet are the exception: they are [selected again only if they fit the match list](../ux-gui.md#match-setup), and are otherwise offered as **Last used**.

Also save whether to [ask before quitting](../ux-gui.md#main-window), the [Settings pages](../ux-information-architecture.md#settings-pages), caption size, Show times, the layout, each panel's place, and the size and position of the main window and floating panels. If a window's display is gone, open it on the main display.

- Save each value in a row of its own in the [database](#database). If nothing is saved, use the first-launch defaults. If one value is invalid, reset only that value.
- Save choices only, including the oMLX host and port. Captions are saved only in [recordings](#recordings).
- Keep the oMLX and Highlightly keys in files of their own that only this account can read, and out of the database. Never edit `config/global_config.yaml`, which holds the other keys.
- Restored clubs go through the normal [freshness rule](#choosing-a-roster). Read a match sheet again from its path.
- If a saved source, model, club or file is no longer available, say so and let the viewer choose again. Never switch the audio source silently.
- If the restored roster cannot be loaded, name checking is unavailable and **After correction** cannot run. English captions can still start.
- If a save fails, keep the choice for this run and log the failure.
