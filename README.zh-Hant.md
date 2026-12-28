<p align="center">
  <a href="./README.md"><img src="https://mailwoman.post/img/badges/lang-en-inactive.svg" alt="English"></a>
  <a href="./README.de.md"><img src="https://mailwoman.post/img/badges/lang-de-inactive.svg" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://mailwoman.post/img/badges/lang-es-inactive.svg" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://mailwoman.post/img/badges/lang-fr-inactive.svg" alt="Français"></a>
  <a href="./README.it.md"><img src="https://mailwoman.post/img/badges/lang-it-inactive.svg" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://mailwoman.post/img/badges/lang-pt-BR-inactive.svg" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://mailwoman.post/img/badges/lang-ar-inactive.svg" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hans-inactive.svg" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://mailwoman.post/img/badges/lang-zh-Hant-active.svg" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://mailwoman.post/img/badges/lang-ja-inactive.svg" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://mailwoman.post/img/badges/lang-ko-inactive.svg" alt="한국어"></a>
</p>

# Mailwoman Rust 啟動範本

適用於透過 [`mailwoman-client`](https://crates.io/crates/mailwoman-client) 與 [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman) 容器映像使用離線地址智慧平台 [Mailwoman](https://mailwoman.post) 的 Rust 應用程式之 [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) 啟動範本。

## 建立專案

```sh
cargo install cargo-generate
cargo generate gh:mailwoman/rust-starter
```

傳入 `--name my-app --silent` 即可在非互動模式下接受所有預設值：

```sh
cargo generate gh:mailwoman/rust-starter --name my-app --silent
```

## 先決條件

- Rust 1.82 或更新版本（`mailwoman-client` 使用搭配 `rustls` 的 `progenitor` 與 `reqwest`；`aws-lc-rs` 需要建置主機上具備 C 編譯器與 `cmake`）
- Docker 或 Podman（僅在呼叫本機 Mailwoman HTTP + OGC 伺服器時需要）

## 快速開始（無須設定本機伺服器）

立即執行產生的二進位檔，即可查詢 Mailwoman 託管的 Photon 試用端點：

```sh
cargo run
```

`src/main.rs` 會建立 `mailwoman-client` 提供的全部四個具型別非同步用戶端：

- `mailwoman_client::photon_hosted()`（`https://photon.sister.software`）
- `mailwoman_client::mailwoman_local()`（`http://127.0.0.1:9895`，或已設定時的 `MAILWOMAN_BASE_URL`）
- `mailwoman_client::nominatim_local()`（`http://127.0.0.1:8080`）
- `mailwoman_client::libpostal_local()`（`http://127.0.0.1:8081`）

## 執行本機 Mailwoman 伺服器

如需自訂連接埠、資料目錄或 `MAILWOMAN_DATA_POLICY`，請將 `.env.example` 複製為 `.env`：

```sh
cp .env.example .env
mkdir -p mailwoman-data
docker compose up -d
```

若 `./mailwoman-data` 中沒有地理資料，伺服器會以僅解析模式啟動：`/parse` 會正常回應，而 `/geocode` 與 `/batch` 會回傳 HTTP `503`。

若要啟用本機地理編碼，請將地名詞典（以及您需要的各國地址點套件）下載至 `./mailwoman-data`，再重新啟動容器：

```sh
npx mailwoman data pull places --data-root ./mailwoman-data
npx mailwoman data pull us --only dc --data-root ./mailwoman-data
docker compose restart mailwoman
```

等候 `/health` 回傳 HTTP `200` 後，重新執行 `cargo run`。若本機同時執行選用的 Nominatim 或 libpostal 相容替代伺服器，請設定 `MAILWOMAN_CHECK_DROPINS=1`。

## 平台與授權說明

- `docker-compose.yml` 設定了 `platform: linux/amd64`，因為 `ghcr.io/sister-software/mailwoman` 提供的是 `linux/amd64` 二進位檔。
- `docker-compose.yml` 以唯讀方式（`:ro`）掛載 `./mailwoman-data`。已發佈的 Mailwoman SQLite 套件採用回溯日誌（rollback journal），可順利以唯讀模式開啟。
- 本範本與產生的啟動樣板程式碼採用 MIT License 授權（詳見 [LICENSE](./LICENSE)）。`mailwoman-client` Rust HTTP crate 採用 `Apache-2.0` 授權，而 Mailwoman 伺服器容器映像（`ghcr.io/sister-software/mailwoman`）仍採 `AGPL-3.0-only OR LicenseRef-Commercial` 雙重授權（詳見 [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)）。
