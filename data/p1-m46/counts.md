| Rows | Model | Count | Listed names spelled as listed | Rows with digits that kept them | Failed a check |
|---|---|---:|---:|---:|---|
| caption | Hy-MT3 | 88 | 19 of 19 | 4 of 5 | 1 WrongName |
| caption | Qwen4 | 88 | 19 of 19 | 4 of 5 | 2 (Suppressed), 3 Foreign, 2 WrongName |
| corrected | Hy-MT3 | 22 | 15 of 15 | 0 of 0 | 0 |
| original | Hy-MT3 | 22 | 2 of 2 | 0 of 0 | 1 WrongName |
| short caption | Hy-MT3 | 16 | 1 of 1 | 0 of 0 | 0 |
| short caption | Qwen4 | 16 | 1 of 1 | 0 of 0 | 1 Foreign |

- caption 2 Qwen4: Foreign.
- caption 3 Hy-MT3: WrongName.
- caption 3 Qwen4: WrongName.
- caption 9 Qwen4: (Suppressed).
- caption 10 Hy-MT3: Numbers differ.
- caption 10 Qwen4: Numbers differ.
- caption 21 Qwen4: WrongName.
- caption 38 Qwen4: Foreign.
- caption 41 Qwen4: Foreign.
- caption 89 Qwen4: (Suppressed).
- caption 104 Qwen4: Foreign.
- original 3 Hy-MT3: WrongName.

The captions above are numbered from 0 in the replay. The table and this list used the first version of the wrong-name check.

## Claude's reading of Hy-MT3

This is provisional and does not replace the owner's review. Claude read the 104 captions of the first part. A serious mistake is a wrong player, club or score, or a meaning turned around. Rows are those of `review.csv`.

- 6 of 104 were serious. Rows 14 and 38 announce a goal that was not said, 70 makes a cross a goal, 71 turns a clearance into a chance to score, 23 invents how many goals were needed, and 104 gives a wrong final score from a caption that was cut off.
- 4 more could be judged either way: 13, 51, 66 and 90. With them it would be 10 of 104, just under the limit of 10%.
- One of the 10, row 13, has three words or fewer. There are 16 such captions. Most mistakes come from cut-off or misheard English, or from football phrases such as “swings it in”, which became a header or a shot.
- 27 mentions were of players in the squads. The 20 with a Korean spelling all used it. Of the 7 without one, Crooks and Slater were spelled one way, and Egan two ways: “에건” and “이건”.
- The one reply that failed a check, in row 4, was right. The English misspells McBurnie as “McBurney”, so the check took the correct Korean name for a player who was not named. The check was changed after this.
- “Numbers differ” for row 11 is no mistake. The English says “eight” and the Korean says 8.
