<p align="center">
  <a href="./README.md"><img src="https://mailwoman.post/img/badges/lang-en-inactive.svg" alt="English"></a>
  <a href="./README.de.md"><img src="https://mailwoman.post/img/badges/lang-de-inactive.svg" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://mailwoman.post/img/badges/lang-es-inactive.svg" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://mailwoman.post/img/badges/lang-fr-inactive.svg" alt="Français"></a>
  <a href="./README.it.md"><img src="https://mailwoman.post/img/badges/lang-it-inactive.svg" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://mailwoman.post/img/badges/lang-pt-BR-active.svg" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://mailwoman.post/img/badges/lang-ar-inactive.svg" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hans-inactive.svg" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hant-inactive.svg" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://mailwoman.post/img/badges/lang-ja-inactive.svg" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://mailwoman.post/img/badges/lang-ko-inactive.svg" alt="한국어"></a>
</p>

# Mailwoman Rust Starter

Modelo inicial do [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) para aplicações Rust que utilizam o [Mailwoman](https://mailwoman.post) — a plataforma offline de inteligência de endereços — por meio de [`mailwoman-client`](https://crates.io/crates/mailwoman-client) e da imagem de contêiner [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman).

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
- Este modelo e o boilerplate inicial gerado são licenciados sob a MIT License (veja [LICENSE](./LICENSE)). A crate HTTP `mailwoman-client` é licenciada sob `Apache-2.0`, enquanto a imagem de contêiner do servidor Mailwoman (`ghcr.io/sister-software/mailwoman`) permanece sob licença dupla `AGPL-3.0-only OR LicenseRef-Commercial` (veja [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)).
