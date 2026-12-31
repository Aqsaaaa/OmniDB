export type Locale = "id" | "en";

const LOCALE_KEY = "omnidb-locale";

export function loadLocale(): Locale {
  try {
    const saved = window.localStorage.getItem(LOCALE_KEY);
    if (saved === "id" || saved === "en") return saved;
  } catch {
    // ignore storage errors
  }
  return "id";
}

export function saveLocale(locale: Locale): void {
  try {
    window.localStorage.setItem(LOCALE_KEY, locale);
  } catch {
    // ignore storage errors
  }
}

export interface Dictionary {
  nav: {
    query: string;
    localhost: string;
    erd: string;
    migrator: string;
    keychain: string;
    lightMode: string;
    darkMode: string;
  };
  header: {
    snapshots: (count: number) => string;
    noActiveConn: string;
    demoSqlite: string;
  };
  sidebar: {
    universalConnections: string;
    addConnection: string;
    connected: string;
    connect: string;
    disconnect: string;
    deleteConn: string;
    tablesLabel: (name: string) => string;
    noConnections: string;
    noTables: string;
    connectToBrowse: string;
    projectAutoBoot: string;
    autoBootDesc: string;
    statusActive: string;
    statusSleep: string;
    scanPathPlaceholder: string;
    scanEnvBtn: string;
    scanning: string;
    noProjects: string;
    projectActivated: (name: string) => string;
    schemaRelations: string;
    detectedFks: string;
    migrationPipeline: string;
    pipeExport: string;
    pipeDiff: string;
    safeExportOrder: string;
  };
  query: {
    run: string;
    running: string;
    formatSql: string;
    takeSnapshot: string;
    duckDbBadge: string;
    piiActive: string;
    piiInactive: string;
    snapshotReady: (id: string) => string;
    snapshotDesc: (table: string) => string;
    instantRollback: string;
    tabTable: (count: number) => string;
    tabJson: string;
    tabSnapshots: string;
    rowsUnit: string;
    affectedUnit: string;
    emptyPrompt: string;
    emptyDemoHint: string;
    stmtSuccess: string;
    copyCsv: string;
    copyJson: string;
    copied: string;
    snapshotCreated: (id: string) => string;
    rolledBack: (id: string) => string;
    noSnapshots: string;
    dialectSub: string;
  };
  localhost: {
    heading: string;
    subtitle: string;
    scanPorts: string;
    downloadNew: string;
    active: string;
    sleeping: string;
    portConflict: string;
    ready: string;
    restart: string;
    stop: string;
    start: string;
    useAltPort: (port: number) => string;
    openDbFile: string;
    catalogTitle: string;
    colEngine: string;
    colVersion: string;
    colSize: string;
    colStatus: string;
    colAction: string;
    download: string;
    downloading: string;
    installedValid: string;
    availableDownload: string;
    portsScannedMsg: string;
    liveServices: string;
    noLiveServices: string;
    freePort: string;
    embeddedDesc: string;
    startAndConnect: string;
    startingEngine: string;
    notInstalled: string;
    portBusy: string;
    openInQuery: string;
    downloadAndInstall: string;
    installing: string;
    extracting: string;
    logConsoleTitle: string;
    clearLogs: string;
    noLogsYet: string;
  };
  erd: {
    autoLayout: string;
    layoutLr: string;
    layoutTb: string;
    exportSvg: string;
    exportPng: string;
    stats: (entities: number, fks: number) => string;
    builderTitle: string;
    previewTitle: string;
    dialectLabel: string;
    copySql: string;
    openInEditor: string;
    copiedSql: string;
    modeSelect: string;
    modeCreate: string;
    selectCols: string;
    joinClause: string;
    whereClause: string;
    groupByClause: string;
    orderByClause: string;
    limitClause: string;
    tableName: string;
    addColumn: string;
    includeJoin: string;
    noEntities: string;
  };
  migrator: {
    source: string;
    targetAntiMiss: string;
    exportOrderedSql: string;
    translateAst: string;
    astTitle: string;
    colRule: string;
    colMysql: string;
    colPg: string;
    rulePk: string;
    ruleBool: string;
    ruleQuote: string;
    ruleDatetime: string;
    inputSqlLabel: string;
    outputSqlLabel: string;
    diffTitle: string;
    diffDesc: string;
    generateAlter: string;
    openInEditor: string;
    copyDiff: string;
    copiedDiff: string;
    exportedNotice: string;
  };
  connModal: {
    title: string;
    subtitle: string;
    chooseDriver: string;
    nameLabel: string;
    hostLabel: string;
    portLabel: string;
    filePathLabel: string;
    userLabel: string;
    passLabel: string;
    dbLabel: string;
    uriLabel: string;
    securityNotice: string;
    testBtn: string;
    testingBtn: string;
    testOk: string;
    autoStartPrompt: (engine: string) => string;
    autoStartBtn: (engine: string) => string;
    startingBtn: string;
    cancel: string;
    saveKeychain: string;
  };
  destructiveModal: {
    title: string;
    subtitle: string;
    commandLabel: (conn: string) => string;
    impactWarning: string;
    autoSnapTitle: (id: string) => string;
    autoSnapMeta: string;
    autoEnabled: string;
    recentHistory: (conn: string) => string;
    rollback: string;
    cancel: string;
    createAndRun: string;
    deleteNoWhere: string;
    truncateBadge: string;
    dropBadge: string;
  };
}

export const TRANSLATIONS: Record<Locale, Dictionary> = {
  id: {
    nav: {
      query: "Query Editor & Data Explorer",
      localhost: "Localhost Engine Manager",
      erd: "Auto-Layout ERD & SQL Maker",
      migrator: "Cross-Engine Migrator & Diff",
      keychain: "OS Keychain & Keamanan",
      lightMode: "Terang",
      darkMode: "Gelap",
    },
    header: {
      snapshots: (n) => `${n} Snapshot`,
      noActiveConn: "belum terhubung",
      demoSqlite: "Demo SQLite",
    },
    sidebar: {
      universalConnections: "Koneksi Universal",
      addConnection: "Tambah koneksi baru",
      connected: "Terhubung",
      connect: "Hubungkan",
      disconnect: "Putuskan",
      deleteConn: "Hapus",
      tablesLabel: (name) => `Tabel (${name})`,
      noConnections: "Belum ada koneksi. Klik + atau Demo SQLite.",
      noTables: "Belum ada tabel di koneksi ini.",
      connectToBrowse: "Hubungkan koneksi untuk melihat tabel.",
      projectAutoBoot: "Project Auto-Boot",
      autoBootDesc:
        "Otomatis menyalakan DB proyek aktif dan menidurkan instance proyek lama.",
      statusActive: "Aktif",
      statusSleep: "Tidur",
      scanPathPlaceholder: "/path/ke/proyek",
      scanEnvBtn: "Pindai .env",
      scanning: "Memindai...",
      noProjects: "Belum ada proyek dipindai. Masukkan path folder berisi .env.",
      projectActivated: (name) => `Proyek ${name} aktif & DB lokal berjalan.`,
      schemaRelations: "Skema & Relasi",
      detectedFks: "Foreign Key Terdeteksi",
      migrationPipeline: "Pipeline Migrasi",
      pipeExport: "1. Smart Cross-Engine Export",
      pipeDiff: "2. Local-to-Remote Schema Diff",
      safeExportOrder: "Urutan Ekspor Aman",
    },
    query: {
      run: "Jalankan Query",
      running: "Menjalankan...",
      formatSql: "Format SQL",
      takeSnapshot: "Ambil Snapshot",
      duckDbBadge: "Cross-DB Live Join (DuckDB)",
      piiActive: "PII Blur: Aktif",
      piiInactive: "PII Blur: Nonaktif",
      snapshotReady: (id) => `Time-Travel Snapshot #${id} Siap`,
      snapshotDesc: (table) =>
        `Auto-snapshot dibuat sebelum eksekusi DELETE / TRUNCATE terakhir pada ${table}.`,
      instantRollback: "Rollback Instan",
      tabTable: (n) => `Data Table (${n})`,
      tabJson: "JSON Tree",
      tabSnapshots: "Riwayat Snapshot",
      rowsUnit: "baris",
      affectedUnit: "terdampak",
      emptyPrompt: "Jalankan query (Ctrl+Enter) untuk melihat hasil.",
      emptyDemoHint:
        "Belum terhubung ke database. Klik Demo SQLite untuk mencoba langsung dengan data contoh & kolom PII.",
      stmtSuccess: "Statement berhasil dijalankan.",
      copyCsv: "Salin CSV",
      copyJson: "Salin JSON",
      copied: "Tersalin!",
      snapshotCreated: (id) => `Snapshot #${id} tersimpan.`,
      rolledBack: (id) => `Rollback ke snapshot #${id} disimulasikan.`,
      noSnapshots: "Belum ada snapshot tersimpan.",
      dialectSub: "SQL / MongoDB via omnidb-core",
    },
    localhost: {
      heading: "Instance Server Lokal",
      subtitle:
        "Kelola PID, cek bentrok port via TcpListener, dan graceful shutdown anti-zombie process.",
      scanPorts: "Pindai Port",
      downloadNew: "Unduh Binary Baru",
      active: "Aktif",
      sleeping: "Tidur",
      portConflict: "Bentrok Port",
      ready: "Siap",
      restart: "Restart",
      stop: "Hentikan",
      start: "Nyalakan",
      useAltPort: (p) => `Pakai Port ${p}`,
      openDbFile: "Buka File .db",
      catalogTitle: "Katalog Binary On-Demand (linux-x86_64)",
      colEngine: "Engine",
      colVersion: "Versi",
      colSize: "Ukuran",
      colStatus: "Status",
      colAction: "Aksi",
      download: "Unduh",
      downloading: "Mengunduh...",
      installedValid: "Terpasang • SHA-256 Valid",
      availableDownload: "Tersedia untuk diunduh",
      portsScannedMsg: "Pemindaian port selesai: 1 konflik terdeteksi (27017).",
      liveServices: "Layanan Aktif (ProcessManager)",
      noLiveServices: "Belum ada child process aktif yang dijalankan server.",
      freePort: "Port Bebas",
      embeddedDesc: "Berjalan langsung di dalam engine sqlx tanpa daemon terpisah.",
      startAndConnect: "Nyalakan & Hubungkan",
      startingEngine: "Menyalakan...",
      notInstalled: "Belum Terpasang",
      portBusy: "Port Dipakai",
      openInQuery: "Buka di Query Editor",
      downloadAndInstall: "Download & Install",
      installing: "Mengunduh...",
      extracting: "Mengekstrak...",
      logConsoleTitle: "Log Console (Download & Engine)",
      clearLogs: "Bersihkan Log",
      noLogsYet: "Belum ada aktivitas download atau engine.",
    },
    erd: {
      autoLayout: "Auto-Layout Rapi (Dagre)",
      layoutLr: "Dagre LR",
      layoutTb: "Dagre TB",
      exportSvg: "Export SVG",
      exportPng: "Export PNG",
      stats: (e, f) => `Anti-tumpuk aktif • ${e} Entitas • ${f} Relasi FK`,
      builderTitle: "No-Code SQL Builder",
      previewTitle: "Real-Time SQL Preview",
      dialectLabel: "PostgreSQL Dialect",
      copySql: "Salin SQL",
      openInEditor: "Buka di Editor",
      copiedSql: "SQL disalin!",
      modeSelect: "SELECT",
      modeCreate: "CREATE TABLE",
      selectCols: "SELECT",
      joinClause: "JOIN",
      whereClause: "WHERE",
      groupByClause: "GROUP BY",
      orderByClause: "ORDER BY",
      limitClause: "LIMIT",
      tableName: "Nama Tabel",
      addColumn: "+ Kolom",
      includeJoin: "Sertakan Relasi FK",
      noEntities: "Tidak ada tabel untuk ditampilkan.",
    },
    migrator: {
      source: "Sumber",
      targetAntiMiss: "Target (Anti-Miss)",
      exportOrderedSql: "Export .SQL Terurut",
      translateAst: "Terjemahkan AST",
      astTitle: "Hasil Terjemahan SQL AST (sqlparser-rs)",
      colRule: "Aturan",
      colMysql: "Dialek MySQL / MariaDB",
      colPg: "Output PostgreSQL / pgAdmin",
      rulePk: "Primary Key Auto",
      ruleBool: "Tipe Boolean",
      ruleQuote: "Identifier Quote",
      ruleDatetime: "Tipe Timestamp",
      inputSqlLabel: "Input MySQL / MariaDB DDL",
      outputSqlLabel: "Output PostgreSQL / pgAdmin",
      diffTitle: "Local-to-Remote Schema Diff",
      diffDesc:
        "Perbandingan skema pg_prod_local (Lokal) vs staging_ap_southeast (Remote).",
      generateAlter: "Generate ALTER TABLE",
      openInEditor: "Buka di Editor",
      copyDiff: "Salin ALTER",
      copiedDiff: "Tersalin!",
      exportedNotice: "File migrasi .sql terurut telah diunduh.",
    },
    connModal: {
      title: "Tambah Koneksi Database",
      subtitle:
        "Kredensial dienkripsi dan disimpan langsung di OS Keychain (keyring).",
      chooseDriver: "Pilih Driver Engine",
      nameLabel: "Nama Koneksi",
      hostLabel: "Host / IP",
      portLabel: "Port",
      filePathLabel: "Path File SQLite",
      userLabel: "Username",
      passLabel: "Password (OS Keychain)",
      dbLabel: "Database",
      uriLabel: "URI (opsional)",
      securityNotice:
        "Password tidak pernah ditulis dalam plain-text ke disk; disimpan via crate keyring.",
      testBtn: "Uji Koneksi",
      testingBtn: "Menguji...",
      testOk: "Koneksi berhasil & terverifikasi!",
      autoStartPrompt: (engine) =>
        `Server ${engine} lokal belum berjalan di localhost. Nyalakan otomatis tanpa sudo?`,
      autoStartBtn: (engine) => `Nyalakan ${engine} Lokal & Hubungkan (1-Klik)`,
      startingBtn: "Menyalakan...",
      cancel: "Batal",
      saveKeychain: "Simpan ke Keychain",
    },
    destructiveModal: {
      title: "Query Destruktif Terdeteksi",
      subtitle:
        'Time-Travel Snapshot ("Git for DB") melindungi data sebelum eksekusi.',
      commandLabel: (conn) => `Perintah yang akan dijalankan pada ${conn}:`,
      impactWarning:
        "Query ini berisiko menghapus atau mengubah data permanen jika dijalankan tanpa snapshot.",
      autoSnapTitle: (id) => `Auto-Snapshot #${id} Siap Dibuat`,
      autoSnapMeta: "Estimasi ukuran: 6.4 MB • Kompresi zstd • Rollback 1-klik",
      autoEnabled: "Aktif Otomatis",
      recentHistory: (conn) => `Riwayat Snapshot Terakhir (${conn})`,
      rollback: "Rollback",
      cancel: "Batalkan Query",
      createAndRun: "Buat Snapshot & Jalankan",
      deleteNoWhere: "DELETE TANPA WHERE",
      truncateBadge: "TRUNCATE TABLE",
      dropBadge: "DROP OBJECT",
    },
  },
  en: {
    nav: {
      query: "Query Editor & Data Explorer",
      localhost: "Localhost Engine Manager",
      erd: "Auto-Layout ERD & SQL Maker",
      migrator: "Cross-Engine Migrator & Diff",
      keychain: "OS Keychain & Security",
      lightMode: "Light",
      darkMode: "Dark",
    },
    header: {
      snapshots: (n) => `${n} Snapshots`,
      noActiveConn: "disconnected",
      demoSqlite: "Demo SQLite",
    },
    sidebar: {
      universalConnections: "Universal Connections",
      addConnection: "Add new connection",
      connected: "Connected",
      connect: "Connect",
      disconnect: "Disconnect",
      deleteConn: "Delete",
      tablesLabel: (name) => `Tables (${name})`,
      noConnections: "No connections yet. Click + or Demo SQLite.",
      noTables: "No tables in this connection.",
      connectToBrowse: "Connect to browse tables.",
      projectAutoBoot: "Project Auto-Boot",
      autoBootDesc:
        "Automatically starts the active project DB and puts older instances to sleep.",
      statusActive: "Active",
      statusSleep: "Sleeping",
      scanPathPlaceholder: "/path/to/project",
      scanEnvBtn: "Scan .env",
      scanning: "Scanning...",
      noProjects: "No projects scanned yet. Enter a folder path containing .env.",
      projectActivated: (name) => `Project ${name} active & local DB running.`,
      schemaRelations: "Schema & Relations",
      detectedFks: "Detected Foreign Keys",
      migrationPipeline: "Migration Pipeline",
      pipeExport: "1. Smart Cross-Engine Export",
      pipeDiff: "2. Local-to-Remote Schema Diff",
      safeExportOrder: "Safe Export Order",
    },
    query: {
      run: "Run Query",
      running: "Running...",
      formatSql: "Format SQL",
      takeSnapshot: "Take Snapshot",
      duckDbBadge: "Cross-DB Live Join (DuckDB)",
      piiActive: "PII Blur: On",
      piiInactive: "PII Blur: Off",
      snapshotReady: (id) => `Time-Travel Snapshot #${id} Ready`,
      snapshotDesc: (table) =>
        `Auto-snapshot captured before the last DELETE / TRUNCATE on ${table}.`,
      instantRollback: "Instant Rollback",
      tabTable: (n) => `Data Table (${n})`,
      tabJson: "JSON Tree",
      tabSnapshots: "Snapshot History",
      rowsUnit: "rows",
      affectedUnit: "affected",
      emptyPrompt: "Run a query (Ctrl+Enter) to inspect results.",
      emptyDemoHint:
        "No active database connection yet. Click Demo SQLite to explore with sample tables & PII columns.",
      stmtSuccess: "Statement executed successfully.",
      copyCsv: "Copy CSV",
      copyJson: "Copy JSON",
      copied: "Copied!",
      snapshotCreated: (id) => `Snapshot #${id} saved.`,
      rolledBack: (id) => `Rollback to snapshot #${id} simulated.`,
      noSnapshots: "No snapshots saved yet.",
      dialectSub: "SQL / MongoDB via omnidb-core",
    },
    localhost: {
      heading: "Local Server Instances",
      subtitle:
        "Manage PIDs, detect port conflicts via TcpListener, and prevent zombie processes on shutdown.",
      scanPorts: "Scan Ports",
      downloadNew: "Download New Binary",
      active: "Active",
      sleeping: "Sleeping",
      portConflict: "Port Conflict",
      ready: "Ready",
      restart: "Restart",
      stop: "Stop",
      start: "Start",
      useAltPort: (p) => `Use Port ${p}`,
      openDbFile: "Open .db File",
      catalogTitle: "On-Demand Binary Catalog (linux-x86_64)",
      colEngine: "Engine",
      colVersion: "Version",
      colSize: "Size",
      colStatus: "Status",
      colAction: "Action",
      download: "Download",
      downloading: "Downloading...",
      installedValid: "Installed • SHA-256 Valid",
      availableDownload: "Available to download",
      portsScannedMsg: "Port scan finished: 1 conflict detected (27017).",
      liveServices: "Live Managed Processes (ProcessManager)",
      noLiveServices: "No active child processes spawned by the server yet.",
      freePort: "Port Free",
      embeddedDesc: "Runs directly inside the sqlx engine with no separate daemon.",
      startAndConnect: "Start & Connect",
      startingEngine: "Starting...",
      notInstalled: "Not Installed",
      portBusy: "Port In Use",
      openInQuery: "Open in Query Editor",
      downloadAndInstall: "Download & Install",
      installing: "Downloading...",
      extracting: "Extracting...",
      logConsoleTitle: "Log Console (Download & Engine)",
      clearLogs: "Clear Logs",
      noLogsYet: "No download or engine activity yet.",
    },
    erd: {
      autoLayout: "Auto-Layout (Dagre)",
      layoutLr: "Dagre LR",
      layoutTb: "Dagre TB",
      exportSvg: "Export SVG",
      exportPng: "Export PNG",
      stats: (e, f) => `Anti-overlap active • ${e} Entities • ${f} FK Relations`,
      builderTitle: "No-Code SQL Builder",
      previewTitle: "Real-Time SQL Preview",
      dialectLabel: "PostgreSQL Dialect",
      copySql: "Copy SQL",
      openInEditor: "Open in Editor",
      copiedSql: "SQL copied!",
      modeSelect: "SELECT",
      modeCreate: "CREATE TABLE",
      selectCols: "SELECT",
      joinClause: "JOIN",
      whereClause: "WHERE",
      groupByClause: "GROUP BY",
      orderByClause: "ORDER BY",
      limitClause: "LIMIT",
      tableName: "Table Name",
      addColumn: "+ Column",
      includeJoin: "Include FK Join",
      noEntities: "No tables available to render.",
    },
    migrator: {
      source: "Source",
      targetAntiMiss: "Target (Anti-Miss)",
      exportOrderedSql: "Export Ordered .SQL",
      translateAst: "Translate AST",
      astTitle: "SQL AST Translation Result (sqlparser-rs)",
      colRule: "Rule",
      colMysql: "MySQL / MariaDB Dialect",
      colPg: "PostgreSQL / pgAdmin Output",
      rulePk: "Auto Primary Key",
      ruleBool: "Boolean Type",
      ruleQuote: "Identifier Quote",
      ruleDatetime: "Timestamp Type",
      inputSqlLabel: "Input MySQL / MariaDB DDL",
      outputSqlLabel: "Output PostgreSQL / pgAdmin",
      diffTitle: "Local-to-Remote Schema Diff",
      diffDesc:
        "Schema comparison between pg_prod_local (Local) and staging_ap_southeast (Remote).",
      generateAlter: "Generate ALTER TABLE",
      openInEditor: "Open in Editor",
      copyDiff: "Copy ALTER",
      copiedDiff: "Copied!",
      exportedNotice: "Ordered .sql migration file downloaded.",
    },
    connModal: {
      title: "Add Database Connection",
      subtitle:
        "Credentials are encrypted and stored directly in your OS Keychain (keyring).",
      chooseDriver: "Select Engine Driver",
      nameLabel: "Connection Name",
      hostLabel: "Host / IP",
      portLabel: "Port",
      filePathLabel: "SQLite File Path",
      userLabel: "Username",
      passLabel: "Password (OS Keychain)",
      dbLabel: "Database",
      uriLabel: "URI (optional)",
      securityNotice:
        "Passwords are never written to disk in plain text; stored via the keyring crate.",
      testBtn: "Test Connection",
      testingBtn: "Testing...",
      testOk: "Connection succeeded & verified!",
      autoStartPrompt: (engine) =>
        `Local ${engine} server is not running. Start it automatically without sudo?`,
      autoStartBtn: (engine) => `Start Local ${engine} & Connect (1-Click)`,
      startingBtn: "Starting...",
      cancel: "Cancel",
      saveKeychain: "Save to Keychain",
    },
    destructiveModal: {
      title: "Destructive Query Detected",
      subtitle:
        'Time-Travel Snapshot ("Git for DB") protects your data before execution.',
      commandLabel: (conn) => `Statement about to execute on ${conn}:`,
      impactWarning:
        "This statement may permanently delete or alter data if run without a snapshot.",
      autoSnapTitle: (id) => `Auto-Snapshot #${id} Ready`,
      autoSnapMeta: "Estimated size: 6.4 MB • zstd compression • 1-click rollback",
      autoEnabled: "Auto Enabled",
      recentHistory: (conn) => `Recent Snapshot History (${conn})`,
      rollback: "Rollback",
      cancel: "Cancel Query",
      createAndRun: "Create Snapshot & Run",
      deleteNoWhere: "DELETE WITHOUT WHERE",
      truncateBadge: "TRUNCATE TABLE",
      dropBadge: "DROP OBJECT",
    },
  },
};

