<p align="center">
  <a href="./README.md"><img src="https://mailwoman.post/img/badges/lang-en-active.svg" alt="English"></a>
  <a href="./README.de.md"><img src="https://mailwoman.post/img/badges/lang-de-inactive.svg" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://mailwoman.post/img/badges/lang-es-inactive.svg" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://mailwoman.post/img/badges/lang-fr-inactive.svg" alt="Français"></a>
  <a href="./README.it.md"><img src="https://mailwoman.post/img/badges/lang-it-inactive.svg" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://mailwoman.post/img/badges/lang-pt-BR-inactive.svg" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://mailwoman.post/img/badges/lang-ar-inactive.svg" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hans-inactive.svg" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hant-inactive.svg" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://mailwoman.post/img/badges/lang-ja-inactive.svg" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://mailwoman.post/img/badges/lang-ko-inactive.svg" alt="한국어"></a>
</p>

# Mailwoman Rust Starter

[`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) starter template for Rust applications using [Mailwoman](https://mailwoman.post) — the offline address intelligence platform — via [`mailwoman-client`](https://crates.io/crates/mailwoman-client) and the [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman) container image.

## Create a project

```sh
cargo install cargo-generate
cargo generate gh:mailwoman/rust-starter
```

Pass `--name my-app --silent` to accept all defaults non-interactively:

```sh
cargo generate gh:mailwoman/rust-starter --name my-app --silent
```

## Prerequisites

- Rust 1.82 or newer (`mailwoman-client` uses `progenitor` and `reqwest` with `rustls`; `aws-lc-rs` requires a C compiler and `cmake` on the build host)
- Docker or Podman (only required when calling the local Mailwoman HTTP + OGC server)

## Quick start (zero local server setup)

Run the generated binary immediately to query Mailwoman's hosted Photon trial endpoint:

```sh
cargo run
```

`src/main.rs` constructs all four typed async clients exposed by `mailwoman-client`:

- `mailwoman_client::photon_hosted()` (`https://photon.sister.software`)
- `mailwoman_client::mailwoman_local()` (`http://127.0.0.1:9895`, or `MAILWOMAN_BASE_URL` when set)
- `mailwoman_client::nominatim_local()` (`http://127.0.0.1:8080`)
- `mailwoman_client::libpostal_local()` (`http://127.0.0.1:8081`)

## Run the local Mailwoman server

Copy `.env.example` to `.env` if you want to customize the port, data directory, or `MAILWOMAN_DATA_POLICY`:

```sh
cp .env.example .env
mkdir -p mailwoman-data
docker compose up -d
```

Without geographic data in `./mailwoman-data`, the server boots in parse-only mode: `/parse` succeeds and `/geocode` and `/batch` return HTTP `503`.

To enable local geocoding, pull the places gazetteer (and any national address-point bundles you need) into `./mailwoman-data`, then restart the container:

```sh
npx mailwoman data pull places --data-root ./mailwoman-data
npx mailwoman data pull us --only dc --data-root ./mailwoman-data
docker compose restart mailwoman
```

Wait until `/health` returns HTTP `200`, then re-run `cargo run`. Set `MAILWOMAN_CHECK_DROPINS=1` when running the optional Nominatim or libpostal drop-in servers locally.

## Platform and license notes

- `docker-compose.yml` sets `platform: linux/amd64` because `ghcr.io/sister-software/mailwoman` ships `linux/amd64` binaries.
- `docker-compose.yml` mounts `./mailwoman-data` read-only (`:ro`). Published Mailwoman SQLite bundles use rollback journals and open read-only cleanly.
- This template and generated starter boilerplate are licensed under the MIT License (see [LICENSE](./LICENSE)). The `mailwoman-client` Rust HTTP crate is licensed under `Apache-2.0`, while the Mailwoman server container image (`ghcr.io/sister-software/mailwoman`) remains dual-licensed under `AGPL-3.0-only OR LicenseRef-Commercial` (see [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)).
