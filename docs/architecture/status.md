# Status measurements

Status: Active

The Status screen shows response times, model speed, web request use, oMLX's state and recent problems. This document says where each value comes from and how it is worked out.

[Software architecture](../software-architecture.md) · [Screen design](../ux-gui.md#status) · [Decisions](../phase-1/milestone-24-refine-ux-architecture.md)

## Components

| Component | Responsibility |
|---|---|
| Status rules (`domain`) | Keep timed samples, work out averages and counts, and merge repeated problems. Take the time as an input. |
| Status service (`app`) | Receive measurements and problems, own the samples and the problem list, and publish status snapshots. |
| Model service status (port in `app`) | Read oMLX's readiness, version, loaded models and memory. |
| oMLX status (`adapters`) | Implement the port with `GET /api/status`. |
| Status screen (`ui`) | Render the newest snapshot and word each problem. |

Components that make requests send small measurement values to the status service. `main` connects them, so none of them depends on it. Sending never waits: when the queue is full, the measurement is dropped. A failure in Status never affects captions.

## Sources

| Value | Source |
|---|---|
| Response time | The app's own monotonic clock, from sending a request to its full reply. Time spent waiting inside the app is not included. |
| Tokens and generation time | `completion_tokens` and `generation_duration` in the `usage` part of oMLX's chat reply |
| Transcription speed | Seconds of audio in the request divided by its response time. oMLX's audio reply has no token count or timing. |
| Highlightly use | `x-ratelimit-requests-limit` minus `x-ratelimit-requests-remaining` |
| Guardian use | `X-RateLimit-Limit-Day` minus `X-RateLimit-Remaining-Day` |
| Wikipedia use | The app's own count since launch |
| oMLX | `status`, `version`, `models_loaded`, `model_memory_used` and `model_memory_max` |

- The timing fields are an oMLX extension. If they are absent, Speed shows “–” and response times still work.
- Both match info sources already return the requests left. They also return the limit. The time of the reply travels with it, because a count can be from before the service's daily reset.
- Read oMLX's state when Status or Settings → General opens, every 5 seconds while either is open, and on **Check again**. Read it at no other time. Allow one request at a time with a short deadline. The memory it allows changes while it runs, so never store it.

## Averages

- Keep each completed request as a sample with its finish time. Drop samples older than 15 minutes.
- A response time average is the mean of the replies that finished in that period.
- Tokens per second is the total tokens divided by the total generation time in the period, so short replies do not count too much. Transcription speed divides total audio by total response time in the same way.
- Leave out failed, suppressed and cancelled requests. Include the first request, even if a model was loading.
- Choosing another model for a feature discards that feature's samples. Starting another session does not.

One transcription request a second gives about 900 samples in 15 minutes, so a plain in-memory list is enough.

## Problems

| Count | Adds one for |
|---|---|
| Failed | Each request that failed, timed out, was refused or had its reply suppressed |
| Missed audio | Each capture gap, and each stretch that aged out [without being decoded](recognition-and-omlx.md#rolling-window-scheduling) |
| Not checked | Each caption whose name check could not complete |
| No Korean | Each caption whose translation is unavailable |

- Replacing an unsent recognition window with a newer one is normal and is not a problem, unless audio is missed.
- Work cancelled by Stop or by a new choice of match is not a problem.
- One event can add to two counts, for example a failed translation request that leaves a caption without Korean. It makes one line in the list.
- A problem is a wall-clock time, a source, a typed category, and at most one number such as a duration. `ui` words it. Never carry a library error, reply text or address, following the [log rules](logging.md#logs).
- A problem with the same source and category as the newest line raises that line's count and time, and adds its duration if it has one.
- Keep 200 lines in memory, and drop the oldest first. Write nothing to disk. The [logs](logging.md) already record these events for a day.
- **Clear** empties the list and the count of new problems. It does not change the 15-minute counts or the logs.

## Snapshots

Status snapshots are separate from session and match info snapshots. The service publishes one a second while a Status page is open. Otherwise it publishes only when the number of new problems changes.

## Tests

- Averages with plain values and times: empty periods, samples leaving each period, a change of model, and missing timing fields.
- Problem merging, the limit of 200, Clear, and the count of new problems.
- A replaced window with full coverage adds no problem.
- A full queue, and a stub oMLX that is slow or down, leave captions identical.
- No line in the list contains caption text, a name, a key or an address when an adapter fails with an error that includes them.
