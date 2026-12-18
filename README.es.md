<p align="center">
  <a href="./README.md"><img src="https://img.shields.io/badge/lang-English-334155?style=flat-square" alt="English"></a>
  <a href="./README.de.md"><img src="https://img.shields.io/badge/lang-Deutsch-334155?style=flat-square" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://img.shields.io/badge/lang-Espa%C3%B1ol-1d40bc?style=flat-square" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://img.shields.io/badge/lang-Fran%C3%A7ais-334155?style=flat-square" alt="Français"></a>
  <a href="./README.it.md"><img src="https://img.shields.io/badge/lang-Italiano-334155?style=flat-square" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://img.shields.io/badge/lang-Portugu%C3%AAs%20(BR)-334155?style=flat-square" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://img.shields.io/badge/lang-%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-334155?style=flat-square" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://img.shields.io/badge/lang-%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://img.shields.io/badge/lang-%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://img.shields.io/badge/lang-%E6%97%A5%E6%9C%AC%E8%AA%9E-334155?style=flat-square" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://img.shields.io/badge/lang-%ED%95%9C%EA%B5%AD%EC%96%B4-334155?style=flat-square" alt="한국어"></a>
</p>

# Plantilla inicial de Mailwoman para Rust

Plantilla inicial de [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) para aplicaciones en Rust que utilizan [`mailwoman-client`](https://crates.io/crates/mailwoman-client) y la imagen de contenedor [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman).

## Crear un proyecto

```sh
cargo install cargo-generate
cargo generate gh:mailwoman/rust-starter
```

Pasa `--name my-app --silent` para aceptar todos los valores predeterminados de forma no interactiva:

```sh
cargo generate gh:mailwoman/rust-starter --name my-app --silent
```

## Requisitos previos

- Rust 1.82 o superior (`mailwoman-client` usa `progenitor` y `reqwest` con `rustls`; `aws-lc-rs` requiere un compilador de C y `cmake` en el host de compilación)
- Docker o Podman (solo es necesario al invocar el servidor local HTTP + OGC de Mailwoman)

## Inicio rápido (sin configurar un servidor local)

Ejecuta el binario generado de inmediato para consultar el endpoint de prueba alojado de Photon de Mailwoman:

```sh
cargo run
```

`src/main.rs` construye los cuatro clientes asíncronos tipados expuestos por `mailwoman-client`:

- `mailwoman_client::photon_hosted()` (`https://photon.sister.software`)
- `mailwoman_client::mailwoman_local()` (`http://127.0.0.1:9895`, o `MAILWOMAN_BASE_URL` cuando está definida)
- `mailwoman_client::nominatim_local()` (`http://127.0.0.1:8080`)
- `mailwoman_client::libpostal_local()` (`http://127.0.0.1:8081`)

## Ejecutar el servidor local de Mailwoman

Copia `.env.example` a `.env` si deseas personalizar el puerto, el directorio de datos o `MAILWOMAN_DATA_POLICY`:

```sh
cp .env.example .env
mkdir -p mailwoman-data
docker compose up -d
```

Sin datos geográficos en `./mailwoman-data`, el servidor arranca en modo de solo análisis: `/parse` responde con éxito y `/geocode` y `/batch` devuelven HTTP `503`.

Para habilitar la geocodificación local, descarga el nomenclátor de lugares (y los paquetes nacionales de puntos de dirección que necesites) en `./mailwoman-data` y luego reinicia el contenedor:

```sh
npx mailwoman data pull places --data-root ./mailwoman-data
npx mailwoman data pull us --only dc --data-root ./mailwoman-data
docker compose restart mailwoman
```

Espera hasta que `/health` devuelva HTTP `200` y vuelve a ejecutar `cargo run`. Define `MAILWOMAN_CHECK_DROPINS=1` cuando ejecutes localmente los servidores opcionales compatibles con Nominatim o libpostal.

## Notas sobre plataforma y licencias

- `docker-compose.yml` establece `platform: linux/amd64` porque `ghcr.io/sister-software/mailwoman` distribuye binarios `linux/amd64`.
- `docker-compose.yml` monta `./mailwoman-data` en modo de solo lectura (`:ro`). Los paquetes SQLite publicados de Mailwoman utilizan diarios de reversión (rollback journals) y se abren sin problemas en modo de solo lectura.
- Esta plantilla y el código inicial generado están licenciados bajo la MIT License (consulta [LICENSE](./LICENSE)). La imagen de contenedor del servidor Mailwoman (`ghcr.io/sister-software/mailwoman`) y el crate `mailwoman-client` tienen licencias separadas bajo `AGPL-3.0-only OR LicenseRef-Commercial` (consulta [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)).
