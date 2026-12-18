<p align="center">
  <a href="./README.md"><img src="https://img.shields.io/badge/lang-English-334155?style=flat-square" alt="English"></a>
  <a href="./README.de.md"><img src="https://img.shields.io/badge/lang-Deutsch-334155?style=flat-square" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://img.shields.io/badge/lang-Espa%C3%B1ol-334155?style=flat-square" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://img.shields.io/badge/lang-Fran%C3%A7ais-334155?style=flat-square" alt="Français"></a>
  <a href="./README.it.md"><img src="https://img.shields.io/badge/lang-Italiano-334155?style=flat-square" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://img.shields.io/badge/lang-Portugu%C3%AAs%20(BR)-334155?style=flat-square" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://img.shields.io/badge/lang-%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-334155?style=flat-square" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://img.shields.io/badge/lang-%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-1d40bc?style=flat-square" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://img.shields.io/badge/lang-%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://img.shields.io/badge/lang-%E6%97%A5%E6%9C%AC%E8%AA%9E-334155?style=flat-square" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://img.shields.io/badge/lang-%ED%95%9C%EA%B5%AD%EC%96%B4-334155?style=flat-square" alt="한국어"></a>
</p>

# Mailwoman Rust 启动模板

适用于使用 [`mailwoman-client`](https://crates.io/crates/mailwoman-client) 和 [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman) 容器镜像的 Rust 应用的 [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) 启动模板。

## 创建项目

```sh
cargo install cargo-generate
cargo generate gh:mailwoman/rust-starter
```

传入 `--name my-app --silent` 即可非交互式地接受所有默认配置：

```sh
cargo generate gh:mailwoman/rust-starter --name my-app --silent
```

## 前置条件

- Rust 1.82 或更高版本（`mailwoman-client` 使用基于 `rustls` 的 `progenitor` 和 `reqwest`；`aws-lc-rs` 要求构建主机安装 C 编译器和 `cmake`）
- Docker 或 Podman（仅在调用本地 Mailwoman HTTP + OGC 服务器时需要）

## 快速开始（无需搭建本地服务器）

直接运行生成的二进制文件，即可查询 Mailwoman 托管的 Photon 试用端点：

```sh
cargo run
```

`src/main.rs` 会构造 `mailwoman-client` 提供的全部四个强类型异步客户端：

- `mailwoman_client::photon_hosted()`（`https://photon.sister.software`）
- `mailwoman_client::mailwoman_local()`（`http://127.0.0.1:9895`，或在设置 `MAILWOMAN_BASE_URL` 时使用该变量）
- `mailwoman_client::nominatim_local()`（`http://127.0.0.1:8080`）
- `mailwoman_client::libpostal_local()`（`http://127.0.0.1:8081`）

## 运行本地 Mailwoman 服务器

如需自定义端口、数据目录或 `MAILWOMAN_DATA_POLICY`，请先将 `.env.example` 复制为 `.env`：

```sh
cp .env.example .env
mkdir -p mailwoman-data
docker compose up -d
```

当 `./mailwoman-data` 中没有地理数据时，服务器会以纯解析模式启动：`/parse` 正常返回，而 `/geocode` 和 `/batch` 返回 HTTP `503`。

如需启用本地地理编码，请将地名库（以及所需的各国地址点数据包）拉取到 `./mailwoman-data`，然后重启容器：

```sh
npx mailwoman data pull places --data-root ./mailwoman-data
npx mailwoman data pull us --only dc --data-root ./mailwoman-data
docker compose restart mailwoman
```

等待 `/health` 返回 HTTP `200` 后，重新执行 `cargo run`。如果在本地同时运行了可选的 Nominatim 或 libpostal 兼容替换服务器，请设置 `MAILWOMAN_CHECK_DROPINS=1`。

## 平台与许可证说明

- `docker-compose.yml` 设置了 `platform: linux/amd64`，因为 `ghcr.io/sister-software/mailwoman` 分发的是 `linux/amd64` 二进制文件。
- `docker-compose.yml` 以只读方式（`:ro`）挂载 `./mailwoman-data`。发布的 Mailwoman SQLite 数据包使用回滚日志（rollback journal），可安全地以只读模式打开。
- 本模板及生成的启动样板代码采用 MIT License 许可（参见 [LICENSE](./LICENSE)）。Mailwoman 服务器容器镜像（`ghcr.io/sister-software/mailwoman`）和 `mailwoman-client` crate 另行采用 `AGPL-3.0-only OR LicenseRef-Commercial` 许可（参见 [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)）。
