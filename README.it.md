<p align="center">
  <a href="./README.md"><img src="https://mailwoman.post/img/badges/lang-en-inactive.svg" alt="English"></a>
  <a href="./README.de.md"><img src="https://mailwoman.post/img/badges/lang-de-inactive.svg" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://mailwoman.post/img/badges/lang-es-inactive.svg" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://mailwoman.post/img/badges/lang-fr-inactive.svg" alt="Français"></a>
  <a href="./README.it.md"><img src="https://mailwoman.post/img/badges/lang-it-active.svg" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://mailwoman.post/img/badges/lang-pt-BR-inactive.svg" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://mailwoman.post/img/badges/lang-ar-inactive.svg" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hans-inactive.svg" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hant-inactive.svg" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://mailwoman.post/img/badges/lang-ja-inactive.svg" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://mailwoman.post/img/badges/lang-ko-inactive.svg" alt="한국어"></a>
</p>

# Template iniziale Mailwoman per Rust

Template iniziale [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) per applicazioni Rust che utilizzano [Mailwoman](https://mailwoman.post) — la piattaforma offline di intelligence per gli indirizzi — tramite [`mailwoman-client`](https://crates.io/crates/mailwoman-client) e l'immagine container [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman).

## Creare un progetto

```sh
cargo install cargo-generate
cargo generate gh:mailwoman/rust-starter
```

Passa `--name my-app --silent` per accettare tutti i valori predefiniti in modalità non interattiva:

```sh
cargo generate gh:mailwoman/rust-starter --name my-app --silent
```

## Prerequisiti

- Rust 1.82 o successivo (`mailwoman-client` usa `progenitor` e `reqwest` con `rustls`; `aws-lc-rs` richiede un compilatore C e `cmake` sull'host di compilazione)
- Docker o Podman (necessario solo quando si richiama il server locale Mailwoman HTTP + OGC)

## Avvio rapido (senza configurare un server locale)

Esegui subito il binario generato per interrogare l'endpoint di prova ospitato Photon di Mailwoman:

```sh
cargo run
```

`src/main.rs` costruisce tutti e quattro i client asincroni tipizzati esposti da `mailwoman-client`:

- `mailwoman_client::photon_hosted()` (`https://photon.sister.software`)
- `mailwoman_client::mailwoman_local()` (`http://127.0.0.1:9895`, oppure `MAILWOMAN_BASE_URL` se impostata)
- `mailwoman_client::nominatim_local()` (`http://127.0.0.1:8080`)
- `mailwoman_client::libpostal_local()` (`http://127.0.0.1:8081`)

## Avviare il server locale Mailwoman

Copia `.env.example` in `.env` se desideri personalizzare la porta, la directory dei dati o `MAILWOMAN_DATA_POLICY`:

```sh
cp .env.example .env
mkdir -p mailwoman-data
docker compose up -d
```

Senza dati geografici in `./mailwoman-data`, il server si avvia in modalità solo analisi: `/parse` ha successo, mentre `/geocode` e `/batch` restituiscono HTTP `503`.

Per abilitare la geocodifica locale, scarica il gazetteer dei luoghi (e gli eventuali pacchetti nazionali di punti indirizzo necessari) in `./mailwoman-data`, quindi riavvia il container:

```sh
npx mailwoman data pull places --data-root ./mailwoman-data
npx mailwoman data pull us --only dc --data-root ./mailwoman-data
docker compose restart mailwoman
```

Attendi che `/health` restituisca HTTP `200`, poi esegui nuovamente `cargo run`. Imposta `MAILWOMAN_CHECK_DROPINS=1` quando esegui localmente i server drop-in opzionali Nominatim o libpostal.

## Note su piattaforma e licenze

- `docker-compose.yml` imposta `platform: linux/amd64` perché `ghcr.io/sister-software/mailwoman` distribuisce binari `linux/amd64`.
- `docker-compose.yml` monta `./mailwoman-data` in sola lettura (`:ro`). I pacchetti SQLite pubblicati da Mailwoman usano rollback journal e si aprono correttamente in sola lettura.
- Questo template e il boilerplate iniziale generato sono rilasciati sotto MIT License (vedi [LICENSE](./LICENSE)). Il crate HTTP `mailwoman-client` è concesso in licenza `Apache-2.0`, mentre l'immagine container del server Mailwoman (`ghcr.io/sister-software/mailwoman`) mantiene la doppia licenza `AGPL-3.0-only OR LicenseRef-Commercial` (vedi [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)).
