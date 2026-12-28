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
  <a href="./README.ja.md"><img src="https://mailwoman.post/img/badges/lang-ja-inactive.svg" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://mailwoman.post/img/badges/lang-ko-active.svg" alt="한국어"></a>
</p>

# Mailwoman Rust 스타터

[`mailwoman-client`](https://crates.io/crates/mailwoman-client) 및 [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman) 컨테이너 이미지를 통해 오프라인 주소 인텔리전스 플랫폼 [Mailwoman](https://mailwoman.post)을 사용하는 Rust 애플리케이션용 [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) 스타터 템플릿입니다。

## 프로젝트 생성

```sh
cargo install cargo-generate
cargo generate gh:mailwoman/rust-starter
```

`--name my-app --silent`를 전달하면 대화형 프롬프트 없이 모든 기본값을 수락할 수 있습니다.

```sh
cargo generate gh:mailwoman/rust-starter --name my-app --silent
```

## 사전 요구 사항

- Rust 1.82 이상 (`mailwoman-client`는 `rustls`와 함께 `progenitor` 및 `reqwest`를 사용하며, `aws-lc-rs`는 빌드 호스트에 C 컴파일러와 `cmake`를 필요로 합니다)
- Docker 또는 Podman (로컬 Mailwoman HTTP + OGC 서버를 호출할 때만 필요)

## 빠른 시작 (로컬 서버 설정 불필요)

생성된 바이너리를 바로 실행해 Mailwoman의 호스팅 Photon 체험 엔드포인트에 질의할 수 있습니다.

```sh
cargo run
```

`src/main.rs`는 `mailwoman-client`가 제공하는 네 가지 타입 안전 비동기 클라이언트를 모두 생성합니다.

- `mailwoman_client::photon_hosted()` (`https://photon.sister.software`)
- `mailwoman_client::mailwoman_local()` (`http://127.0.0.1:9895`, 또는 설정된 경우 `MAILWOMAN_BASE_URL`)
- `mailwoman_client::nominatim_local()` (`http://127.0.0.1:8080`)
- `mailwoman_client::libpostal_local()` (`http://127.0.0.1:8081`)

## 로컬 Mailwoman 서버 실행

포트, 데이터 디렉터리 또는 `MAILWOMAN_DATA_POLICY`를 사용자 지정하려면 `.env.example`을 `.env`로 복사하세요.

```sh
cp .env.example .env
mkdir -p mailwoman-data
docker compose up -d
```

`./mailwoman-data`에 지리 데이터가 없으면 서버는 파싱 전용(parse-only) 모드로 시작됩니다. `/parse`는 성공하지만 `/geocode`와 `/batch`는 HTTP `503`을 반환합니다.

로컬 지오코딩을 활성화하려면 지명 사전(places gazetteer)과 필요한 국가별 주소 포인트 번들을 `./mailwoman-data`로 다운로드한 뒤 컨테이너를 재시작하세요.

```sh
npx mailwoman data pull places --data-root ./mailwoman-data
npx mailwoman data pull us --only dc --data-root ./mailwoman-data
docker compose restart mailwoman
```

`/health`가 HTTP `200`을 반환할 때까지 기다린 다음 `cargo run`을 다시 실행하세요. 선택 사항인 Nominatim 또는 libpostal 드롭인 서버를 로컬에서 함께 실행하는 경우 `MAILWOMAN_CHECK_DROPINS=1`을 설정하세요.

## 플랫폼 및 라이선스 안내

- `ghcr.io/sister-software/mailwoman`이 `linux/amd64` 바이너리를 배포하므로 `docker-compose.yml`에는 `platform: linux/amd64`가 설정되어 있습니다.
- `docker-compose.yml`은 `./mailwoman-data`를 읽기 전용(`:ro`)으로 마운트합니다. 배포된 Mailwoman SQLite 번들은 롤백 저널(rollback journal)을 사용하므로 읽기 전용으로 문제없이 열립니다.
- 이 템플릿과 생성되는 스타터 보일러플레이트는 MIT License 하에 배포됩니다([LICENSE](./LICENSE) 참조). `mailwoman-client` Rust HTTP 크레이트는 `Apache-2.0` 라이선스로 제공되며, Mailwoman 서버 컨테이너 이미지(`ghcr.io/sister-software/mailwoman`)는 `AGPL-3.0-only OR LicenseRef-Commercial` 이중 라이선스를 유지합니다([`sister-software/mailwoman`](https://github.com/sister-software/mailwoman) 참조).
