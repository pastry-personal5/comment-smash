# P1-M64 Execution plan

Status: Planned

The steps of the match trial in order, with who does each one and what must be seen. Scope and limits are in the [overview](milestone-64-match-trial-overview.md), and the reasons are in the [architecture](milestone-64-match-trial-architecture.md).

**Owner** marks a step that needs the owner. Claude does the others. Record a result beside each step as Passed, Failed or Skipped, with the date. Do the parts in order, except where a part says otherwise.

## Part 1: Prepare

- [ ] 1.1 **Owner:** approve the plan, answer the [open questions](milestone-64-match-trial-overview.md#open-questions) and review P1-M51.
- [ ] 1.2 Set P1-M64 to Active in its three docs and the [phase plan](phase-1.md).
- [ ] 1.3 Make the replay test read an app recording. Check it on a short recording made with `--replay`, with names and Korean on.
- [ ] 1.4 Run `make check`, commit, and build with `make rel-build-mac`. Record the commit hash.
- [ ] 1.5 Check that oMLX answers and offers the transcription, name checking and translation models, and that at least 5 GB of disk space is free.

## Part 2: Checks without a match

Start the app with `make rel-run-mac`. Keep **Match info** off. The owner acts, and Claude reads the logs.

**Microphone** (P1-M37)

- [ ] 2.1 **Owner:** choose **Microphone**, turn **Record** on, press Start and play English commentary aloud. Captions appear.
- [ ] 2.2 **Owner:** press Stop, then Start. New captions appear, and the earlier ones are gone.
- [ ] 2.3 **Owner:** during a session, change the input device. In another session, unplug the one in use. Each time captions go on, or the message bar gives a reason and Start works again.
- [ ] 2.4 **Owner:** refuse the microphone in System Settings, reopen the app and press Start. The message says what to allow, and **Open System Settings** opens the Microphone page. Allow it again.
- [ ] 2.5 **Owner:** do the same for System audio. macOS may give silence instead of an error. Record which one happens.

**Recording** (P1-M51)

- [ ] 2.6 **Owner:** record two minutes of System audio. The TV or speakers sound the same as without the app.
- [ ] 2.7 **Owner:** play this recording and the one from 2.1 in **Recordings**. A click on a row jumps to the right words.

**Settings** (P1-M40)

- [ ] 2.8 **Owner:** run oMLX with another port and key, type them and press **Save and test**. Start works without reopening the app, and both are still used after a relaunch. Put the old values back.
- [ ] 2.9 **Owner:** stop oMLX and press **Check again**, then start it and press it again. The state is right both times.
- [ ] 2.10 **Owner:** press **Show in Finder**. The log folder opens.

**Window** (P1-M48)

- [ ] 2.11 **Owner:** try every shortcut listed in Settings → Keyboard Shortcuts: in the main window, in a floating window, with Korean input on, and with the cursor in a Settings field.
- [ ] 2.12 **Owner:** at 1200 × 700, click each toolbar button. Each acts once.
- [ ] 2.13 **Owner:** save other work. During a session, try ⌘Q, Quit in the Dock and logging out. Each asks first, and **Cancel** keeps the session running.
- [ ] 2.14 **Owner:** turn Reduce Motion on and off in macOS while the app runs. The next scroll follows it.
- [ ] 2.15 **Owner:** say whether scrolling looks smooth and does not disturb reading.

**Finish**

- [ ] 2.16 Fix the [faults that block the trial](milestone-64-match-trial-architecture.md#faults), and repeat their checks.
- [ ] 2.17 Record the results in P1-M37, P1-M40 and P1-M48.
- [ ] 2.18 **Owner:** review P1-M40. Claude then closes P1-M37 and P1-M40.

Match 1 does not depend on most of these. If a suitable match comes first, do 2.6 and 2.7, then Part 3, and the rest before Part 4.

## Part 3: Match 1

Choose a Premier League match on a day with several, which the Guardian is likely to cover with a live blog.

- [ ] 3.1 Compare the app's match list with the day's published fixtures: matches, kickoff times and competitions. (P1-M41)
- [ ] 3.2 **Owner:** an hour before kickoff, choose the match and System audio. Turn on name checking, **After correction**, Match info and **Record**, and set the Info delay. Press Start when the commentary begins.
- [ ] 3.3 Start the [memory samples](#commands).
- [ ] 3.4 Record how many minutes before kickoff each lineup appeared. (P1-M42)
- [ ] 3.5 **Owner:** for each goal, note when the video and when Info shows it. Say whether Info ever gave a goal away.
- [ ] 3.6 **Owner:** open the Guardian article in the browser. At three moments, compare the newest five posts with Live text, allowing for the Info delay. (P1-M43)
- [ ] 3.7 **Owner:** press Stop after full time. Info shows the final score, and Claude checks in the logs that requests stop.
- [ ] 3.8 Copy the logs at once. Record the requests used, problems, request times and memory.
- [ ] 3.9 Record the results in P1-M41, P1-M42 and P1-M43.
- [ ] 3.10 **Owner:** review those three. Claude then closes them.
- [ ] 3.11 Fix the faults that block the trial, and repeat their checks. Run `make check`, commit, build again and record the new hash.

## Part 4: Match 2

On another day, with the build from 3.11. Nobody changes a setting during the match.

- [ ] 4.1 **Owner:** use the settings of 3.2, with the normal screen and TV or home theatre. Press Start before kickoff, and leave the session running through half time.
- [ ] 4.2 Start the memory samples.
- [ ] 4.3 **Owner:** note the oMLX memory on the Status screen at kickoff, half time, 75 minutes and full time.
- [ ] 4.4 **Owner:** follow the match by reading. Write down the time of anything that disturbs: late, missing or wrong captions, wrong names, wrong Korean, or a fault in the window.
- [ ] 4.5 **Owner:** after full time, press Stop while someone is speaking.
- [ ] 4.6 Copy the logs at once. Record the live figures, and compare the first and last 15 minutes.
- [ ] 4.7 Run the replay test on the recording, and record the delays. Use oMLX for nothing else meanwhile.
- [ ] 4.8 Write the result for each limit in the overview. Look up the moments from 4.4 in the recording and the logs, and add a cause where one is found.
- [ ] 4.9 Fix the faults that block the trial, and repeat their checks.
- [ ] 4.10 **Owner:** if a fix changed audio or captions, decide on a third match.

## Part 5: Decide and close

- [ ] 5.1 Write a short summary for the owner: the limits, the figures, the faults left, and the known gaps of P1-M39 and P1-M46.
- [ ] 5.2 **Owner:** decide whether v1.0.0 is ready. Claude records it in the [changelog](changelog.md).
- [ ] 5.3 If yes, do what the owner agreed in the [open questions](milestone-64-match-trial-overview.md#open-questions), and run `make check` on the released code. If no, list what is missing, and keep P1-M64 Active.
- [ ] 5.4 After a yes, check the [exit criteria](phase-1.md#exit-criteria). Then set P1-M64 and Phase 1 to Done, also in the [roadmap](../roadmap.md).

## Commands

Run these at the repository root. Change `match-1` to `match-2` for the second match.

Memory of the app in KB, once a minute until ⌃C:

```sh
mkdir -p build/p1-m64/match-1
while sleep 60; do echo "$(date +%T) $(ps -o rss= -p "$(pgrep -x comment-smash)")"; done | tee -a build/p1-m64/match-1/memory.txt
```

Copy the logs right after the match:

```sh
cp ~/Library/Logs/Comment\ Smash/*.jsonl build/p1-m64/match-1/
```

Count, median, p95 and longest time in ms. The logs cover a day, so set the start and end of the session in UTC. Change `.duration_ms` to `.behind_ms` for the wait, or the message to `name check` or `translation`:

```sh
cat build/p1-m64/match-1/*.jsonl | jq -rs --arg from 2027-01-02T15:00 --arg to 2027-01-02T17:00 '
  map(select(.message == "recognition request" and .timestamp >= $from and .timestamp < $to) | .duration_ms)
  | sort | [length, .[length / 2 | floor], .[length * 0.95 | floor], .[-1]] | @tsv'
```

Missed audio, and the requests to Highlightly and the Guardian:

```sh
cat build/p1-m64/match-1/*.jsonl | jq -c 'select(.message == "audio missed")'
cat build/p1-m64/match-1/*.jsonl | jq -r 'select(.message == "match info request") | [.timestamp, .source, .kind, .requests_left, .result] | @tsv'
```

Replay a recording and score it, after step 1.3:

```sh
COMMENT_SMASH_WAV=data/recordings/<folder>/audio.wav COMMENT_SMASH_NAMES=working \
  COMMENT_SMASH_KOREAN=after-correction COMMENT_SMASH_SAVE=build/p1-m64/match-2 \
  cargo test --release -- --ignored --nocapture qualify::replay
COMMENT_SMASH_RUNS=build/p1-m64/match-2 cargo test -- --ignored --nocapture qualify::translation::score
```
