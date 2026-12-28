<p align="center">
  <a href="./README.md"><img src="https://mailwoman.post/img/badges/lang-en-inactive.svg" alt="English"></a>
  <a href="./README.de.md"><img src="https://mailwoman.post/img/badges/lang-de-inactive.svg" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://mailwoman.post/img/badges/lang-es-inactive.svg" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://mailwoman.post/img/badges/lang-fr-inactive.svg" alt="Français"></a>
  <a href="./README.it.md"><img src="https://mailwoman.post/img/badges/lang-it-inactive.svg" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://mailwoman.post/img/badges/lang-pt-BR-inactive.svg" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://mailwoman.post/img/badges/lang-ar-inactive.svg" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hans-inactive.svg" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hant-inactive.svg" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://mailwoman.post/img/badges/lang-ja-active.svg" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://mailwoman.post/img/badges/lang-ko-inactive.svg" alt="한국어"></a>
</p>

# Mailwoman Rust スターター

[`mailwoman-client`](https://crates.io/crates/mailwoman-client) と [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman) コンテナイメージを介して、オフライン住所インテリジェンス基盤 [Mailwoman](https://mailwoman.post) を利用する Rust アプリケーション向けの [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) スターターテンプレートです。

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
- このテンプレートおよび生成されるスターターのボイラープレートは MIT License の下でライセンスされています（[LICENSE](./LICENSE) を参照）。`mailwoman-client` Rust HTTP クレートは `Apache-2.0` ライセンスで提供されており、Mailwoman サーバーのコンテナイメージ（`ghcr.io/sister-software/mailwoman`）は `AGPL-3.0-only OR LicenseRef-Commercial` のデュアルライセンスを維持します（[`sister-software/mailwoman`](https://github.com/sister-software/mailwoman) を参照）。
