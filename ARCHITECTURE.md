# Architecture

The single-file Sunbird bundle observes incoming local events, filters to the game channel and personal interactions, parses snapshots and incremental results, stores historical statistics locally, and renders a native sheet. Unknown or inconsistent data requires a fresh stats snapshot. Offline projections are hypothetical, not live forecasts.

Future refactoring should preserve the tested baseline and separate parsing, state, storage, and offline modeling. Never commit personal logs or credentials.
