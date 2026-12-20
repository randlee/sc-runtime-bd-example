set windows-shell := ["cmd.exe", "/c"]

python := if os_family() == "windows" { "python" } else { "python3" }

# sc-lint managed recipes: default, setup, lint, test, upgrade.
# Consumer-owned recipes (repeat-init currently conflicts; sc-runtime#117):
# build-cli, build-daemon.

default: lint

setup:
    just tbls-install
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


# Install the pinned tbls release, checking the archive before extraction.
tbls-install:
    python3 tools/tbls-install.py

# Bless and check snapshots through the same migrated-store tests.
schema-bless: (_schema-run "bless")

schema-check: (_schema-run "check")

[private]
_schema-run mode:
    #!/usr/bin/env python3
    import os, subprocess, tomllib
    from pathlib import Path
    engines = [name for name in ("sqlite", "postgres", "mysql") if Path(f"crates/store-{name}/Cargo.toml").is_file()]
    if engines:
        env = os.environ.copy()
        env.setdefault("SC_TBLS", str(Path("tools/bin/tbls").resolve()))
        if not Path(env["SC_TBLS"]).is_file():
            raise SystemExit("TBLS.MISSING: run just tbls-install or set SC_TBLS")
        for engine in engines:
            if engine != "sqlite":
                key = f"{engine.upper()}_DATABASE_URL"
                if not env.get(key):
                    raise SystemExit(f"SCHEMA.DATABASE_URL_MISSING: {key}")
                env[f"REQUIRE_{engine.upper()}"] = "1"
        env["SC_SCHEMA_MODE"] = "{{mode}}"
        packages = []
        for engine in engines:
            manifest = tomllib.loads(Path(f"crates/store-{engine}/Cargo.toml").read_text())
            packages.extend(["-p", manifest["package"]["name"]])
        subprocess.run(["cargo", "test", *packages, "membership_matches_migrated_schema", "--", "--nocapture", "--test-threads=1"], env=env, check=True)
