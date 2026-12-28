<p align="center">
  <a href="./README.md"><img src="https://mailwoman.post/img/badges/lang-en-inactive.svg" alt="English"></a>
  <a href="./README.de.md"><img src="https://mailwoman.post/img/badges/lang-de-active.svg" alt="Deutsch"></a>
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

# Mailwoman Rust-Starter

[`cargo-generate`](https://cargo-generate.github.io/cargo-generate/)-Starter-Vorlage für Rust-Anwendungen mit [Mailwoman](https://mailwoman.post) – der Offline-Plattform für Adressintelligenz – über [`mailwoman-client`](https://crates.io/crates/mailwoman-client) und das Container-Image [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman).

## Projekt erstellen

```sh
cargo install cargo-generate
cargo generate gh:mailwoman/rust-starter
```

Übergeben Sie `--name my-app --silent`, um alle Standardwerte nicht-interaktiv zu übernehmen:

```sh
cargo generate gh:mailwoman/rust-starter --name my-app --silent
```

## Voraussetzungen

- Rust 1.82 oder neuer (`mailwoman-client` verwendet `progenitor` und `reqwest` mit `rustls`; `aws-lc-rs` benötigt einen C-Compiler und `cmake` auf dem Build-Host)
- Docker oder Podman (nur erforderlich, wenn der lokale Mailwoman-HTTP- + OGC-Server angesprochen wird)

## Schnellstart (ohne lokalen Server einzurichten)

Führen Sie die erzeugte Binärdatei direkt aus, um den gehosteten Photon-Testendpunkt von Mailwoman abzufragen:

```sh
cargo run
```

`src/main.rs` erstellt alle vier typisierten asynchronen Clients, die `mailwoman-client` bereitstellt:

- `mailwoman_client::photon_hosted()` (`https://photon.sister.software`)
- `mailwoman_client::mailwoman_local()` (`http://127.0.0.1:9895` oder `MAILWOMAN_BASE_URL`, falls gesetzt)
- `mailwoman_client::nominatim_local()` (`http://127.0.0.1:8080`)
- `mailwoman_client::libpostal_local()` (`http://127.0.0.1:8081`)

## Lokalen Mailwoman-Server starten

Kopieren Sie `.env.example` nach `.env`, wenn Sie den Port, das Datenverzeichnis oder `MAILWOMAN_DATA_POLICY` anpassen möchten:

```sh
cp .env.example .env
mkdir -p mailwoman-data
docker compose up -d
```

Ohne Geodaten in `./mailwoman-data` startet der Server im reinen Parse-Modus: `/parse` ist erfolgreich, während `/geocode` und `/batch` HTTP `503` zurückgeben.

Um lokales Geocoding zu aktivieren, laden Sie den Orts-Gazetteer (und bei Bedarf nationale Adresspunkt-Pakete) in `./mailwoman-data` herunter und starten Sie den Container neu:

```sh
npx mailwoman data pull places --data-root ./mailwoman-data
npx mailwoman data pull us --only dc --data-root ./mailwoman-data
docker compose restart mailwoman
```

Warten Sie, bis `/health` HTTP `200` zurückgibt, und führen Sie danach erneut `cargo run` aus. Setzen Sie `MAILWOMAN_CHECK_DROPINS=1`, wenn Sie zusätzlich die optionalen lokalen Nominatim- oder libpostal-Drop-in-Server betreiben.

## Plattform- und Lizenzhinweise

- `docker-compose.yml` setzt `platform: linux/amd64`, da `ghcr.io/sister-software/mailwoman` Binärdateien für `linux/amd64` ausliefert.
- `docker-compose.yml` bindet `./mailwoman-data` schreibgeschützt (`:ro`) ein. Veröffentlichte Mailwoman-SQLite-Pakete verwenden Rollback-Journale und lassen sich sauber schreibgeschützt öffnen.
- Diese Vorlage und der daraus erzeugte Starter-Boilerplate stehen unter der MIT License (siehe [LICENSE](./LICENSE)). Das HTTP-Client-Crate `mailwoman-client` steht unter `Apache-2.0`, während das Mailwoman-Server-Container-Image (`ghcr.io/sister-software/mailwoman`) doppelt unter `AGPL-3.0-only OR LicenseRef-Commercial` lizenziert bleibt (siehe [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)).
