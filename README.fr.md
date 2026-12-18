<p align="center">
  <a href="./README.md"><img src="https://img.shields.io/badge/lang-English-334155?style=flat-square" alt="English"></a>
  <a href="./README.de.md"><img src="https://img.shields.io/badge/lang-Deutsch-334155?style=flat-square" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://img.shields.io/badge/lang-Espa%C3%B1ol-334155?style=flat-square" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://img.shields.io/badge/lang-Fran%C3%A7ais-1d40bc?style=flat-square" alt="Français"></a>
  <a href="./README.it.md"><img src="https://img.shields.io/badge/lang-Italiano-334155?style=flat-square" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://img.shields.io/badge/lang-Portugu%C3%AAs%20(BR)-334155?style=flat-square" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://img.shields.io/badge/lang-%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-334155?style=flat-square" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://img.shields.io/badge/lang-%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://img.shields.io/badge/lang-%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://img.shields.io/badge/lang-%E6%97%A5%E6%9C%AC%E8%AA%9E-334155?style=flat-square" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://img.shields.io/badge/lang-%ED%95%9C%EA%B5%AD%EC%96%B4-334155?style=flat-square" alt="한국어"></a>
</p>

# Modèle de démarrage Mailwoman pour Rust

Modèle de démarrage [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) pour les applications Rust utilisant [`mailwoman-client`](https://crates.io/crates/mailwoman-client) et l'image de conteneur [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman).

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
- Ce modèle et le code de démarrage généré sont distribués sous MIT License (voir [LICENSE](./LICENSE)). L'image de conteneur du serveur Mailwoman (`ghcr.io/sister-software/mailwoman`) et la crate `mailwoman-client` sont sous licence distincte `AGPL-3.0-only OR LicenseRef-Commercial` (voir [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)).
