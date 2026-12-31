# PRD: OmniDB v2.0 (Dual-Mode: Rust Native & React WebGUI)

## 1. Ringkasan Produk
**OmniDB** adalah aplikasi *All-in-One Universal Database Client, Localhost Engine, & Visual Migration Suite* lintas platform (**Windows, macOS, Linux**) yang dibangun di atas **Cargo Workspace (Rust)**.

Arsitektur ini memisahkan seluruh logika database ke dalam satu *engine* inti (`omnidb-core`) yang dapat dijalankan melalui dua antarmuka berbeda:
1. **Native Mode (`omnidb-native`):** 100% Pure Rust GUI menggunakan `egui`/`eframe` (tanpa WebView/HTML/JS) untuk performa maksimal dan konsumsi RAM sangat minim.
2. **WebGUI Mode (`omnidb-server` + `apps/web`):** Server lokal berbasis `axum` (REST/WebSocket) yang melayani antarmuka **React + TypeScript + Tailwind CSS** (dapat diakses via browser dan di-embed ke binary Rust dengan `rust-embed`).

---

## 2. Tujuan & Non-Tujuan
* **Tujuan (Goals):**
  * Satu *core engine* Rust (`omnidb-core`) untuk kedua UI (Native & Web) sehingga tidak ada duplikasi logika bisnis.
  * Menggabungkan fungsi **DB Client** (SQLite, MariaDB/MySQL, PostgreSQL, MongoDB) dan **Localhost Server Manager** dengan sistem *on-demand binary download*.
  * Menghadirkan *killer features* yang membedakan OmniDB dari Beekeeper/TablePlus/DBeaver (Time-Travel Snapshot, Cross-DB Live Join, Project-Aware Auto-Boot, PII Blur, Local-to-Remote Diff).
  * Menyediakan fitur visual tingkat lanjut: Auto-Layout Clean ERD, No-Code SQL Maker, dan Smart Cross-Engine Export/Import (misal MySQL/MariaDB → PostgreSQL/pgAdmin tanpa *miss*).
* **Non-Tujuan (Out of Scope MVP):**
  * Kolaborasi tim *real-time* berbasis *cloud*.
  * Manajemen *clustering* / *replication* lokal.

---

## 3. Arsitektur & Struktur Workspace

```text
omnidb/
├── Cargo.toml                  # Root workspace: [crates/core, crates/native, crates/server]
├── PRD.md                      # Dokumen ini
├── ARCHITECTURE.md             # Panduan arsitektur & kontrak data
├── .github/workflows/
│   └── release.yml             # CI/CD build multi-OS
├── crates/
│   ├── core/                   # omnidb-core (100% reusable, tanpa UI)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── state.rs        # AppState (koneksi aktif, PID lokal, snapshot)
│   │       ├── drivers/        # Trait DatabaseDriver (sqlite, sql, mongo)
│   │       ├── manager/        # Process manager, port check, binary dl, .env parser
│   │       ├── snapshot/       # Auto-snapshot & rollback engine
│   │       ├── migrator/       # sqlparser-rs AST translator & ordered exporter
│   │       ├── engine/         # Cross-DB Live Join (DuckDB / DataFusion)
│   │       ├── diff/           # Local-to-Remote schema diff
│   │       └── security/       # OS Keychain (keyring)
│   ├── native/                 # omnidb-native (Pure Rust UI - egui / eframe)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs         # Entry point + graceful shutdown
│   │       ├── app.rs          # State UI & async channel (mpsc) ke core
│   │       └── views/          # Sidebar, Editor, Table, ERD Canvas, SQL Maker
│   └── server/                 # omnidb-server (Axum HTTP/WS Bridge + Embedded React)
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs         # Bind 127.0.0.1:PORT & serve static React build
│           └── routes/         # REST/WS API endpoints
└── apps/
    └── web/                    # React + TypeScript + Tailwind CSS (WebGUI Mode)
        ├── package.json
        └── src/
            ├── components/     # Sidebar, Monaco Editor, Data Table, React Flow ERD
            ├── services/       # API / WebSocket client ke omnidb-server
            └── App.tsx
```

---

## 4. Tech Stack Utama

| Layer | Teknologi / Crate | Peran |
| :--- | :--- | :--- |
| **Core Engine** | Rust, `tokio`, `serde`, `async-trait` | Runtime async, serialisasi data, trait universal. |
| **SQL Drivers** | `sqlx` | Driver async untuk SQLite, MariaDB/MySQL, PostgreSQL. |
| **NoSQL Driver** | `mongodb` | Driver resmi MongoDB berbasis async/tokio. |
| **Localhost Manager** | `tokio::process`, `reqwest` | Manajemen PID, cek port (`TcpListener`), *on-demand binary downloader*. |
| **Security** | `keyring` | Penyimpanan kredensial terenkripsi di OS Keychain. |
| **SQL Translator** | `sqlparser` | Parsing AST & konversi dialek (MySQL ↔ PostgreSQL/pgAdmin). |
| **Cross-DB Join** | `duckdb` atau `datafusion` | Engine *in-memory* untuk `JOIN` lintas SQL & NoSQL. |
| **Native UI** | `eframe` (`egui`), `egui_extras`, `egui_dock` | Aplikasi desktop 100% Pure Rust. |
| **Web Server Bridge** | `axum`, `tower-http`, `rust-embed` | Expose API lokal & menyisipkan hasil build React ke binary Rust. |
| **Web UI** | React, TypeScript, Tailwind CSS, Monaco Editor, React Flow + Dagre/ELK | Antarmuka WebGUI modern untuk editor, tabel, SQL builder, dan ERD. |

---

## 5. Daftar Fitur Utama (Core + Killer Features)
1. **Universal Connection Manager:** CRUD koneksi lokal & remote (SQLite, MariaDB/MySQL, PostgreSQL, MongoDB) dengan penyimpanan aman via OS Keychain.
2. **Localhost Engine Manager:** Unduh binary DB *on-demand* sesuai OS/arsitektur, deteksi bentrok port otomatis, start/stop 1-klik, dan *graceful shutdown* (anti *zombie process*).
3. **Time-Travel Snapshot ("Git for DB"):** Deteksi query destruktif (`DROP`, `TRUNCATE`, `DELETE` tanpa `WHERE`), *auto-snapshot* sebelum eksekusi, dan *Rollback* instan.
4. **Cross-DB Live Join:** `JOIN` tabel MariaDB/PostgreSQL dengan koleksi MongoDB atau SQLite dalam 1 query.
5. **Project-Aware Auto-Boot:** Membaca file `.env` di folder proyek untuk otomatis menyalakan server DB lokal yang sesuai & menidurkan server proyek lama.
6. **Built-in Safe Data Masking (PII Blur):** Satu tombol menyamarkan kolom sensitif (`email`, `phone`, `nik`, `password`, `token`) di UI saat *share screen*.
7. **Local-to-Remote Schema & Data Diff:** Bandingkan struktur tabel lokal vs staging/production dan *generate* query `ALTER TABLE`.
8. **Auto-Layout Clean ERD:** Baca metadata *foreign key* dan render diagram relasi rapi otomatis (anti-tumpuk) + export PNG/SVG.
9. **No-Code SQL Maker:** Builder visual (*click & drag*) untuk `SELECT`, `JOIN`, `WHERE`, `GROUP BY`, `ORDER BY`, `CREATE TABLE` dengan *real-time SQL preview*.
10. **Smart Cross-Engine Export/Import (Anti-Miss Migration):** Konversi export MySQL/MariaDB agar siap di-import ke PostgreSQL/pgAdmin (`AUTO_INCREMENT` → `SERIAL`/`IDENTITY`, `TINYINT(1)` → `BOOLEAN`, backtick → double quote, urutan aman `CREATE TABLE` → `INSERT DATA` → `INDEX/FK`).

---

## 6. Aturan Emas Eksekusi (Auto-Commit Per-Part)
Setiap developer atau AI coding assistant **wajib** mengikuti siklus berikut:
1. Kerjakan **hanya 1 Part** per siklus.
2. Jalankan perintah **Verifikasi** yang tertulis pada tabel roadmap di bawah.
3. Jika lolos tanpa error, langsung jalankan `git add -A && git commit -m "<pesan commit>"`.
4. Jangan lanjut ke Part berikutnya sebelum Part saat ini ter-commit dengan bersih.

---

## 7. Roadmap Eksekusi & Auto-Commit Per-Part

### Fase 1: Fondasi, Core Engine & UI Dasar Dual-Mode
| Part | Deliverable / Fitur Utama | Verifikasi | Pesan Commit Otomatis |
| :--- | :--- | :--- | :--- |
| **1.1** | Inisialisasi Cargo Workspace (`core`, `native`, `server`) + React app di `apps/web`. | `cargo check --workspace` | `chore: init cargo workspace with core, native, server, and react web app` |
| **1.2** | Buat `trait DatabaseDriver`, `QueryResult` seragam (`drivers/mod.rs`), & `state.rs` di `omnidb-core`. | `cargo check -p omnidb-core` | `feat(core): add universal DatabaseDriver trait and app state` |
| **1.3** | Implementasi driver **SQLite** dengan `sqlx`. | `cargo check -p omnidb-core` | `feat(driver): implement sqlite driver with sqlx` |
| **1.4** | Implementasi driver **MariaDB/MySQL** & **PostgreSQL**. | `cargo check -p omnidb-core` | `feat(driver): implement mariadb and postgres drivers` |
| **1.5** | Implementasi driver **MongoDB** dengan normalisasi output JSON. | `cargo check -p omnidb-core` | `feat(driver): implement mongodb driver with json normalization` |
| **1.6** | Integrasi `keyring` untuk enkripsi kredensial di OS Keychain. | `cargo check -p omnidb-core` | `feat(security): integrate os keyring for connection credentials` |
| **1.7** | Modul **Localhost Manager** (`manager/process.rs`): cek port (`TcpListener`), spawn binary, monitor PID, & *graceful shutdown*. | `cargo check -p omnidb-core` | `feat(local-mgr): add process manager, port check, and graceful shutdown` |
| **1.8** | Modul **Binary Downloader** (`manager/binary.rs`): unduh binary DB *on-demand* sesuai OS/arsitektur. | `cargo check -p omnidb-core` | `feat(local-mgr): add on-demand binary downloader per os` |
| **1.9a** | **Native UI Dasar (`egui`):** Sidebar koneksi, editor query teks, tabel hasil dinamis + toggle PII Blur. | `cargo check -p omnidb-native` | `feat(native): add egui connection sidebar, editor, and data table` |
| **1.9b** | **Web API Bridge (`axum`):** Expose `omnidb-core` ke REST/WebSocket endpoints + static React serving. | `cargo check -p omnidb-server` | `feat(server): add axum api bridge for webgui mode` |
| **1.9c** | **React WebGUI Dasar:** Sidebar koneksi, Monaco Editor, Data Table dinamis, JSON Tree + toggle PII Blur. | `cd apps/web && npm run build` | `feat(web): build react connection sidebar, editor, and data explorer` |

### Fase 2: Productivity & Killer Features
| Part | Deliverable / Fitur Utama | Verifikasi | Pesan Commit Otomatis |
| :--- | :--- | :--- | :--- |
| **2.1** | **Time-Travel Snapshot (Core):** deteksi query destruktif, *auto-snapshot* sebelum eksekusi, & *rollback*. | `cargo check -p omnidb-core` | `feat(snapshot): add auto-snapshot and rollback engine` |
| **2.2a** | **Snapshot UI (Native):** modal peringatan query destruktif & tombol *Rollback* di `egui`. | `cargo check -p omnidb-native` | `feat(native): add snapshot history and rollback controls` |
| **2.2b** | **Snapshot UI (Web):** modal peringatan query destruktif & tombol *Rollback* di React. | `cd apps/web && npm run build` | `feat(web): add snapshot history and rollback controls` |
| **2.3** | **Project-Aware Auto-Boot:** parser `.env` pada folder proyek untuk auto-start DB lokal & *sleep* server lama. | `cargo check -p omnidb-core` | `feat(workspace): add env parser for project-aware auto-boot` |
| **2.4a** | **ERD & SQL Maker (Native):** canvas node/edge custom di `egui` & visual builder. | `cargo check -p omnidb-native` | `feat(native): add erd canvas and visual sql maker` |
| **2.4b** | **ERD & SQL Maker (Web):** React Flow + Dagre/ELK auto-layout (export PNG/SVG) & visual SQL builder. | `cd apps/web && npm run build` | `feat(web): add react flow auto-layout erd and sql builder` |

### Fase 3: Smart Cross-Engine Migrator
| Part | Deliverable / Fitur Utama | Verifikasi | Pesan Commit Otomatis |
| :--- | :--- | :--- | :--- |
| **3.1** | **SQL AST Translator (`migrator/translator.rs`):** konversi dialek & tipe data MySQL → PostgreSQL/pgAdmin via `sqlparser-rs`. | `cargo check -p omnidb-core` | `feat(migrator): add sql ast translator for mysql to postgres` |
| **3.2** | **Ordered Exporter & Importer (`migrator/exporter.rs`):** susun urutan aman `CREATE TABLE` → `INSERT DATA` → `INDEX/FK`. | `cargo check -p omnidb-core` | `feat(migrator): add ordered ddl and data exporter` |

### Fase 4: Extreme Engine & Multi-OS Release
| Part | Deliverable / Fitur Utama | Verifikasi | Pesan Commit Otomatis |
| :--- | :--- | :--- | :--- |
| **4.1** | **Cross-DB Live Join:** integrasi `duckdb` / `datafusion` untuk `JOIN` lintas SQL & NoSQL dalam 1 query. | `cargo check -p omnidb-core` | `feat(engine): add cross-db live join via in-memory engine` |
| **4.2** | **Local-to-Remote Schema Diff:** bandingkan skema lokal vs staging/production & *generate* `ALTER TABLE`. | `cargo check -p omnidb-core` | `feat(diff): add local-to-remote schema diff generator` |
| **4.3** | **CI/CD Multi-Platform:** GitHub Actions (`.github/workflows/release.yml`) untuk rilis `omnidb-native` (Win/Mac/Linux) + bundle `omnidb-server` dengan embedded React. | Cek sintaks YAML | `ci: add github actions for native desktop and embedded web server builds` |

---

## 8. Instruksi Siap Pakai untuk AI Agent
Tempelkan prompt ini saat memulai proyek bersama file `PRD.md`:

> "Baca `PRD.md` dan kerjakan secara berurutan mulai dari **Part 1.1**. Setelah setiap Part selesai:
> 1. Jalankan perintah verifikasi yang tertulis di tabel.
> 2. Jika sukses tanpa error, jalankan `git add -A && git commit -m "<pesan commit dari tabel>"`.
> 3. Laporkan status commit dan lanjutkan ke Part berikutnya. Jika ada error build, perbaiki dulu sebelum melakukan commit."