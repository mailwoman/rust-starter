<p align="center">
  <a href="./README.md"><img src="https://img.shields.io/badge/lang-English-334155?style=flat-square" alt="English"></a>
  <a href="./README.de.md"><img src="https://img.shields.io/badge/lang-Deutsch-334155?style=flat-square" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://img.shields.io/badge/lang-Espa%C3%B1ol-334155?style=flat-square" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://img.shields.io/badge/lang-Fran%C3%A7ais-334155?style=flat-square" alt="Français"></a>
  <a href="./README.it.md"><img src="https://img.shields.io/badge/lang-Italiano-334155?style=flat-square" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://img.shields.io/badge/lang-Portugu%C3%AAs%20(BR)-1d40bc?style=flat-square" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://img.shields.io/badge/lang-%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-334155?style=flat-square" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://img.shields.io/badge/lang-%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://img.shields.io/badge/lang-%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://img.shields.io/badge/lang-%E6%97%A5%E6%9C%AC%E8%AA%9E-334155?style=flat-square" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://img.shields.io/badge/lang-%ED%95%9C%EA%B5%AD%EC%96%B4-334155?style=flat-square" alt="한국어"></a>
</p>

# Mailwoman Rust Starter

Modelo inicial do [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) para aplicações Rust que utilizam [`mailwoman-client`](https://crates.io/crates/mailwoman-client) e a imagem de contêiner [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman).

## Criar um projeto

```sh
cargo install cargo-generate
cargo generate gh:mailwoman/rust-starter
```

Passe `--name my-app --silent` para aceitar todos os padrões de forma não interativa:

```sh
cargo generate gh:mailwoman/rust-starter --name my-app --silent
```

## Pré-requisitos

- Rust 1.82 ou mais recente (`mailwoman-client` usa `progenitor` e `reqwest` com `rustls`; `aws-lc-rs` requer um compilador C e `cmake` no host de compilação)
- Docker ou Podman (necessário apenas ao chamar o servidor local HTTP + OGC do Mailwoman)

## Início rápido (sem configurar servidor local)

Execute o binário gerado imediatamente para consultar o endpoint de teste hospedado do Photon do Mailwoman:

```sh
cargo run
```

`src/main.rs` constrói todos os quatro clientes assíncronos tipados expostos por `mailwoman-client`:

- `mailwoman_client::photon_hosted()` (`https://photon.sister.software`)
- `mailwoman_client::mailwoman_local()` (`http://127.0.0.1:9895`, ou `MAILWOMAN_BASE_URL` quando definida)
- `mailwoman_client::nominatim_local()` (`http://127.0.0.1:8080`)
- `mailwoman_client::libpostal_local()` (`http://127.0.0.1:8081`)

## Executar o servidor local do Mailwoman

Copie `.env.example` para `.env` se quiser personalizar a porta, o diretório de dados ou `MAILWOMAN_DATA_POLICY`:

```sh
cp .env.example .env
mkdir -p mailwoman-data
docker compose up -d
```

Sem dados geográficos em `./mailwoman-data`, o servidor inicia em modo somente análise (parse-only): `/parse` funciona e `/geocode` e `/batch` retornam HTTP `503`.

Para habilitar a geocodificação local, baixe o gazetteer de localidades (e quaisquer pacotes nacionais de pontos de endereço de que você precisar) em `./mailwoman-data` e reinicie o contêiner:

```sh
npx mailwoman data pull places --data-root ./mailwoman-data
npx mailwoman data pull us --only dc --data-root ./mailwoman-data
docker compose restart mailwoman
```

Aguarde até que `/health` retorne HTTP `200` e execute `cargo run` novamente. Defina `MAILWOMAN_CHECK_DROPINS=1` ao executar localmente os servidores opcionais compatíveis com Nominatim ou libpostal.

## Notas de plataforma e licença

- `docker-compose.yml` define `platform: linux/amd64` porque `ghcr.io/sister-software/mailwoman` distribui binários `linux/amd64`.
- `docker-compose.yml` monta `./mailwoman-data` somente para leitura (`:ro`). Os pacotes SQLite publicados pelo Mailwoman usam rollback journals e abrem normalmente em modo somente leitura.
- Este modelo e o boilerplate inicial gerado são licenciados sob a MIT License (veja [LICENSE](./LICENSE)). A imagem de contêiner do servidor Mailwoman (`ghcr.io/sister-software/mailwoman`) e a crate `mailwoman-client` são licenciadas separadamente sob `AGPL-3.0-only OR LicenseRef-Commercial` (veja [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)).
