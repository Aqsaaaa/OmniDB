<p><img src="assets/omnidb-icon.png" alt="OmniDB Logo" width="72" /></p>

# OmniDB v1.0

A high-performance, universal database client and zero-`sudo` localhost engine manager powered by a **shared Rust core** (`omnidb-core`) driving two frontends:

- **Pure Rust Native Desktop App** (`omnidb-native`) built with `egui` / `eframe`
- **Single-Binary WebGUI** (`omnidb-server`) built with `Axum` + `rust-embed` + **React 19** / **TypeScript** / **Tailwind CSS v4**

OmniDB combines SQL & NoSQL exploration, automatic local database bootstrapping, Time-Travel Snapshots ("Git for DB"), visual ERD & SQL building, and privacy-first PII masking—all in a cohesive Material 3 Cobalt Blue interface with **Light/Dark modes** and **100% offline English / Indonesian (`EN` / `ID`) localization**.

---

## Architecture

```mermaid
flowchart TB
    subgraph Clients["Dual Frontends"]
        Native["omnidb-native<br/>Rust egui / eframe<br/>(tokio mpsc channel)"]
        Web["omnidb-server + WebGUI<br/>Axum REST / WebSocket + rust-embed<br/>React 19 · Vite · Monaco · React Flow"]
    end

    subgraph Core["omnidb-core (Shared Rust Engine)"]
        State["AppState<br/>Persistent connections.json (no passwords)"]
        Drivers["Universal Drivers<br/>SQLite · MariaDB · MySQL · PostgreSQL · MongoDB<br/>Multi-statement SQL · Persistent USE"]
        LocalMgr["Local Engine & Process Manager<br/>Zero-sudo auto-boot · Port conflict check · Anti-zombie shutdown"]
        Workspace["Workspace .env Parser<br/>Project-aware auto-boot"]
        Snapshot["Time-Travel Snapshot Engine<br/>Destructive query guard · 1-click rollback"]
        Security["Security & Privacy<br/>OS Keychain (keyring) · Automatic PII masking"]
    end

    Native --> State
    Web --> State
    State --> Drivers
    State --> LocalMgr
    State --> Workspace
    State --> Snapshot
    State --> Security
```

---

## Core Features

### Universal Multi-Engine Drivers
- **Supported engines**: SQLite (in-memory or file), MariaDB, MySQL, PostgreSQL, and MongoDB.
- **Multi-statement SQL execution**: Scripts containing multiple `CREATE TABLE`, `INSERT`, `USE`, and `SELECT` statements run sequentially on a single pooled connection. The splitter safely respects single/double quotes, backticks, `--` / `#` / `/* ... */` comments, and PostgreSQL dollar-quoted blocks (`$$...$$`).
- **Server-level database discovery**: Connecting to MariaDB/MySQL without specifying a database automatically discovers all non-system databases and their tables.
- **Persistent `USE <db>` state**: Switching databases via `USE` in the editor or clicking a database in the sidebar persists across subsequent queries and refreshes the active schema.
- **Fail-fast connection probing**: Direct 8-second connection probes surface real TCP/auth errors (such as `Connection refused`) immediately instead of hiding them behind generic pool timeouts.

### Zero-`sudo` Localhost Engine Manager & Seamless Auto-Boot
- **1-click local startup**: Detects, initializes, starts, and connects local MariaDB, PostgreSQL, MongoDB, and embedded SQLite instances directly under `~/.local/share/omnidb/data/` with no `sudo` required.
- **Automatic recovery on `Connection refused`**: Connecting to a stopped localhost port (`127.0.0.1` / `localhost`) automatically boots the local engine and retries the connection seamlessly (with 1-click recovery buttons surfaced in both Web and Native error banners when manual intervention is needed).
- **Port conflict detection & anti-zombie shutdown**: Scans loopback ports with `TcpListener`, preserves assigned ports across instance reuse, and gracefully terminates/reaps child processes (`SIGTERM` → kill fallback) on app exit or `Ctrl+C`.

### Project-Aware Auto-Boot (`.env` Scanner)
- Scans any project directory for a `.env` file and recognizes:
  - `DATABASE_URL` / `DB_URL` (`postgres://`, `postgresql://`, `mysql://`, `mariadb://`, `mongodb://`, `sqlite:`)
  - `MONGODB_URI` / `MONGO_URL` / `MONGO_URI`
  - Laravel (`DB_CONNECTION`, `DB_HOST`, `DB_PORT`, `DB_DATABASE`, `DB_USERNAME`)
  - `PGHOST` / `PGPORT` / `PGDATABASE` / `PGUSER`
  - `MYSQL_HOST` / `MYSQL_PORT` / `MYSQL_DATABASE` / `MYSQL_USER`
- Switching active projects stops running local services for other engines and boots the target engine automatically. Passwords parsed from `.env` are stripped immediately and never stored or serialized.

### Time-Travel Snapshots ("Git for DB")
- **Automatic destructive query guard**: Intercepts risky SQL statements (`DELETE` without `WHERE`, `TRUNCATE`, `DROP`) with a confirmation modal showing the exact command and recent snapshot history.
- **1-click rollback**: Captures table snapshots before execution (or manually via **Take Snapshot**) and restores captured tables and rows with one click.

### Security, Persistence & Privacy
- **OS Keychain integration**: Passwords are stored securely via the native OS secret service (`keyring` crate) instead of plain text on disk.
- **Persistent connection metadata**: Saved connections persist atomically to `~/.local/share/omnidb/connections.json` (passwords strictly excluded via `#[serde(skip_serializing)]`), surviving restarts across both `omnidb-native` and `omnidb-server`.
- **Automatic PII detection & instant blur**: Detects sensitive columns (such as emails and phone numbers) and masks values cleanly with a single toolbar toggle.

### Auto-Layout ERD & No-Code Visual SQL Maker
- **WebGUI**: Powered by `@xyflow/react` and `@dagrejs/dagre` with custom Cobalt Blue `TableNode` cards (`PK` / `FK` badges), animated foreign-key edges, **Dagre LR / TB** auto-layout, interactive dragging, minimap, and **SVG / PNG export** generated from live node positions.
- **Native Desktop**: Custom `egui::Painter` interactive canvas with draggable entity cards, FK Bezier connectors with arrowheads, automatic FK-depth layout, and **SVG export** (`omnidb-erd.svg`).
- **2-mode Visual SQL Maker**: Real-time SQL preview with **Copy SQL** and **Open in Editor** for both:
  - `SELECT` builder (table picker, clickable column chips, `INNER`/`LEFT JOIN`, `WHERE`, `GROUP BY`, `ORDER BY`, `LIMIT`)
  - `CREATE TABLE` builder (table name + dynamic add/remove columns with `PK` and `NOT NULL`)

---

## UI & Design System Showcase

### Workspace Layout

```text
+----+---------------------------+-------------------------------------------------------+
| OD | Universal Connections [+] | Query Editor & Data Explorer    test :3306 [EN][Light]|
|    |                           +-------------------------------------------------------+
| >_ | +-----------------------+ | [Run Query] [Format SQL] [Take Snapshot]  [PII Blur]  |
|    | | test (MariaDB :3306)  | +-------------------------------------------------------+
| [] | | [Disconnect]    [Del] | | 1  SELECT * FROM penjualan LIMIT 25;                  |
|    | | Databases             | |    (Monaco Editor / Native Code Editor)               |
| -< | | v omnidb (4)          | +-------------------------------------------------------+
|    | |   * penjualan (4c)    | | [Data Table (3)] [JSON Tree] [Snapshot History]       |
| <> | |     pelanggan (4c)    | | +------------+--------------+----------+------------+ |
|    | |     produk (4c)       | | | id ▲       | id_pelanggan | tanggal  | total      | |
|    | | > db_penjualan (1)    | | +------------+--------------+----------+------------+ |
|    | +-----------------------+ | | 1          | 1            | NULL     | NULL       | |
| ?? |                           | +------------+--------------+----------+------------+ |
|    |                           | [Scrollable Error Console — docked at bottom]         |
+----+---------------------------+-------------------------------------------------------+
 Icon   Collapsible Tree Drawer    Main Workspace Panel (Toolbar · Editor · Grid · Logs)
 Rail    (Server -> DB -> Table)
```

### Design Tokens & Localization

Built around a crisp **Material 3 Cobalt Blue** tonal palette with instant **Light / Dark** switching and **100% offline `EN` / `ID` i18n**:

| Token | Light Mode | Dark Mode | Purpose |
| --- | --- | --- | --- |
| Primary | `#0037b0` | `#2563eb` | Primary CTAs, active tabs, selected table accent |
| Surface | `#f7f9fb` | `#0f141c` | Application canvas background |
| Surface Lowest | `#ffffff` | `#151b26` | Cards, data grid, modals, header |
| Surface Low | `#f2f4f6` | `#1b2230` | Contextual sidebar drawer, table headers |
| Outline Variant | `#c4c5d7` | `#313d54` | Crisp 1px hairlines and dividers |
| Success | `#15803d` | `#22c55e` | Connected indicators, status badges, keychain notice |
| Warning | `#b45309` | `#f59e0b` | Snapshot banners, FK badges, PII blur active |
| Error | `#ba1a1a` | `#f87171` | Destructive SQL badges, bottom error console |

Typography uses `Space Grotesk` (headings), `Geist` (UI copy), and `Space Mono` / monospace (SQL, identifiers, tabular numbers).

### Screen-by-Screen Highlights

1. **Query Editor & Data Explorer**
   - Nested **Server → Database dropdown → Tables** sidebar tree showing table counts per database, expanding/collapsing inline, and clearly highlighting the active table (`selectedTable`) in Cobalt Blue.
   - Code editor with `Ctrl+Enter` / `F5` execution, basic SQL formatting, and instant JSON mode when connected to MongoDB.
   - **Full-width sortable data table**: columns auto-size from content, expand cleanly to fill the viewport without manual drag-resizing, scroll horizontally when wide, and sort `ASC` / `DESC` (`▲` / `▼`, `NULL` always last, numeric-aware) when clicking any header.
   - Tabbed output for **Data Table**, **JSON Tree**, and **Snapshot History**.
   - **Scrollable bottom error console**: keeps long SQL/connection errors out of the way below the workspace with dismiss (`×`) and 1-click localhost recovery controls.

   | WebGUI (React) | Native Desktop (egui) |
   | --- | --- |
   | ![Query Editor WebGUI](docs/screenshots/web-query-editor.png) | ![Query Editor Native](docs/screenshots/native-query-editor.png) |

2. **Localhost Engine Manager**
   - Live engine status cards for PostgreSQL, MariaDB, MongoDB, and SQLite showing installed binary path, PID, port availability, and 1-click **Start & Connect** / **Stop** controls.
   - Contextual **Project Auto-Boot (`.env`)** sidebar to scan project paths and switch active database instances with one click.

   | WebGUI (React) | Native Desktop (egui) |
   | --- | --- |
   | ![Localhost Engine Manager WebGUI](docs/screenshots/web-localhost-manager.png) | ![Localhost Engine Manager Native](docs/screenshots/native-localhost-manager.png) |

3. **Auto-Layout ERD & Visual SQL Maker**
   - Toggleable **Dagre LR / TB** layout (Web), draggable entity cards, FK connector lines, SVG/PNG export, and real-time `SELECT` / `CREATE TABLE` visual builder.

   | WebGUI (React Flow + Dagre) | Native Desktop (egui::Painter) |
   | --- | --- |
   | ![ERD & SQL Maker WebGUI](docs/screenshots/web-erd-sql-maker.png) | ![ERD & SQL Maker Native](docs/screenshots/native-erd-sql-maker.png) |

4. **Cross-Engine Migrator & Schema Diff**
   - Workspace shell for MySQL/MariaDB → PostgreSQL dialect conversion previews, ordered export pipeline view, and local-to-remote schema diff output. *(Full automated AST translation and live remote diff execution are planned for Phase 3.)*

   | WebGUI (React) | Native Desktop (egui) |
   | --- | --- |
   | ![Cross-Engine Migrator WebGUI](docs/screenshots/web-migrator-diff.png) | ![Cross-Engine Migrator Native](docs/screenshots/native-migrator-diff.png) |

5. **Security & Safety Modals**
   - **Add Connection Modal**: Driver picker, connection test button (`POST /api/connections/test`), OS Keychain notice, and inline 1-click local engine auto-start on `Connection refused`.
   - **Destructive Query Modal**: Displays the flagged statement badge (`DELETE WITHOUT WHERE`, `TRUNCATE TABLE`, `DROP OBJECT`), prepares an automatic snapshot, and offers instant rollback to previous snapshots.

   | Add Connection (OS Keychain) | Destructive Query Guard & Rollback |
   | --- | --- |
   | ![Add Connection Modal](docs/screenshots/modal-connection-keychain.png) | ![Destructive Query Modal](docs/screenshots/modal-destructive-rollback.png) |

---

## Quick Start

### Prerequisites
- **Rust** (`rustup` / `cargo`, edition 2021)
- **Node.js 20+** and `npm` (for building the WebGUI bundle embedded in `omnidb-server`)
- Optional local database binaries if you want zero-`sudo` auto-boot: `mariadbd` + `mariadb-install-db`, `postgres` + `initdb`, and/or `mongod` (SQLite is fully embedded via `sqlx`)

### 1. Run the Single-Binary WebGUI (`omnidb-server`)

```bash
# Build the React frontend (embedded into the Rust binary via rust-embed)
cd apps/web && npm install && npm run build && cd ../..

# Start the local server (default: http://127.0.0.1:7878)
cargo run -p omnidb-server
```

To change the listening port:

```bash
OMNIDB_PORT=8080 cargo run -p omnidb-server
```

### 2. Run the Native Desktop App (`omnidb-native`)

```bash
cargo run -p omnidb-native
```

### 3. Web Frontend Dev Mode (Hot Reload)

Run `cargo run -p omnidb-server` in one terminal and Vite in another:

```bash
cd apps/web && npm run dev
```

CORS is preconfigured for `http://localhost:5173` and `http://127.0.0.1:5173`.

### 4. Run Tests

```bash
cargo check --workspace
cargo test -p omnidb-core
```

> Local MariaDB and PostgreSQL end-to-end tests run automatically when their binaries are installed on the host and skip gracefully otherwise.

---

## Project Structure

```text
OmniDB/
├── apps/web/                     # React 19 + TypeScript + Tailwind v4 WebGUI
│   └── src/
│       ├── components/           # Sidebar, QueryEditor, DataTable, ErdSqlMakerView, Modals
│       ├── services/api.ts       # Typed REST & WebSocket client
│       ├── i18n.ts               # Offline EN / ID dictionaries
│       └── utils/pii.ts          # Client-side PII masking & destructive SQL detection
├── crates/
│   ├── core/                     # Shared engine (omnidb-core)
│   │   └── src/
│   │       ├── drivers/          # sqlite, mysql/mariadb, postgres, mongo + SQL splitter
│   │       ├── manager/          # local_engine, process, binary, workspace (.env)
│   │       ├── security/         # keyring & PII detection
│   │       ├── snapshot/         # Time-Travel Snapshot & rollback engine
│   │       └── state.rs          # AppState, auto-boot on connect, connections.json persistence
│   ├── server/                   # Axum REST/WS server + rust-embed static bundle
│   └── native/                   # Pure Rust egui / eframe desktop client
├── docs/
│   └── screenshots/              # UI showcase previews (WebGUI, Native, Modals)
├── packaging/                    # Linux (.deb/.rpm/.tar.gz), Windows (WiX MSI), macOS (Info.plist)
└── .github/workflows/            # CI check & multi-platform release installer CD
```

---

## REST & WebSocket API (`omnidb-server`)

| Method | Endpoint | Description |
| --- | --- | --- |
| `GET` | `/api/health` | Health check and version |
| `GET` | `/api/connections` | List saved connections and active IDs |
| `POST` | `/api/connections` | Save a connection (password moved to OS Keychain) |
| `POST` | `/api/connections/test` | Non-destructive connection probe |
| `DELETE` | `/api/connections/{id}` | Remove connection and stored secret |
| `POST` | `/api/connections/{id}/connect` | Connect (auto-boots stopped local DB on `Connection refused`) |
| `POST` | `/api/connections/{id}/disconnect` | Close active connection |
| `GET` | `/api/connections/{id}/schema` | List databases, tables, columns, and foreign keys |
| `POST` | `/api/connections/{id}/query` | Execute SQL/MongoDB query (supports multi-statement, `pii_blur`, `auto_snapshot`) |
| `GET` | `/api/snapshots` | List snapshots (optional `?connection_id=`) |
| `POST` | `/api/connections/{id}/snapshots` | Capture a manual snapshot |
| `POST` | `/api/connections/{id}/snapshots/{snap_id}/rollback` | Restore a captured snapshot |
| `GET` | `/api/local/engines` | Detect installed local engines, ports, and running PIDs |
| `GET` | `/api/local/services` | List managed child processes |
| `POST` | `/api/local/start` | Initialize, start, and optionally connect a local engine |
| `POST` | `/api/local/stop/{id}` | Gracefully stop and reap a managed service |
| `GET` | `/api/workspace/projects` | List scanned `.env` projects |
| `POST` | `/api/workspace/scan` | Scan a project directory's `.env` file |
| `POST` | `/api/workspace/activate` | Sleep other local services and boot the project's DB |
| `GET` | `/api/ws` | WebSocket endpoint for `ping` and live queries |

---

## Installers & CI/CD Releases

Automated GitHub Actions workflows live in `.github/workflows/`:

- **`ci.yml`**: Runs on pushes and pull requests to `main` — builds `apps/web`, runs `cargo check --workspace`, and executes `cargo test -p omnidb-core`.
- **`release.yml`**: Triggers on version tags (e.g. `v1.0.0`) or manual `workflow_dispatch`, builds release binaries for all platforms, packages installers, generates `SHA256SUMS.txt`, and publishes a GitHub Release:
  - **Linux (`x86_64`)**: `.deb`, `.rpm`, and portable `.tar.gz` (with `install.sh` + `.desktop` entry)
  - **Windows (`x86_64`)**: WiX v4 MSI installer (`-windows-x86_64.msi`, non-admin per-user) and portable `.zip`
  - **macOS (`arm64`)**: `OmniDB.app` packaged as `.dmg` and portable `.tar.gz`

To publish the `v1.0.0` release:

```bash
git tag v1.0.0
git push origin main v1.0.0
```

---

## Roadmap

- [x] **Phase 1**: Shared Rust core (`omnidb-core`), universal drivers (SQLite, MariaDB, MySQL, PostgreSQL, MongoDB), OS Keychain, PII masking, Localhost Process Manager, dual Native & Web frontends, Light/Dark mode, and offline `EN`/`ID` i18n
- [x] **Phase 2**: Time-Travel Snapshots & rollback, `.env` Project-Aware Auto-Boot, Native `egui::Painter` ERD & SQL Maker, Web React Flow + Dagre ERD & Visual SQL Builder
- [x] **Usability Improvements**: Zero-`sudo` auto-boot on `Connection refused`, persistent `connections.json`, multi-statement SQL execution, server-level database discovery with persistent `USE`, nested **Server → Database → Table** sidebar tree, full-width sortable data table, and scrollable bottom error console
- [ ] **Phase 3**: Embedded DuckDB cross-database live joins, full SQL AST cross-engine migrator (`sqlparser-rs`), live local-to-remote schema diff generator, and disk-persisted `zstd` snapshot compression

