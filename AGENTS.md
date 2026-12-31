# Repository Guidelines

## Project Structure & Module Organization
This repository is a Rust 2024 crate with one executable and a small library core.

- `src/bin/sjmb_slack.rs`: binary entrypoint (`main`) and CLI startup.
- `src/lib.rs`: module exports.
- `src/config.rs`: CLI flags, config path expansion, tracing setup, rustls provider setup, and runtime initialization.
- `src/slackbot.rs`: configuration and its validation, sender/channel name lookup and caches, message queue worker, and URL harvesting flow.
- `src/slackbot/socket_mode.rs`: Socket Mode backend (`socket-mode` feature).
- `src/slackbot/user_session.rs` and `src/slackbot/user_session/`: user-session backend (`user-session` feature): websocket transport, read-only API client, recovery state, and history recovery.
- `src/harvest.rs`: URL extraction, validation and limits, and message timestamps.
- `src/url_filter.rs`: URL blacklists, DNS resolution, and the public-address policy.
- `src/limits.rs`: expiring caches, discard counters, and log text bounds.
- `src/db_util.rs`: lazy PostgreSQL pool and time-limited URL inserts, without retries.
- `config/sjmb_slack.json` and `config/sjmb_slack.user-session.json`: example runtime configs for the two backends.
- `config/sjmb_slack.manifest.yaml`: Slack app manifest for scopes and event subscriptions.
- `build.rs`: injects build metadata (git commit/branch, compiler info) and fails the build if metadata emission fails.
- `install.sh`: copies release binary to `$HOME/sjmb_slack/bin`.
- `README.md`: user documentation. `CHANGELOG.md`: release history.

## Build, Test, and Development Commands
- `cargo build`: debug build.
- `cargo build --release`: optimized production build.
- `cargo run -- --verbose --bot-config /path/to/config.json`: run locally. The sample configs need real tokens first.
- `cargo check`: fast compile checks during development.
- `cargo fmt --check`: formatting check.
- `cargo clippy --all-targets --all-features`: linting pass.
- `cargo test`: run the tests with both backends, which are the default features.
- `cargo test --no-default-features --features socket-mode` and `cargo test --no-default-features --features user-session`: test the single-backend builds.
- `cargo update`: update compatible dependency versions in `Cargo.lock`.
- `cargo outdated --root-deps-only`: report direct dependencies that can be updated.
- `cargo build --release && ./install.sh`: build and install to local bin directory.

## Coding Style & Naming Conventions
- Use stable Rust toolchain (`rust-toolchain.toml`) and Rust 2024 edition.
- Format with `cargo fmt` before opening a PR.
- Keep `clippy` clean with `cargo clippy --all-targets --all-features`; fix warnings rather than ignoring them unless there is a clear reason.
- Naming: `snake_case` for functions/modules/files, `PascalCase` for structs/enums, `UPPER_SNAKE_CASE` for constants.
- Prefer small, focused modules by concern (`config`, `harvest`, `url_filter`).
- For async database access, keep `sqlx` runtime and TLS features explicit in `Cargo.toml`.

## Testing Guidelines
Unit tests cover all modules, using local fake HTTP/websocket servers instead of Slack. Add tests with each behavior change.

- Unit tests: colocate in the same file via `#[cfg(test)] mod tests`.
- The user-session tests are in `src/slackbot/user_session/tests.rs`. There is no `tests/` directory; use one for cross-module integration tests.
- Prefer deterministic tests (mock Slack payloads and DB boundaries where possible).
- Run `cargo fmt`, `cargo test`, and `cargo clippy --all-targets --all-features` before submitting. Test the single-backend builds too after touching `src/slackbot*` or features.
- After direct dependency bumps, run `cargo check`, `cargo test`, and `cargo clippy --all-targets --all-features`.

## Documentation
Keep `README.md` in step with the code: features, configuration fields, CLI flags, limits, database schema, and project layout. Update its table of contents when headings change.

## Changelog & Releases
Keep `CHANGELOG.md` up to date in the same commit as the change it describes.

- Add changes that users notice under `## [Unreleased]`: CLI flags, configuration fields, defaults, stored data and database requirements, limits, logging, Slack scopes and session behavior, recovery state, the public library API, build features and requirements, licensing, and security fixes. Group them under `### Added`, `### Changed`, `### Deprecated`, `### Removed`, `### Fixed`, or `### Security`.
- Describe the effect on the user, not the implementation. Say so if an upgrade needs action, such as new Slack scopes or a database change. Skip refactoring, tests, and routine `cargo update` commits unless users notice the result.
- For a release, bump `version` in `Cargo.toml`, run `cargo build` to refresh `Cargo.lock`, and move the Unreleased entries under a new `## [x.y.z] - YYYY-MM-DD` heading. Leave an empty `## [Unreleased]` section at the top and update the links at the end of the file.

## Commit & Pull Request Guidelines
- Commit messages in history are short and imperative (example: `cargo update`).
- Keep subjects concise and action-oriented (example: `fix url insert retry logging`).
- Separate dependency-only updates from functional changes when possible.
- PRs should include what changed and why, modules touched, test/lint commands run, and any config or database impact.

## Security & Configuration Tips
- Never commit real Slack tokens, session cookies, or production DB credentials.
- Keep local secrets in your runtime config (for example `$HOME/sjmb_slack/config/sjmb_slack.json`), including Slack tokens and session cookies.
- The `url` table must exist before deploying. There are no migrations here: the `urlharvest-rs` migrations create it and its change-notification trigger, and `README.md` has the plain schema.
