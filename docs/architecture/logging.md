# Traces and logs

Status: Active

Comment Smash writes structured traces and logs to local files so a problem can be diagnosed after a match. Files rotate automatically and are deleted after one day.

[Software architecture](../software-architecture.md)

## Components

| Component | Responsibility |
|---|---|
| Instrumentation (every layer except `domain`) | Emit spans and events. `domain` returns values that its caller can record. |
| Log writer (`adapters`) | Receive records through a bounded queue and write them on its own thread. |
| Log cleanup (`adapters`) | Delete expired files. |

`main` starts logging before other components and flushes it last on quit. Nothing leaves the Mac, and there is no telemetry exporter.

## Traces

A trace follows one piece of work through spans that share IDs. Traces and logs use the same files, so one search by session ID shows both.

| Span | Fields |
|---|---|
| Session | Session ID, audio source, model, name checking, translation mode, outcome |
| Recognition request | Session ID, request sequence, sample interval, scheduled-to-sent time, duration, result category |
| Name check | Session ID, caption span ID, revision, duration, result category |
| Translation | Session ID, caption span ID, mode, revision, duration, result category |
| Match info request | Source, club IDs, request kind, duration, requests left, result category |
| Lineup applied | Session ID if any, roster revision, matched and unmatched player counts |
| Roster load | Club IDs, origin (store, Wikipedia or match sheet), duration, result category |

## Logs

| Level | Use |
|---|---|
| Error | A session or requested action failed. |
| Warn | Work was lost or degraded, such as a gap, a suppressed response or an old roster in use. |
| Info | Launch, quit, settings in effect, session state changes and completed spans. The default level. |
| Debug | Per-window scheduling detail. Off unless enabled in the local configuration. |

Write one JSON object per line with a UTC timestamp, level, component, message and fields. Never log per audio frame.

Never record audio, caption or translation text, prompts, model replies, player or manager names, page content, match events, scores, statistics, live posts, request addresses, credentials, request headers or full file paths. Log a category, count, ID or duration instead. Records from other libraries are left out. Do not pass library errors through unchecked, because they can contain these values.

## Rotation and retention

- Start a new file every hour, named with its UTC hour, in `~/Library/Logs/Comment Smash/`.
- At launch and once an hour, delete log files last written more than 24 hours ago. Match only the app's own file name pattern, and never follow links.
- While the app runs, each record is kept for at least 24 hours and removed within about 26. If the app is closed, expired files are removed at the next launch.

Hourly files keep retention close to one day. With daily files, the oldest records could last almost two days.

## Failure behavior

Logging must not affect captions. When the queue is full, drop new records and count them, then report the count when the session ends and at quit. If the directory cannot be written, continue without log files and report the problem once to standard error.

## Libraries

Use `tracing`, `tracing-subscriber` and `tracing-appender`. They supply spans, JSON output, hourly files and a non-blocking writer that drops and counts records when full. `tracing-appender` 0.2.6 can limit files only by count, so the age-based cleanup is a small function of our own. The owner approved these dependencies on 2026-12-31.
