set windows-shell := ["cmd.exe", "/c"]

python := if os_family() == "windows" { "python" } else { "python3" }

# sc-lint managed recipes: default, setup, lint, test, upgrade.
# Consumer-owned recipes (repeat-init currently conflicts; sc-runtime#117):
# build-cli, build-daemon.

default: lint

setup:
    {{python}} .sc-lint/bootstrap.py setup --config sc-lint.toml
    just ui-install
    just build-view
    cargo run -p bd-example-daemon --example api_bless -- --if-missing
    just ui-build


lint *profile:
    {{python}} .sc-lint/bootstrap.py lint --config sc-lint.toml {{profile}}

test *layer:
    {{python}} .sc-lint/bootstrap.py test --config sc-lint.toml {{layer}}
    {{python}} scripts/consumer_checks.py observability

upgrade:
    {{python}} .sc-lint/bootstrap.py upgrade --config sc-lint.toml

# Consumer-owned. Setup and upgrade preserve these recipes.
build-cli: build-view
    cargo build -p bd-example-cli --release
    cargo tree -p bd-example-cli -e normal --prefix none
    {{python}} scripts/consumer_checks.py build-cli

build-daemon: build-view
    cargo build -p bd-example-daemon --release
    cargo tree -p bd-example-daemon -e normal --prefix none
    {{python}} scripts/consumer_checks.py build-daemon

# Refresh the configured local issue database from a Beads export.
[positional-arguments]
import file:
    cargo run -p bd-example-daemon --no-default-features --example import_issues -- "$1"

# Regenerate the API snapshots after changing registrations or their schemas.
api-bless: build-view
    cargo run -p bd-example-daemon --example api_bless

api-check: build-view
    cargo test -p bd-example-daemon --test api_snapshots

# ui

ui-install:
    npm --prefix ui install

ui-build:
    just ui-types
    npm --prefix ui run build
    just build-view


ui-types:
    npm --prefix ui run generate:types

serve-web: build-view
    cargo run -p bd-example-daemon


# desktop

desktop-dev: ui-build
    cargo run -p bd-example-desktop

desktop-build: ui-build
    cargo build --release -p bd-example-desktop


# view

build-view:
    npm --prefix ui run build:view


# api


# Verify the example's committed issue data against the pinned Beads schema.
schema-check:
    cargo test -p bd-example-issues --test operations schema_matches_fixture -- --exact
