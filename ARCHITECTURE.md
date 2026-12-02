# Architecture

The single-file Sunbird bundle observes incoming local events, filters to the game channel and personal interactions, parses snapshots and incremental results, stores historical statistics locally, and renders a native sheet. Unknown or inconsistent data requires a fresh manual stats snapshot. Offline projections are hypothetical, not live forecasts. No outgoing gameplay actions are implemented. The gateway permission is broader than passive observation; the code does not modify events.

Future refactoring should preserve the tested baseline and separate parsing, state, storage, and offline modeling. Never commit personal logs or credentials.
