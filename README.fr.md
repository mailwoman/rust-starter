<p align="center">
  <a href="./README.md"><img src="https://mailwoman.post/img/badges/lang-en-inactive.svg" alt="English"></a>
  <a href="./README.de.md"><img src="https://mailwoman.post/img/badges/lang-de-inactive.svg" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://mailwoman.post/img/badges/lang-es-inactive.svg" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://mailwoman.post/img/badges/lang-fr-active.svg" alt="Français"></a>
  <a href="./README.it.md"><img src="https://mailwoman.post/img/badges/lang-it-inactive.svg" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://mailwoman.post/img/badges/lang-pt-BR-inactive.svg" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://mailwoman.post/img/badges/lang-ar-inactive.svg" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hans-inactive.svg" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hant-inactive.svg" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://mailwoman.post/img/badges/lang-ja-inactive.svg" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://mailwoman.post/img/badges/lang-ko-inactive.svg" alt="한국어"></a>
</p>

# Modèle de démarrage Mailwoman pour Rust

Modèle de démarrage [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) pour les applications Rust utilisant [Mailwoman](https://mailwoman.post) — la plateforme d'intelligence d'adresses hors ligne — via [`mailwoman-client`](https://crates.io/crates/mailwoman-client) et l'image de conteneur [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman).

## Créer un projet

```sh
cargo install cargo-generate
cargo generate gh:mailwoman/rust-starter
```

Passez `--name my-app --silent` pour accepter toutes les valeurs par défaut sans interaction :

```sh
cargo generate gh:mailwoman/rust-starter --name my-app --silent
```

## Prérequis

- Rust 1.82 ou plus récent (`mailwoman-client` utilise `progenitor` et `reqwest` avec `rustls` ; `aws-lc-rs` nécessite un compilateur C et `cmake` sur la machine de compilation)
- Docker ou Podman (uniquement requis pour appeler le serveur local Mailwoman HTTP + OGC)

## Démarrage rapide (sans configuration de serveur local)

Exécutez immédiatement le binaire généré pour interroger le point de terminaison d'essai Photon hébergé par Mailwoman :

```sh
cargo run
```

`src/main.rs` construit les quatre clients asynchrones typés exposés par `mailwoman-client` :

- `mailwoman_client::photon_hosted()` (`https://photon.sister.software`)
- `mailwoman_client::mailwoman_local()` (`http://127.0.0.1:9895`, ou `MAILWOMAN_BASE_URL` lorsqu'elle est définie)
- `mailwoman_client::nominatim_local()` (`http://127.0.0.1:8080`)
- `mailwoman_client::libpostal_local()` (`http://127.0.0.1:8081`)

## Exécuter le serveur Mailwoman en local

Copiez `.env.example` vers `.env` si vous souhaitez personnaliser le port, le répertoire de données ou `MAILWOMAN_DATA_POLICY` :

```sh
cp .env.example .env
mkdir -p mailwoman-data
docker compose up -d
```

Sans données géographiques dans `./mailwoman-data`, le serveur démarre en mode analyse uniquement : `/parse` réussit, tandis que `/geocode` et `/batch` renvoient HTTP `503`.

Pour activer le géocodage local, téléchargez le répertoire géographique des lieux (ainsi que les paquets nationaux de points d'adresse dont vous avez besoin) dans `./mailwoman-data`, puis redémarrez le conteneur :

```sh
npx mailwoman data pull places --data-root ./mailwoman-data
npx mailwoman data pull us --only dc --data-root ./mailwoman-data
docker compose restart mailwoman
```

Attendez que `/health` renvoie HTTP `200`, puis relancez `cargo run`. Définissez `MAILWOMAN_CHECK_DROPINS=1` si vous exécutez également les serveurs locaux optionnels compatibles Nominatim ou libpostal.

## Notes sur la plateforme et les licences

- `docker-compose.yml` définit `platform: linux/amd64` car `ghcr.io/sister-software/mailwoman` fournit des binaires `linux/amd64`.
- `docker-compose.yml` monte `./mailwoman-data` en lecture seule (`:ro`). Les paquets SQLite publiés par Mailwoman utilisent des journaux de restauration (rollback journals) et s'ouvrent proprement en lecture seule.
- Ce modèle et le code de démarrage généré sont distribués sous MIT License (voir [LICENSE](./LICENSE)). La crate HTTP `mailwoman-client` est sous licence `Apache-2.0`, tandis que l'image de conteneur du serveur Mailwoman (`ghcr.io/sister-software/mailwoman`) reste sous double licence `AGPL-3.0-only OR LicenseRef-Commercial` (voir [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)).
