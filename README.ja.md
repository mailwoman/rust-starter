<p align="center">
  <a href="./README.md"><img src="https://img.shields.io/badge/lang-English-334155?style=flat-square" alt="English"></a>
  <a href="./README.de.md"><img src="https://img.shields.io/badge/lang-Deutsch-334155?style=flat-square" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://img.shields.io/badge/lang-Espa%C3%B1ol-334155?style=flat-square" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://img.shields.io/badge/lang-Fran%C3%A7ais-334155?style=flat-square" alt="Français"></a>
  <a href="./README.it.md"><img src="https://img.shields.io/badge/lang-Italiano-334155?style=flat-square" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://img.shields.io/badge/lang-Portugu%C3%AAs%20(BR)-334155?style=flat-square" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://img.shields.io/badge/lang-%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-334155?style=flat-square" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://img.shields.io/badge/lang-%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://img.shields.io/badge/lang-%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://img.shields.io/badge/lang-%E6%97%A5%E6%9C%AC%E8%AA%9E-1d40bc?style=flat-square" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://img.shields.io/badge/lang-%ED%95%9C%EA%B5%AD%EC%96%B4-334155?style=flat-square" alt="한국어"></a>
</p>

# Mailwoman Rust スターター

[`mailwoman-client`](https://crates.io/crates/mailwoman-client) と [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman) コンテナイメージを使用する Rust アプリケーション向けの [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) スターターテンプレートです。

## プロジェクトの作成

```sh
cargo install cargo-generate
cargo generate gh:mailwoman/rust-starter
```

`--name my-app --silent` を指定すると、すべてのデフォルト値を非対話的に受け入れられます。

```sh
cargo generate gh:mailwoman/rust-starter --name my-app --silent
```

## 前提条件

- Rust 1.82 以降（`mailwoman-client` は `rustls` を備えた `progenitor` と `reqwest` を使用します。`aws-lc-rs` のビルドにはビルドホストに C コンパイラと `cmake` が必要です）
- Docker または Podman（ローカルの Mailwoman HTTP + OGC サーバーを呼び出す場合のみ必要）

## クイックスタート（ローカルサーバー構築不要）

生成されたバイナリをそのまま実行すると、Mailwoman がホストする Photon トライアルエンドポイントへすぐにクエリを送信できます。

```sh
cargo run
```

`src/main.rs` は、`mailwoman-client` が公開する 4 種類の型付き非同期クライアントをすべて構築します。

- `mailwoman_client::photon_hosted()`（`https://photon.sister.software`）
- `mailwoman_client::mailwoman_local()`（`http://127.0.0.1:9895`、または設定されている場合は `MAILWOMAN_BASE_URL`）
- `mailwoman_client::nominatim_local()`（`http://127.0.0.1:8080`）
- `mailwoman_client::libpostal_local()`（`http://127.0.0.1:8081`）

## ローカルの Mailwoman サーバーを起動する

ポート、データディレクトリ、または `MAILWOMAN_DATA_POLICY` をカスタマイズする場合は、`.env.example` を `.env` にコピーしてください。

```sh
cp .env.example .env
mkdir -p mailwoman-data
docker compose up -d
```

`./mailwoman-data` に地理データがない場合、サーバーは解析専用モードで起動します。`/parse` は成功し、`/geocode` と `/batch` は HTTP `503` を返します。

ローカルジオコーディングを有効にするには、地名辞書（places gazetteer）および必要な国別住所ポイントバンドルを `./mailwoman-data` に取得し、コンテナを再起動します。

```sh
npx mailwoman data pull places --data-root ./mailwoman-data
npx mailwoman data pull us --only dc --data-root ./mailwoman-data
docker compose restart mailwoman
```

`/health` が HTTP `200` を返すまで待ってから、`cargo run` を再実行してください。オプションの Nominatim または libpostal ドロップインサーバーをローカルで起動している場合は、`MAILWOMAN_CHECK_DROPINS=1` を設定します。

## プラットフォームとライセンスに関する注記

- `ghcr.io/sister-software/mailwoman` は `linux/amd64` バイナリを配布しているため、`docker-compose.yml` では `platform: linux/amd64` を指定しています。
- `docker-compose.yml` は `./mailwoman-data` を読み取り専用（`:ro`）でマウントします。公開されている Mailwoman の SQLite バンドルはロールバックジャーナルを使用しており、読み取り専用で問題なく開けます。
- このテンプレートおよび生成されるスターターのボイラープレートは MIT License の下でライセンスされています（[LICENSE](./LICENSE) を参照）。Mailwoman サーバーのコンテナイメージ（`ghcr.io/sister-software/mailwoman`）および `mailwoman-client` クレートは、`AGPL-3.0-only OR LicenseRef-Commercial` の下で別途ライセンスされています（[`sister-software/mailwoman`](https://github.com/sister-software/mailwoman) を参照）。
