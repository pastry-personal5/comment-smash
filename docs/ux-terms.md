# UX terms

Status: Active

This is the UX vocabulary for v1.0.0, extended in P1-M21 to P1-M24. Use these labels in UI text and the snake_case names for identifiers in code. Where each item appears is in [ux-information-architecture.md](ux-information-architecture.md).

## Windows and navigation

| Proposed UI label or term | Identifier | Meaning |
|---|---|---|
| Main window | `main_window` | The window with the main sidebar. |
| Main sidebar | `main_sidebar` | Switches between Transcribe, Status and Recordings. Its gear opens Settings. |
| Transcribe | `transcribe` | The screen for a session and its captions. Also the Settings page for transcription. |
| Status | `status` | The screen that shows how the app and its services are doing. Call the toolbar's state **session status**. |
| Settings | `settings` | The dialog for settings that rarely change. The main sidebar shows it as a gear. |
| Settings sidebar | `settings_sidebar` | Switches between Settings pages. |
| General | `general` | Settings page for oMLX, the Highlightly key and logs. |
| Translate | `translate` | Settings page for Korean translation. |
| Keyboard Shortcuts | `keyboard_shortcuts` | Settings page that lists the shortcuts. They cannot be changed. |
| Toolbar | `toolbar` | The single row above the panel grid. |
| More | `more_dialog` | The ⋯ button, and the dialog of quick settings it opens. |
| Saved data was damaged | `set_aside` | The dialog at launch that names what was reset and the damaged file that was kept. |
| Done | `close_dialog` | Close the More, Match setup or Settings dialog. |
| Help button | `help_button` | The bitmap ⓘ that opens a help message. Do not call it **Info**, which is a panel. |
| Help message | `help_message` | The short text a help button opens. |
| Message bar | `message_bar` | Appears under the toolbar when something needs attention. |

## Recordings

| Proposed UI label or term | Identifier | Meaning |
|---|---|---|
| Recordings | `recordings` | The screen that lists and plays recordings, and the card with the list. |
| Record | `record` | The switch that saves sessions. Do not call it **Save**. |
| Recording | `recording` | One saved part of a session. In the list, one that is still being recorded. |
| Missing | `missing` | A recording whose folder was removed outside the app. |
| Player | `player` | The card that plays the audio. |
| Details | `details` | The card with the models of a recording, **Show in Finder** and **Delete…**. |
| Move to Trash | `delete_recording` | Confirms **Delete…**. **Remove** for a Missing recording. |

## Status

| Proposed UI label or term | Identifier | Meaning |
|---|---|---|
| Status sidebar | `status_sidebar` | Switches between Overall and Problems. |
| Overall | `overall` | Page with every measurement card. |
| Problems | `problems` | Page about problems, and the card that counts them. |
| Card | `status_card` | A titled group of values. |
| Session | `session_card` | State, time, match and audio source. |
| Web requests | `web_requests` | Requests used and the daily limit. |
| Response time | `response_time` | Time from sending a request to its full reply. |
| Latest | `latest_reply` | The newest reply. Distinct from **Latest** in a caption panel. |
| Speed | `speed` | Tokens per second, or audio handled against real time. |
| tok/s | `tokens_per_second` | Tokens written per second. |
| × real | `real_time_factor` | Seconds of audio handled in one second. |
| Failed | `failed_requests` | Requests without a usable reply. |
| Missed audio | `missed_audio` | Stretches of audio that were never captioned. |
| Not checked | `not_checked` | Captions whose name check could not complete. |
| No Korean | `no_korean` | Captions that could not be translated. |
| Problem list | `problem_list` | Recent problems as text. |
| Clear | `clear_problems` | Empty the Problem list. |
| New problems | `new_problem_count` | The number beside Status in the main sidebar. Not shown as a label. |

## Match setup

| Proposed UI label or term | Identifier | Meaning |
|---|---|---|
| Match setup | `match_setup` | The dialog for choosing a match and checking settings before Start. Not **Setup**, which is too close to **Settings**. |
| Match list | `match_list` | The matches found for the day. |
| Competition | `competition` | A heading in the match list, such as Premier League or FA Cup. |
| Other | `other_competition` | Heading for any competition without its own. |
| Your time | `your_time` | Kickoff in the Mac's time zone. |
| Stadium time | `stadium_time` | Kickoff in the time zone where the match is played. Do not say **local time**, which could mean either. |
| Playing now, Finished, Postponed | `match_status` | A match's status in the list. Before kickoff it shows the time left. |
| Refresh | `refresh_matches` | Fetch the match list again. |
| Choose clubs… | `choose_clubs` | Pick two Premier League clubs by hand. |
| Change… | `change_opponent_page` | Pick another club found on Wikipedia for an opponent outside the Premier League. |
| None of these | `no_opponent_page` | None of the clubs found is right, so the opponent has no squad. |
| Last used | `last_used_match` | The previous clubs or match sheet, offered when the list cannot load. |

## Panels and layout

| Proposed UI label or term | Identifier | Meaning |
|---|---|---|
| Caption panel | `caption_panel` | An area that shows one kind of caption. Say **panel**, and keep **window** for a macOS window. |
| English | `english_panel` | Shows original English. |
| Corrected English | `corrected_english_panel` | Shows captions after name checking. The toolbar button is shortened to **Corrected**. |
| Korean | `korean_panel` | Shows Korean captions. |
| Info | `info_panel` | Shows match information from the web. It is a panel, but not a caption panel. |
| Layout | `layout` | Single, 2 columns, 3 columns, 2 rows, 3 rows or 2 by 2. |
| Cell | `grid_cell` | A place in the layout that holds one panel. |
| Docked | `docked` | The panel is in a cell. |
| Floating | `floating` | The panel is in its own window. |
| Hidden | `hidden` | The panel is not shown. Its work continues. |
| Dock | `dock` | Return a floating panel to the grid. |
| Move here, Swap with… | `drop_target` | Shown on the cell under a dragged panel. |
| Move to next cell | `move_to_next_cell` | Move a panel without dragging. |
| Latest | `latest` | Return to the newest caption. |
| Caption size | `caption_size` | Text size in every panel. |
| Show times | `show_times` | Show each caption's elapsed time. |
| Reset layout | `reset_layout` | Return to the English panel alone in one cell. |

## Session controls

| Proposed UI label | Identifier | Meaning |
|---|---|---|
| Audio source | `audio_source` | Where the app captures commentary. |
| Microphone | `microphone` | Audio captured through a microphone. |
| System audio | `system_audio` | Audio from supported macOS playback. |
| Transcription model | `transcription_model` | The speech-to-text model used for English transcription. |
| Match | `match` | The match, two clubs or match sheet in use. The toolbar button opens Match setup. |
| Refresh squads | `refresh_roster` | Fetch the two squads again. |
| Show | `show_result` | Uncover Info for a match that was over when it was chosen. |
| Show Korean pages | `korean_credits` | List the Korean Wikipedia pages that gave the names. |
| Advanced | `advanced_squads` | Opens **Advanced squad settings**, with auto-correction and the Korean pages. |
| Auto-correction | `auto_correction` | The viewer’s own corrections for a team: English to corrected English, English to Korean, and Korean words to replace. |
| Edit auto-correction… | `edit_auto_correction` | Add and delete entries. |
| Quick Edit | `quick_edit` | Fill in entries beside the names of the squad. Opens **Squad names** and **Quick Edit auto-correction**. |
| Squad names | `squad_names` | The names of a team, to copy. |
| + Add row | `add_row` | Add an entry for other words. |
| Load match sheet… | `load_match_sheet` | Use a local YAML file in place of the clubs. |
| No match | `no_match` | The first row of the match list. Go without clubs or a match sheet. |
| Start | `start` | Begin a session with the selected settings. |
| Stop | `stop` | End capture and let the app finish the captions it can. During startup, Stop cancels the attempt. |
| Name checking | `name_checking` | Optional check of names in confirmed English captions using the selected match roster. Defaults to off. |
| Korean translation | `korean_translation` | Optional English-to-Korean translation. Select a mode before Start. |

[Session lifecycle](architecture/audio-and-session.md#session-lifecycle) · [Name checking](architecture/caption-assembly.md#optional-name-checking)

## Match info

| Proposed UI label or term | Identifier | Meaning |
|---|---|---|
| Match info | `match_info` | The switch for fetching match information. Defaults to off. |
| Info delay | `info_delay` | How long Info holds back the score, minute, events, statistics, live text and times. |
| Match strip | `match_strip` | The clubs, score, minute and times at the top of Info. |
| Match data | `match_data` | Tab with everything from Highlightly. Distinct from **Match**, the toolbar button. |
| Info sidebar | `info_sidebar` | Chooses what the Match data tab shows. Not shown as a label. |
| Lineups | `lineups` | Sidebar item with the starting formation, starters and substitutes. |
| Events | `events` | Sidebar item with goals, penalties, cards, substitutions and VAR decisions. |
| Statistics | `match_statistics` | Sidebar item comparing the two clubs' figures. |
| Table | `league_table` | Sidebar item with the league table. |
| Form | `form` | Sidebar item with recent results and earlier games between the clubs. |
| Match details | `match_details` | Sidebar item with the competition, venue, referee and weather. |
| Live text | `live_text` | Tab with posts from the Guardian's live blog. |
| Read on the Guardian | `open_guardian_blog` | Open the live blog in the browser. |
| Starting formation | `starting_formation` | The formation at kickoff, such as 4-2-3-1. |
| Full squads | `full_squads` | Name checking uses every player in both squads. |
| Matchday lineup | `matchday_lineup` | Name checking uses the starters and substitutes. |
| Try again | `retry_match_info` | Ask the match information service again. |
| Open BBC Sport | `open_bbc_sport` | Open the BBC's scores and fixtures page in the browser. |

[Match info design](architecture/match-info.md)

## Korean translation modes

| Proposed UI label | Identifier | Meaning |
|---|---|---|
| Off | `off` | Default mode. The app produces English captions only. |
| From transcription | `from_transcription` | Translate the original English when its caption is confirmed. |
| After correction | `after_correction` | Requires **Name checking**. Use corrected English if the check accepts a change, or the original English if the check completes and keeps it. If the check cannot complete, the Korean caption is unavailable. |

[Translation contract](architecture/caption-assembly.md#optional-korean-translation)

## Caption terms

| Term | Identifier | Meaning |
|---|---|---|
| Caption | `caption` | Text shown for a portion of commentary. The architecture uses **caption span** for the ordered unit that carries this text and any associated results. |
| Caption history | `caption_history` | Captions accumulated in the current or most recent session. |
| Provisional caption | `provisional_caption` | The newest English text that can still change. The architecture calls the revisable end of the history the **provisional tail**. |
| Confirmed caption | `confirmed_caption` | English text that caption assembly has settled. Name checking and Korean translation use confirmed captions. |
| Unconfirmed caption | `unconfirmed_caption` | Readable English text retained after its segment closes before confirmation, such as after a gap or Stop. |
| Original English | `original_english` | English transcription before an accepted name correction. It stays accessible alongside optional results. |
| Corrected English | `corrected_english` | English text with an accepted name correction. |
| Korean caption | `korean_caption` | Korean translation attached to the corresponding English caption. Its translation state is pending, available or unavailable. |

Use **transcription** for converting speech to English text and **translation** for converting English text to Korean. Use **transcript** for the resulting English text taken together and **caption** for the text shown as commentary progresses.

[Caption presentation contract](architecture/caption-assembly.md#presentation-contract)

## Settings

| Proposed UI label | Identifier | Meaning |
|---|---|---|
| Appearance | `appearance` | Match macOS, Light or Dark. Also the Settings page that holds it. |
| Caption style | `caption_style` | How captions look: Simple, Traditional or Vivid. |
| Name colors | `name_colors` | The colors of names in Vivid: Home and away, or Club colors. |
| Clear captions automatically | `clear_captions` | Start a fresh page of captions after a set time. |
| Clear every | `clear_seconds` | The time before captions clear. |
| Theme, Captions, Clearing, Quitting, Logs, Model, Requests, Translation, Word choice | `settings_card` | Titles of the cards in Settings. |
| Ask before quitting during a session | `ask_before_quitting` | Whether quitting during a session asks first. |
| Host | `host` | The address of oMLX, always on this Mac. |
| Port | `port` | The port oMLX listens on. |
| API key | `api_key` | The key oMLX asks for. Hidden while typed. |
| Save and test | `save_and_test` | Save the connection and try it. |
| Remove key | `remove_key` | Delete the key saved in the app. |
| Quit without asking next time | `skip_next_time` | The checkbox in that question. It turns the setting off. |
| Audio in each request | `window_length` | Seconds of recent audio sent each time. |
| Send a request every | `request_cadence` | Time between transcription requests. |
| Name checking model | `name_checking_model` | The text model that checks names. |
| Translation model | `translation_model` | The model that translates to Korean. |
| Earlier captions sent | `context_captions` | Confirmed English captions sent along with each translation. |
| Temperature | `temperature` | How much the translation can vary. |
| Top-p | `top_p` | Limits word choice when temperature is above 0. |
| Top-k | `top_k` | Limits word choice when temperature is above 0. |
| Repetition penalty | `repetition_penalty` | Discourages repeated words. |
| Longest reply | `max_tokens` | Limit on the length of a translation. |
| Restore | `restore_recommended` | Return a page to the recommended values. |

## Session states and outcomes

| Term | Identifier | Meaning |
|---|---|---|
| Idle | `idle` | Ready for Start. The status says **Ready** before the first session and **Stopped** after one. Captions and the outcome from the last session can still be shown. |
| Starting | `starting` | Preparing the selected audio source and transcription model. |
| Listening | `listening` | Capturing audio and updating captions. |
| Finishing | `finishing` | Capture has ended and the app is processing the last accepted audio. |
| Interrupted | `interrupted` | The audio source failed during a session. Existing captions remain available with the reason. |
| Incomplete finalization | `incomplete_finalization` | The app could not finish processing the last accepted audio. Existing captions remain available. |

[How each state looks](ux-gui.md#states-and-messages) · [Session lifecycle](architecture/audio-and-session.md#session-lifecycle)
