# P1-M64 Architecture

Status: Planned

How the match trial is measured, where its evidence goes, and how faults are handled. The app itself changes only to fix faults.

[Milestone overview](milestone-64-match-trial-overview.md) · [Execution plan](milestone-64-match-trial-execution-plan.md)

## Modules

| File | Change |
|---|---|
| `src/qualify.rs` | If `metadata.yaml` is beside the WAV, take the clubs, competition, squads and auto-correction entries from it, and name the run after the folder. Other recordings work as before. |
| `src/qualify/translation.rs` | `score` can read another folder, named by `COMMENT_SMASH_RUNS` |

Both are test code. Without the change, the replay test stops on a new match when names or Korean are on, because it takes squads from a fixed list of recordings.

## Measurements

| Figure | Source |
|---|---|
| Request time and wait, missed audio | Logs of the live session |
| Name check and translation time, and their failures | Logs of the live session |
| Stop | Logs: from `finishing` to `stopped` |
| Time to confirm English, and from there to Korean | The replay test on the recording. The logs do not hold these. |
| Captions without Korean | `captions.yaml` of the recording |
| App memory | `ps`, once a minute |
| oMLX memory | The Status screen at four fixed moments, and the highest value from the replay test |
| Highlightly and Guardian requests, lineup time | Logs: `match info request` |
| Score delay against the video | The owner notes both times for each goal |

- Compare the first and last 15 minutes of match 2 for request time and app memory. Slow growth may not show in the earlier replays, which last 20 minutes at most.
- Where the live session and the replay both give a figure, the live one counts. A replay has no real capture.
- The replay includes half time and takes as long as the recording.

## Evidence

| What | Where |
|---|---|
| Figures, notes and faults | Results in the [overview](milestone-64-match-trial-overview.md#results) |
| Results of a check that belongs to another milestone | That milestone's overview |
| Copied logs, memory samples and the saved replay | `build/p1-m64/`, which git ignores |
| The recordings | `data/recordings/`, which git ignores |

Never commit match audio, captions, translations or Guardian posts. A note about a wrong caption quotes only the few words needed.

Logs are deleted after about a day, so copy them as soon as a match ends.

## Faults

| Kind | Examples | What happens |
|---|---|---|
| Blocks the trial | A crash, captions that stop, lost audio, changed playback, a failed check from an earlier milestone, or data sent where it must not go | Fix it, add a test, run `make check`, and repeat the check that failed |
| Does not block | A wrong name or translation, or something that looks untidy | List it for the release decision |

- During a match, change nothing. Note the time and carry on. If captions stop, Stop and Start once.
- A fix in audio or captions after match 2 means that match 2 no longer covers the released code. The owner then decides on a third match.
- A fix that needs a new dependency or changes a decision in `AGENTS.md` waits for the owner.

## Decisions

These are Claude's proposals until the owner approves the plan.

| Question | Decision |
|---|---|
| Why two matches? | Match 1 needs attention on Info and Live text. Match 2 measures a long session with every feature on, after the faults of match 1 are fixed. |
| Why different days? | Highlightly's free plan covers [about one match a day](../product-spec.md#match-info). |
| Which build? | The release build, from a clean commit. Its hash is recorded with the results. |
| Why no script in the repository? | The commands are short and run twice. They are in the [execution plan](milestone-64-match-trial-execution-plan.md#commands). |

## Risks

- The chosen match can be postponed, or have no Guardian blog. Have a second match the same day in mind, and decide before turning Match info on.
- Each relaunch and **Refresh** uses Highlightly requests. On a match day, do not follow another match first.
- The app is started from a terminal, so macOS may give the audio permission to the terminal. Write down which app the permission page lists.
- At about 115 MB an hour, a match recording is small beside the free disk space. The Mac must not sleep during a match.
- Hy-MT3 missed its limit for serious mistakes, and its [fix was not reviewed again](milestone-46-korean-translation-overview.md#second-review). The trial notes what the owner sees, but gives no new share.
