# P1-M47 Architecture

Status: Planned

How the two paths are compared before any app code is written.

[Milestone overview](milestone-47-voxtral-decision-overview.md)

## Modules

New file names are proposals.

| File | Change |
|---|---|
| `src/qualify.rs` | The paced comparison, run only on request |
| `data/` | Word times for the sample, with the prompt and model used |
| `src/adapters/voxtral.rs` | Only if it passes: a second implementation of the recognizer port |
| `src/main.rs` | Only if it passes: choosing the recognizer from the saved model |

## Decisions

| Question | Decision |
|---|---|
| Who marks the word times? | ChatGPT Astra, run by the owner. Claude writes the prompts and shows them when this milestone begins. |
| How far can those times be trusted? | They are estimates. A few are checked by ear, and differences between the paths smaller than the errors found count as no difference. |
| Which library opens the WebSocket? | `tokio-tungstenite`, as a development dependency for the test. It joins the app only if Voxtral passes. Confirm its license first. |
| What does Voxtral compete with? | The Cohere window chosen in P1-M39, at the same measuring point. |
| When does Voxtral pass? | When more correct words are confirmed in time, accuracy and names stay within the limits, and it lasts a full match and finishes cleanly on Stop. |

## Order of work

1. Choose the sample, and show the owner the prompts.
2. Check the times by ear.
3. Agree the limits.
4. Build the test client and run the comparison.
5. Record the decision. Build the adapter only if it passes.

## Risks and open points

- Sending commentary audio to ChatGPT leaves the Mac. The [privacy rules](../product-spec.md#privacy-and-data) cover the app, not this one-off test, but the owner decides which recording is sent.
- Voxtral adds text without revising it, so its first text is also its final text. Compare it with Cohere's confirmed words, not provisional ones.
- A tie means staying with Cohere, which is already built.
