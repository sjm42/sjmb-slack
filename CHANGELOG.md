# Changelog

Notable changes to `sjmb_slack`, newest first. The layout follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Versions up to 1.7.4 were reconstructed from the git log and the changes
themselves. The repository has no release tags, so each version is dated by the
commit that set it in `Cargo.toml`, and commits made after a version bump are
listed under the next version. The original commit messages are quoted under
each version, except for the routine `cargo update` commits (almost 1200 of
them), which only touch `Cargo.lock`.

## [Unreleased]

## [1.7.7] - 2027-01-01

### Changed

- Updated dependencies, including `jiff` 1.2.

## [1.7.6] - 2026-12-31

### Changed

- The program can be built without git, such as from a source archive. The branch
  and commit are then shown as `unknown` in the `--debug` log. Earlier the build
  failed.
- Replaced the unmaintained date and time library chrono with jiff.
- Library: `chrono::Utc` is no longer re-exported. `jiff::Timestamp` is.

### Fixed

- The commit shown in the `--debug` log is always the one that was built. It could
  be an older one.

## [1.7.5] - 2026-12-31

### Added

- This changelog.
- README: a feature list, a table of contents, requirements, a quick start, the
  database schema, and the `backend`, `dry_run`, `recovery` and `cookie` fields.
- The MIT license text, in `LICENSE-MIT`. `Cargo.toml` already declared the
  project as `MIT OR Apache-2.0`, but only the Apache text was included.

### Changed

- Updated dependencies, including `slack-morphism` 2.36.
- Renamed `LICENSE` to `LICENSE-APACHE`.

### Fixed

- README: the default build has included both backends since 1.7.1, so using the
  user-session backend does not need a separate build.

## [1.7.4] - 2026-12-04

### Changed

- PostgreSQL connections are built with AWS-LC as well, completing the change
  made in 1.7.3.
- Updated dependencies, including `slack-morphism` 2.34.

Commits: "oops" (7904ab9), "tweaks" (59d7728)

## [1.7.3] - 2026-12-04

### Changed

- TLS uses Rustls with AWS-LC instead of ring, which adds support for hybrid
  post-quantum key exchange (`X25519MLKEM768`).
- The reason for not storing a URL is logged at `WARN` instead of `INFO` level.
  It still needs at least `--verbose` to show.

Commits: "tiny tweak" (dbb6b29), "Change cryptolib" (22024d3)

## [1.7.2] - 2026-10-21

### Added

- `url_blacklist`, both global and per workspace: domains, including their
  subdomains, and IP addresses whose URLs are not stored.

### Changed

- **URLs are stored only if their host resolves to public addresses.** URLs
  pointing to private, loopback, link-local and other special addresses are
  skipped, and so are those whose DNS lookup fails or takes over three seconds.
  This applies even without a blacklist.
- Up to 16 instead of 4 URLs are handled in each message.

Commits: "Implement URL blacklisting capability" (6ad6707)

## [1.7.1] - 2026-10-18

### Added

- README: how to get the session token and cookies from Firefox, also for several
  workspaces.

### Changed

- The default build includes the user-session backend. Socket Mode is still used
  unless the configuration sets `"backend": "user-session"`.

Commits: "Update readme" (d1861a2), "Tweaks" (dc8bad5)

## [1.7.0] - 2026-10-18

### Added

- An optional user-session backend (`"backend": "user-session"`), which follows
  the channels you have joined with your own Slack session instead of an app. It
  recovers messages missed during disconnections and restarts. This version needs
  the `user-session` build feature for it.
- `dry_run`, which logs the messages and URLs without storing them.
- Clean shutdown on Ctrl-C (`SIGINT`) and `SIGTERM`: queued messages get up to
  ten seconds to finish.
- Discarded messages and URLs are counted, and reported every 30 seconds.
- Limits: 64 KiB for messages, 2048 bytes and 4 per message for URLs, 1 MiB for
  the configuration file, and three minutes for waiting in the queue.

### Changed

- **Stored URLs are cleaned up**: Slack's link labels are removed, `&amp;`, `&lt;`
  and `&gt;` are decoded, and the URLs are normalized. Anything that is not a
  valid HTTP or HTTPS URL is skipped.
- The stored time is that of the Slack message, not the time of handling it.
- The configuration is checked before contacting Slack. Workspace names and
  socket tokens must be unique, tokens must not be empty, and `url_regex` must
  have a capture group.
- The bot token and the socket token must belong to the same Slack app.
- The bot starts even if the database is down.
- Failed inserts are no longer retried. Each one is limited to eight seconds.
- When the message queue is full, new messages are discarded instead of making
  Slack wait.
- Failed connections and startups are retried with increasing delays, instead of
  exiting.
- `--debug` and `--trace` apply only to the bot's own code. Messages are logged on
  one line, up to 4 KiB.
- Channels whose name is not known are stored as `workspace-CHANNEL_ID` instead
  of `<NONE>`.

### Fixed

- Names are found for private channels, for all channels of large workspaces, and
  for channels created or renamed while the bot is running.
- Events that Slack sends twice are no longer stored twice.

Commits: "Increase robustness, add user-session support" (da639ae)

## [1.6.0] - 2026-07-20

### Changed

- **The `url_changed` table is no longer updated.** Apply the migrations of
  [`urlharvest-rs`](https://github.com/sjm42/urlharvest-rs) before upgrading: they
  add a trigger that sends change notifications instead, and drop the table.
- Library: removed `db_mark_change` and `DbCtx::update_change`.

Commits: "DB migration" (eeb98c0)

## [1.5.7] - 2026-06-12

### Changed

- Updated dependencies, including `sqlx` 0.9.
- Updated the documentation.

Commits: "Docs & deps update" (91ad20e)

## [1.5.6] - 2026-05-12

- Dependency updates only.

Commits: "tunk" (092c6ec)

## [1.5.5] - 2026-05-12

### Changed

- One database connection pool is opened at startup, instead of a new one for
  each URL. The bot does not start if the database is down.
- The URL and the `url_changed` time are stored in one transaction.
- The message queue is limited to 256 messages.
- The program exits with an error if the connection of any workspace stops.
- Shorter log messages for database inserts and Socket Mode errors.
- Library: removed `db_check_url` and `CheckUrl`, and most of the names
  re-exported from other crates.

### Fixed

- Messages with attached files are handled again. They had been ignored since
  1.5.0.
- Channel names are kept separately for each workspace.
- A database error with one URL no longer skips the other URLs of the message.
- A `url_regex` without a capture group no longer crashes the handling of
  messages.

Commits: "Logging tweaks" (2813734), "tunk" (887fc8e), "tunk" (f8e8a5e)

## [1.5.4] - 2026-05-12

- Dependency updates only.

Commits: "cargo update" (3a56679)

## [1.5.3] - 2026-05-11

### Changed

- Messages are logged with the sender's name, instead of all of the sender's data.

Commits: "Tweaks" (c837924)

## [1.5.2] - 2026-05-10

### Changed

- Socket Mode errors are logged with the name of the workspace. Protocol errors,
  which are expected now and then, are logged at `WARN` instead of `ERROR` level.

Commits: "Tweak, deps update" (4d8a20d)

## [1.5.1] - 2026-04-28

### Changed

- If the git or compiler information is not available, the build tells the reason.
- Updated the documentation.

Commits: "Updates..." (eb539da)

## [1.5.0] - 2026-03-24

### Added

- The sender's display name or real name is stored with the URL. It is looked up
  from Slack if needed, which requires the `users:read` scope.
- A Slack app manifest, `config/sjmb_slack.manifest.yaml`, and instructions for
  setting up the app.

### Changed

- Edited, deleted, hidden and other special messages are ignored.
- The sender is included in the logged messages.

Commits: "tunk" (797befa), "tunk" (03d7836), "tunk" (df48ac8), "tunk" (31879e1),
"tunk" (545e130), "tunk" (d13579b), "Refactoring" (a8dc229)

## [1.4.4] - 2026-03-15

### Added

- The first README.
- The sender's name is stored with the URL if the message itself has one. All URLs
  had been stored with the name `N/A`.

Commits: "readme" (115925f), "Tweaks" (87e33f1)

## [1.4.3] - 2026-03-09

### Fixed

- WebSocket connections are built with Rustls and use the system's root
  certificates.

Commits: "Fixes" (51e108f)

## [1.4.2] - 2025-11-20

- Internal cleanup and dependency updates only.

Commits: "tweaks" (ac831f5)

## [1.4.1] - 2025-05-07

- The build script was adapted to a newer `build-data`.

Commits: "Tweaks" (46cd8c9)

## [1.4.0] - 2025-02-21

- Moved to the Rust 2024 edition, which needs Rust 1.85 or newer.

Commits: "Version bump, Rust 2024" (e5dcc91)

## [1.3.2] - 2024-11-28

- Internal cleanup and dependency updates only.

Commits: "tweaks" (5324431)

## [1.3.1] - 2024-11-01

- Fixed: the Rustls crypto provider (ring) is selected at startup, as TLS
  connections need it.

Commits: "Fix TLS" (5e1c737)

## [1.3.0] - 2024-04-16

- Changed: logging uses `tracing` instead of `env_logger`. The log lines look
  different, and include messages from the libraries.
- Changed: the example configuration uses PostgreSQL.
- Library: `OptsCommon::finish` is now `finalize`.

Commits: "config" (3a6b7a7), "Migrate to tracing" (74dca32)

## [1.2.0] - 2024-03-23

- **URLs are stored in PostgreSQL instead of SQLite.** `url_log_db` is a
  connection string such as `postgres:///url` instead of a file name, and
  environment variables in it are no longer expanded.
- Library: removed `DbUrl`.

Commits: "Migrate to postgresql" (3741004)

## [1.1.1] - 2024-03-10

- Updated dependencies, including `slack-morphism` 2.
- Library: removed the timestamp formatting functions of `str_util`.

Commits: "Deps update, refactoring" (98bd256)

## [1.1.0] - 2023-12-04

- Command-line parsing uses `clap` 4 instead of `structopt`. The options are the
  same.

Commits: "Migrate to clap" (1295c60)

## [1.0.9] - 2023-11-11

- Dependency updates only.

Commits: "Deps" (e10f8c8)

## [1.0.8] - 2023-11-04

- TLS uses Rustls instead of OpenSSL.
- Release builds are optimized for speed instead of size.

Commits: "No more openssl" (2f98a7c)

## [1.0.7] - 2023-10-25

- Dependency updates only.

Commits: "Deps" (608f263)

## [1.0.6] - 2023-08-18

- Dependency updates only.

Commits: "Deps" (49c3ea7)

## [1.0.5] - 2023-08-16

- Dependency updates only.

Commits: "Deps" (a1f8a29)

## [1.0.4] - 2023-07-30

- Dependency updates only.

Commits: "Deps" (20781fc)

## [1.0.3] - 2023-07-06

- Dependency updates only, including `sqlx` 0.7.

Commits: "Deps" (e1daf36)

## [1.0.2] - 2023-06-28

- Dependency updates only.

Commits: "Deps" (44e6501)

## [1.0.1] - 2023-06-16

- Dependency updates only.

Commits: "Deps" (c9bd886)

## [1.0.0] - 2023-05-28

- Dependency updates only.

Commits: "Deps, bump version" (e6c6ad7)

## [0.1.5] - 2023-05-06

- Fixed: an error in handling one message, such as a database failure, no longer
  stops the handling of all later messages.

Commits: "Deps, improve error handling" (f8b85e7)

## [0.1.4] - 2023-05-04

- Dependency updates only.

Commits: "Deps" (92df434)

## [0.1.3] - 2023-04-21

- Dependency updates only.

Commits: "Deps" (b85f9ae)

## [0.1.2] - 2023-04-14

- Dependency updates only.

Commits: "Deps" (181c61c)

## [0.1.1] - 2023-03-25

- First working version: connects to one or more workspaces with Socket Mode, logs
  the messages, and stores the URLs matching `url_regex` in an SQLite database.
- `install.sh`, which installs the program to `$HOME/sjmb_slack/bin`.

Commits: "Working somewhat" (80ba2d5), "URL logging works" (db21442),
"install script" (27e62da), "oops" (cdd4f1b), "cargo update" (b5fefbe),
"Deps" (5a9792e)

## [0.1.0] - 2023-03-21

- Project skeleton: command-line options, logging and database functions.

Commits: "Init" (246bfd4)

[Unreleased]: https://github.com/sjm42/sjmb-slack/compare/4334bf6...master
[1.7.7]: https://github.com/sjm42/sjmb-slack/compare/072f014...4334bf6
[1.7.6]: https://github.com/sjm42/sjmb-slack/compare/ae42c77...072f014
[1.7.5]: https://github.com/sjm42/sjmb-slack/compare/59d7728...ae42c77
[1.7.4]: https://github.com/sjm42/sjmb-slack/compare/22024d3...59d7728
[1.7.3]: https://github.com/sjm42/sjmb-slack/compare/6ad6707...22024d3
[1.7.2]: https://github.com/sjm42/sjmb-slack/compare/dc8bad5...6ad6707
[1.7.1]: https://github.com/sjm42/sjmb-slack/compare/da639ae...dc8bad5
[1.7.0]: https://github.com/sjm42/sjmb-slack/compare/eeb98c0...da639ae
[1.6.0]: https://github.com/sjm42/sjmb-slack/compare/91ad20e...eeb98c0
[1.5.7]: https://github.com/sjm42/sjmb-slack/compare/092c6ec...91ad20e
[1.5.6]: https://github.com/sjm42/sjmb-slack/compare/f8e8a5e...092c6ec
[1.5.5]: https://github.com/sjm42/sjmb-slack/compare/3a56679...f8e8a5e
[1.5.4]: https://github.com/sjm42/sjmb-slack/compare/c837924...3a56679
[1.5.3]: https://github.com/sjm42/sjmb-slack/compare/4d8a20d...c837924
[1.5.2]: https://github.com/sjm42/sjmb-slack/compare/eb539da...4d8a20d
[1.5.1]: https://github.com/sjm42/sjmb-slack/compare/a8dc229...eb539da
[1.5.0]: https://github.com/sjm42/sjmb-slack/compare/87e33f1...a8dc229
[1.4.4]: https://github.com/sjm42/sjmb-slack/compare/51e108f...87e33f1
[1.4.3]: https://github.com/sjm42/sjmb-slack/compare/ac831f5...51e108f
[1.4.2]: https://github.com/sjm42/sjmb-slack/compare/46cd8c9...ac831f5
[1.4.1]: https://github.com/sjm42/sjmb-slack/compare/e5dcc91...46cd8c9
[1.4.0]: https://github.com/sjm42/sjmb-slack/compare/5324431...e5dcc91
[1.3.2]: https://github.com/sjm42/sjmb-slack/compare/5e1c737...5324431
[1.3.1]: https://github.com/sjm42/sjmb-slack/compare/74dca32...5e1c737
[1.3.0]: https://github.com/sjm42/sjmb-slack/compare/3741004...74dca32
[1.2.0]: https://github.com/sjm42/sjmb-slack/compare/98bd256...3741004
[1.1.1]: https://github.com/sjm42/sjmb-slack/compare/1295c60...98bd256
[1.1.0]: https://github.com/sjm42/sjmb-slack/compare/e10f8c8...1295c60
[1.0.9]: https://github.com/sjm42/sjmb-slack/compare/2f98a7c...e10f8c8
[1.0.8]: https://github.com/sjm42/sjmb-slack/compare/608f263...2f98a7c
[1.0.7]: https://github.com/sjm42/sjmb-slack/compare/49c3ea7...608f263
[1.0.6]: https://github.com/sjm42/sjmb-slack/compare/a1f8a29...49c3ea7
[1.0.5]: https://github.com/sjm42/sjmb-slack/compare/20781fc...a1f8a29
[1.0.4]: https://github.com/sjm42/sjmb-slack/compare/e1daf36...20781fc
[1.0.3]: https://github.com/sjm42/sjmb-slack/compare/44e6501...e1daf36
[1.0.2]: https://github.com/sjm42/sjmb-slack/compare/c9bd886...44e6501
[1.0.1]: https://github.com/sjm42/sjmb-slack/compare/e6c6ad7...c9bd886
[1.0.0]: https://github.com/sjm42/sjmb-slack/compare/f8b85e7...e6c6ad7
[0.1.5]: https://github.com/sjm42/sjmb-slack/compare/92df434...f8b85e7
[0.1.4]: https://github.com/sjm42/sjmb-slack/compare/b85f9ae...92df434
[0.1.3]: https://github.com/sjm42/sjmb-slack/compare/181c61c...b85f9ae
[0.1.2]: https://github.com/sjm42/sjmb-slack/compare/5a9792e...181c61c
[0.1.1]: https://github.com/sjm42/sjmb-slack/compare/246bfd4...5a9792e
[0.1.0]: https://github.com/sjm42/sjmb-slack/commit/246bfd4
