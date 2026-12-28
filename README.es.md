<p align="center">
  <a href="./README.md"><img src="https://mailwoman.post/img/badges/lang-en-inactive.svg" alt="English"></a>
  <a href="./README.de.md"><img src="https://mailwoman.post/img/badges/lang-de-inactive.svg" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://mailwoman.post/img/badges/lang-es-active.svg" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://mailwoman.post/img/badges/lang-fr-inactive.svg" alt="Français"></a>
  <a href="./README.it.md"><img src="https://mailwoman.post/img/badges/lang-it-inactive.svg" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://mailwoman.post/img/badges/lang-pt-BR-inactive.svg" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://mailwoman.post/img/badges/lang-ar-inactive.svg" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hans-inactive.svg" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hant-inactive.svg" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://mailwoman.post/img/badges/lang-ja-inactive.svg" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://mailwoman.post/img/badges/lang-ko-inactive.svg" alt="한국어"></a>
</p>

# Plantilla inicial de Mailwoman para Rust

Plantilla inicial de [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) para aplicaciones en Rust que utilizan [Mailwoman](https://mailwoman.post) —la plataforma sin conexión de inteligencia de direcciones— mediante [`mailwoman-client`](https://crates.io/crates/mailwoman-client) y la imagen de contenedor [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman).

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
- Esta plantilla y el código inicial generado están licenciados bajo la MIT License (consulta [LICENSE](./LICENSE)). El crate HTTP `mailwoman-client` está licenciado bajo `Apache-2.0`, mientras que la imagen de contenedor del servidor Mailwoman (`ghcr.io/sister-software/mailwoman`) mantiene su licencia dual `AGPL-3.0-only OR LicenseRef-Commercial` (consulta [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)).
