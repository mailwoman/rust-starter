<p align="center">
  <a href="./README.md"><img src="https://img.shields.io/badge/lang-English-1d40bc?style=flat-square" alt="English"></a>
  <a href="./README.de.md"><img src="https://img.shields.io/badge/lang-Deutsch-334155?style=flat-square" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://img.shields.io/badge/lang-Espa%C3%B1ol-334155?style=flat-square" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://img.shields.io/badge/lang-Fran%C3%A7ais-334155?style=flat-square" alt="Français"></a>
  <a href="./README.it.md"><img src="https://img.shields.io/badge/lang-Italiano-334155?style=flat-square" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://img.shields.io/badge/lang-Portugu%C3%AAs%20(BR)-334155?style=flat-square" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://img.shields.io/badge/lang-%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-334155?style=flat-square" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://img.shields.io/badge/lang-%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://img.shields.io/badge/lang-%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://img.shields.io/badge/lang-%E6%97%A5%E6%9C%AC%E8%AA%9E-334155?style=flat-square" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://img.shields.io/badge/lang-%ED%95%9C%EA%B5%AD%EC%96%B4-334155?style=flat-square" alt="한국어"></a>
</p>

# Mailwoman Rust Starter

[`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) starter template for Rust applications using [`mailwoman-client`](https://crates.io/crates/mailwoman-client) and the [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman) container image.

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
- This template and generated starter boilerplate are licensed under the MIT License (see [LICENSE](./LICENSE)). The Mailwoman server container image (`ghcr.io/sister-software/mailwoman`) and the `mailwoman-client` crate are licensed separately under `AGPL-3.0-only OR LicenseRef-Commercial` (see [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)).
