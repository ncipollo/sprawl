# Architecture

The code is broken down into four layers:

## cli

A thin clap router; `cli::router::run` is the entry point `main` calls. No domain logic lives here — it dispatches to `ui::app::run` for the gui (the default, argument-less invocation) and to the `feature::info` pages for `sprawl info`. `sprawl debug <script>` runs one script headlessly through `feature::debug` (which reuses `feature::script::run_file`) and prints the returned section as JSON; it never touches the section cache or `~/.sprawl/output`.

## ui

The view layer, built with gpui. `app::run` creates the `Application` and opens the root window. Each view gets its own file and implements `Render`. No domain logic lives here — views call through to the feature layer.

## network

Transport for headless mode (`sprawl serve`). `network::server` is an axum router whose handlers are thin: they call `feature::server::service::SectionService` on a blocking thread and map the result to a status code. Endpoints: `GET /sections`, `GET /sections/{id}`, `POST /sections/{id}/refresh`. A section id is its script's file stem; rendered output lives in `~/.sprawl/output/<id>.json`.

Also the client: `network::client::RemoteSource` implements `feature::section::source::SectionSource`, so `sprawl --connect <URL>` swaps where the ui gets content without the ui knowing. Local mode (`LocalSource`) is the default and unchanged. Remote sections are keyed by `SectionKey::Remote(id)`; selecting one forces a server refresh first.

## feature

Where all domain logic lives. The ui layer calls through to feature. Contains no gpui types.

## The config-script pipeline

Sections are defined by user JavaScript files in `~/.sprawl/default` (scaffolded with examples on first run). `feature::config` locates and lists them; `feature::script` evaluates one in a sandboxed boa engine whose only injected capability is a `shell` function, and deserializes the script's completion value into the section schema; `feature::section`'s store caches results per script with a stale-while-revalidate policy; and `ui::section_pane` renders the cached items and drives refreshes.
