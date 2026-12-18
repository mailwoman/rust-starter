<p align="center">
  <a href="./README.md"><img src="https://img.shields.io/badge/lang-English-334155?style=flat-square" alt="English"></a>
  <a href="./README.de.md"><img src="https://img.shields.io/badge/lang-Deutsch-334155?style=flat-square" alt="Deutsch"></a>
  <a href="./README.es.md"><img src="https://img.shields.io/badge/lang-Espa%C3%B1ol-334155?style=flat-square" alt="Español"></a>
  <a href="./README.fr.md"><img src="https://img.shields.io/badge/lang-Fran%C3%A7ais-334155?style=flat-square" alt="Français"></a>
  <a href="./README.it.md"><img src="https://img.shields.io/badge/lang-Italiano-334155?style=flat-square" alt="Italiano"></a>
  <a href="./README.pt-BR.md"><img src="https://img.shields.io/badge/lang-Portugu%C3%AAs%20(BR)-334155?style=flat-square" alt="Português (Brasil)"></a>
  <a href="./README.ar.md"><img src="https://img.shields.io/badge/lang-%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-1d40bc?style=flat-square" alt="العربية"></a>
  <a href="./README.zh-Hans.md"><img src="https://img.shields.io/badge/lang-%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="简体中文"></a>
  <a href="./README.zh-Hant.md"><img src="https://img.shields.io/badge/lang-%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-334155?style=flat-square" alt="繁體中文"></a>
  <a href="./README.ja.md"><img src="https://img.shields.io/badge/lang-%E6%97%A5%E6%9C%AC%E8%AA%9E-334155?style=flat-square" alt="日本語"></a>
  <a href="./README.ko.md"><img src="https://img.shields.io/badge/lang-%ED%95%9C%EA%B5%AD%EC%96%B4-334155?style=flat-square" alt="한국어"></a>
</p>

<div dir="rtl">

# قالب البداية لـ Mailwoman بلغة Rust

قالب بداية لـ [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) لتطبيقات Rust التي تستخدم [`mailwoman-client`](https://crates.io/crates/mailwoman-client) وصورة الحاوية [`ghcr.io/sister-software/mailwoman`](https://github.com/sister-software/mailwoman).

## إنشاء مشروع

```sh
cargo install cargo-generate
cargo generate gh:mailwoman/rust-starter
```

مرّر `--name my-app --silent` لقبول جميع القيم الافتراضية دون تفاعل:

```sh
cargo generate gh:mailwoman/rust-starter --name my-app --silent
```

## المتطلبات الأساسية

- Rust 1.82 أو أحدث (تستخدم `mailwoman-client` كلًا من `progenitor` و`reqwest` مع `rustls`؛ ويتطلب `aws-lc-rs` مترجم C وأداة `cmake` على جهاز البناء)
- Docker أو Podman (مطلوب فقط عند استدعاء خادم Mailwoman المحلي عبر HTTP + OGC)

## البدء السريع (دون إعداد خادم محلي)

شغّل الملف التنفيذي المُولَّد فورًا للاستعلام من نقطة نهاية Photon التجريبية المستضافة لدى Mailwoman:

```sh
cargo run
```

ينشئ `src/main.rs` العملاء غير المتزامنين الأربعة ذوي الأنواع الصارمة التي توفرها حزمة `mailwoman-client`:

- `mailwoman_client::photon_hosted()` (`https://photon.sister.software`)
- `mailwoman_client::mailwoman_local()` (`http://127.0.0.1:9895`، أو `MAILWOMAN_BASE_URL` عند تعيينها)
- `mailwoman_client::nominatim_local()` (`http://127.0.0.1:8080`)
- `mailwoman_client::libpostal_local()` (`http://127.0.0.1:8081`)

## تشغيل خادم Mailwoman المحلي

انسخ `.env.example` إلى `.env` إذا أردت تخصيص المنفذ أو مجلد البيانات أو `MAILWOMAN_DATA_POLICY`:

```sh
cp .env.example .env
mkdir -p mailwoman-data
docker compose up -d
```

من دون بيانات جغرافية في `./mailwoman-data`، يعمل الخادم في وضع التحليل فقط (parse-only): ينجح `/parse` بينما يُرجع `/geocode` و`/batch` رمز الحالة HTTP `503`.

لتفعيل الترميز الجغرافي المحلي، نزّل معجم الأماكن (وأي حزم وطنية لنقاط العناوين تحتاج إليها) في `./mailwoman-data`، ثم أعد تشغيل الحاوية:

```sh
npx mailwoman data pull places --data-root ./mailwoman-data
npx mailwoman data pull us --only dc --data-root ./mailwoman-data
docker compose restart mailwoman
```

انتظر حتى يُرجع `/health` رمز HTTP `200`، ثم أعد تشغيل `cargo run`. عيّن `MAILWOMAN_CHECK_DROPINS=1` عند تشغيل خوادم Nominatim أو libpostal البديلة الاختيارية محليًا.

## ملاحظات المنصة والترخيص

- يضبط `docker-compose.yml` الخيار `platform: linux/amd64` لأن `ghcr.io/sister-software/mailwoman` يوفّر ملفات تنفيذية لمعمارية `linux/amd64`.
- يركّب `docker-compose.yml` المجلد `./mailwoman-data` للقراءة فقط (`:ro`). تستخدم حزم SQLite المنشورة من Mailwoman سجلات التراجع (rollback journals) وتُفتح للقراءة فقط بسلاسة.
- هذا القالب والشيفرة الأساسية المُولَّدة مرخّصان بموجب MIT License (راجع [LICENSE](./LICENSE)). أما صورة حاوية خادم Mailwoman (`ghcr.io/sister-software/mailwoman`) وحزمة `mailwoman-client` فمرخّصتان بشكل منفصل بموجب `AGPL-3.0-only OR LicenseRef-Commercial` (راجع [`sister-software/mailwoman`](https://github.com/sister-software/mailwoman)).

</div>
