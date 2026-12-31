use std::collections::{HashMap, HashSet};

use eframe::egui;
use omnidb_core::manager::{
    detect_local_engines, start_local_engine, InstallLogEntry, InstallProgress, LocalEngineSummary,
};
use omnidb_core::{
    detect_destructive_query, AppState, ConnectionConfig, DatabaseEngine, QueryResult,
    RollbackReport, SchemaInfo, SnapshotMetadata,
};
use tokio::runtime::Handle;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::i18n::{self, Locale};
use crate::theme::{self, ThemeMode};
use crate::views;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockTab {
    QueryEditor,
    LocalhostEngine,
    ErdSqlMaker,
    MigratorDiff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultTab {
    Table,
    Json,
    Snapshots,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigratorTab {
    Export,
    Diff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlBuilderMode {
    Select,
    CreateTable,
}

#[derive(Debug, Clone)]
pub struct CreateColumnDraft {
    pub name: String,
    pub data_type: String,
    pub primary_key: bool,
    pub not_null: bool,
}

#[derive(Debug, Clone)]
pub struct SqlBuilderState {
    pub mode: SqlBuilderMode,
    pub base_table: String,
    pub selected_columns: Vec<String>,
    pub join_enabled: bool,
    pub join_type: String,
    pub join_table: String,
    pub join_on: String,
    pub where_clause: String,
    pub group_by: String,
    pub order_by: String,
    pub limit: String,
    pub create_table_name: String,
    pub create_columns: Vec<CreateColumnDraft>,
}

impl Default for SqlBuilderState {
    fn default() -> Self {
        Self {
            mode: SqlBuilderMode::Select,
            base_table: "users".to_string(),
            selected_columns: vec!["users.id".to_string(), "users.full_name".to_string()],
            join_enabled: true,
            join_type: "INNER JOIN".to_string(),
            join_table: "invoices".to_string(),
            join_on: "users.id = invoices.user_id".to_string(),
            where_clause: String::new(),
            group_by: String::new(),
            order_by: String::new(),
            limit: "50".to_string(),
            create_table_name: "audit_logs".to_string(),
            create_columns: vec![
                CreateColumnDraft {
                    name: "id".to_string(),
                    data_type: "UUID".to_string(),
                    primary_key: true,
                    not_null: true,
                },
                CreateColumnDraft {
                    name: "action".to_string(),
                    data_type: "VARCHAR(120)".to_string(),
                    primary_key: false,
                    not_null: true,
                },
            ],
        }
    }
}

#[derive(Debug, Clone)]
pub struct DestructivePrompt {
    pub connection_id: String,
    pub query: String,
    pub badge: String,
}

pub enum CoreCommand {
    AddConnection(ConnectionConfig),
    SeedDemoSqlite,
    DeleteConnection(String),
    Connect(String),
    Disconnect(String),
    RunQuery {
        connection_id: String,
        query: String,
    },
    RunQueryWithSnapshot {
        connection_id: String,
        query: String,
    },
    TakeSnapshot {
        connection_id: String,
        label: String,
        sql: String,
    },
    RollbackSnapshot {
        connection_id: String,
        snapshot_id: String,
    },
    RefreshSchema(String),
    RefreshLocalEngines,
    InstallLocalEngine(DatabaseEngine),
    ClearInstallLogs,
    StartLocalEngine(DatabaseEngine),
    StopLocalEngine(String),
}

pub enum CoreEvent {
    ConnectionsUpdated {
        connections: Vec<ConnectionConfig>,
        active_ids: HashSet<String>,
    },
    Connected(String),
    Selected(String),
    Disconnected(String),
    SchemaLoaded {
        connection_id: String,
        schema: SchemaInfo,
    },
    QueryExecuted(QueryResult),
    SnapshotsUpdated(Vec<SnapshotMetadata>),
    SnapshotRolledBack(RollbackReport),
    DemoReady {
        connection_id: String,
        schema: SchemaInfo,
        result: QueryResult,
    },
    LocalEnginesUpdated(Vec<LocalEngineSummary>),
    InstallStateUpdated {
        progress: Vec<InstallProgress>,
        logs: Vec<InstallLogEntry>,
    },
    Error(String),
}

pub struct AddConnectionForm {
    pub open: bool,
    pub name: String,
    pub engine: DatabaseEngine,
    pub host: String,
    pub port: String,
    pub username: String,
    pub password: String,
    pub database: String,
    pub file_path: String,
    pub uri: String,
}

impl Default for AddConnectionForm {
    fn default() -> Self {
        Self {
            open: false,
            name: String::new(),
            engine: DatabaseEngine::Postgres,
            host: "127.0.0.1".to_string(),
            port: "5432".to_string(),
            username: "postgres".to_string(),
            password: String::new(),
            database: String::new(),
            file_path: ":memory:".to_string(),
            uri: String::new(),
        }
    }
}

impl AddConnectionForm {
    pub fn build_config(&self) -> ConnectionConfig {
        let opt = |s: &str| {
            let trimmed = s.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        };
        ConnectionConfig {
            id: Uuid::new_v4().to_string(),
            name: if self.name.trim().is_empty() {
                "local_db".to_string()
            } else {
                self.name.trim().to_string()
            },
            engine: self.engine,
            host: opt(&self.host),
            port: self.port.trim().parse::<u16>().ok(),
            username: opt(&self.username),
            password: opt(&self.password),
            database: opt(&self.database),
            file_path: opt(&self.file_path),
            uri: opt(&self.uri),
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

pub struct OmniDbApp {
    state: AppState,
    runtime: Handle,
    cmd_tx: mpsc::UnboundedSender<CoreCommand>,
    event_rx: mpsc::UnboundedReceiver<CoreEvent>,
    pub theme: ThemeMode,
    pub locale: Locale,
    logo_texture: Option<egui::TextureHandle>,
    pub active_dock: DockTab,
    pub result_tab: ResultTab,
    pub migrator_tab: MigratorTab,
    pub connections: Vec<ConnectionConfig>,
    pub active_ids: HashSet<String>,
    pub selected_connection_id: Option<String>,
    pub selected_table: Option<String>,
    pub expanded_dbs: HashSet<String>,
    pub schema: Option<SchemaInfo>,
    pub query: String,
    pub result: Option<QueryResult>,
    pub table_sort: Option<(usize, bool)>,
    pub pii_blur: bool,
    pub snapshots: Vec<SnapshotMetadata>,
    pub destructive_modal: Option<DestructivePrompt>,
    pub status_message: String,
    pub notice_message: Option<String>,
    pub error_message: Option<String>,
    pub busy: bool,
    pub form: AddConnectionForm,
    pub local_engines: Vec<LocalEngineSummary>,
    pub install_progress: Vec<InstallProgress>,
    pub install_logs: Vec<InstallLogEntry>,
    pub erd_node_positions: HashMap<String, egui::Pos2>,
    pub sql_builder: SqlBuilderState,
    pub migrator_pg_output: String,
    pub diff_output: String,
}

impl OmniDbApp {
    pub fn new(cc: &eframe::CreationContext<'_>, state: AppState, runtime: Handle) -> Self {
        let initial_theme = ThemeMode::Light;
        theme::apply_theme(&cc.egui_ctx, initial_theme);

        let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<CoreCommand>();
        let (event_tx, event_rx) = mpsc::unbounded_channel::<CoreEvent>();
        let worker_state = state.clone();
        let ctx = cc.egui_ctx.clone();

        runtime.spawn(async move {
            send_snapshot(&worker_state, &event_tx).await;
            ctx.request_repaint();
            while let Some(cmd) = cmd_rx.recv().await {
                match cmd {
                    CoreCommand::AddConnection(cfg) => match worker_state.add_connection(cfg).await
                    {
                        Ok(saved) => {
                            let connect_res = worker_state.connect(&saved.id).await;
                            send_snapshot(&worker_state, &event_tx).await;
                            match connect_res {
                                Ok(()) => {
                                    let _ = event_tx.send(CoreEvent::Connected(saved.id.clone()));
                                    let engines = detect_local_engines(&worker_state).await;
                                    let _ = event_tx.send(CoreEvent::LocalEnginesUpdated(engines));
                                    if let Ok(schema) = worker_state.list_schema(&saved.id).await {
                                        let _ = event_tx.send(CoreEvent::SchemaLoaded {
                                            connection_id: saved.id,
                                            schema,
                                        });
                                    }
                                }
                                Err(e) => {
                                    let _ = event_tx.send(CoreEvent::Selected(saved.id));
                                    let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                                }
                            }
                        }
                        Err(e) => {
                            let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                        }
                    },
                    CoreCommand::SeedDemoSqlite => match seed_demo_sqlite(&worker_state).await {
                        Ok((connection_id, schema, result)) => {
                            send_snapshot(&worker_state, &event_tx).await;
                            let _ = event_tx.send(CoreEvent::DemoReady {
                                connection_id,
                                schema,
                                result,
                            });
                        }
                        Err(e) => {
                            let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                        }
                    },
                    CoreCommand::DeleteConnection(id) => {
                        match worker_state.remove_connection(&id).await {
                            Ok(()) => {
                                let _ = event_tx.send(CoreEvent::Disconnected(id));
                                send_snapshot(&worker_state, &event_tx).await;
                            }
                            Err(e) => {
                                let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                            }
                        }
                    }
                    CoreCommand::Connect(id) => match worker_state.connect(&id).await {
                        Ok(()) => {
                            send_snapshot(&worker_state, &event_tx).await;
                            let _ = event_tx.send(CoreEvent::Connected(id.clone()));
                            let engines = detect_local_engines(&worker_state).await;
                            let _ = event_tx.send(CoreEvent::LocalEnginesUpdated(engines));
                            if let Ok(schema) = worker_state.list_schema(&id).await {
                                let _ = event_tx.send(CoreEvent::SchemaLoaded {
                                    connection_id: id,
                                    schema,
                                });
                            }
                        }
                        Err(e) => {
                            let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                        }
                    },
                    CoreCommand::Disconnect(id) => match worker_state.disconnect(&id).await {
                        Ok(()) => {
                            let _ = event_tx.send(CoreEvent::Disconnected(id));
                            send_snapshot(&worker_state, &event_tx).await;
                        }
                        Err(e) => {
                            let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                        }
                    },
                    CoreCommand::RefreshSchema(id) => match worker_state.list_schema(&id).await {
                        Ok(schema) => {
                            let _ = event_tx.send(CoreEvent::SchemaLoaded {
                                connection_id: id,
                                schema,
                            });
                        }
                        Err(e) => {
                            let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                        }
                    },
                    CoreCommand::RunQuery {
                        connection_id,
                        query,
                    } => match worker_state.execute_query(&connection_id, &query).await {
                        Ok(res) => {
                            let _ = event_tx.send(CoreEvent::QueryExecuted(res));
                            let upper = query.to_ascii_uppercase();
                            if upper.contains("CREATE ")
                                || upper.contains("ALTER ")
                                || upper.contains("DROP ")
                                || upper.contains("USE ")
                            {
                                if let Ok(schema) = worker_state.list_schema(&connection_id).await {
                                    let _ = event_tx.send(CoreEvent::SchemaLoaded {
                                        connection_id,
                                        schema,
                                    });
                                }
                            }
                        }
                        Err(e) => {
                            let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                        }
                    },
                    CoreCommand::RunQueryWithSnapshot {
                        connection_id,
                        query,
                    } => match worker_state
                        .execute_query_with_snapshot(&connection_id, &query, true)
                        .await
                    {
                        Ok((res, _snap)) => {
                            let snaps = worker_state.list_snapshots(None).await;
                            let _ = event_tx.send(CoreEvent::SnapshotsUpdated(snaps));
                            let _ = event_tx.send(CoreEvent::QueryExecuted(res));
                            if let Ok(schema) = worker_state.list_schema(&connection_id).await {
                                let _ = event_tx.send(CoreEvent::SchemaLoaded {
                                    connection_id,
                                    schema,
                                });
                            }
                        }
                        Err(e) => {
                            let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                        }
                    },
                    CoreCommand::TakeSnapshot {
                        connection_id,
                        label,
                        sql,
                    } => match worker_state
                        .create_snapshot(&connection_id, &label, &sql, None)
                        .await
                    {
                        Ok(_) => {
                            let snaps = worker_state.list_snapshots(None).await;
                            let _ = event_tx.send(CoreEvent::SnapshotsUpdated(snaps));
                        }
                        Err(e) => {
                            let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                        }
                    },
                    CoreCommand::RollbackSnapshot {
                        connection_id,
                        snapshot_id,
                    } => match worker_state
                        .rollback_snapshot(&connection_id, &snapshot_id)
                        .await
                    {
                        Ok(report) => {
                            let _ = event_tx.send(CoreEvent::SnapshotRolledBack(report));
                            if let Ok(schema) = worker_state.list_schema(&connection_id).await {
                                let _ = event_tx.send(CoreEvent::SchemaLoaded {
                                    connection_id,
                                    schema,
                                });
                            }
                        }
                        Err(e) => {
                            let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                        }
                    },
                    CoreCommand::RefreshLocalEngines => {
                        let engines = detect_local_engines(&worker_state).await;
                        let progress = worker_state.binary_manager.all_progress().await;
                        let logs = worker_state.binary_manager.logs().await;
                        let _ = event_tx.send(CoreEvent::LocalEnginesUpdated(engines));
                        let _ = event_tx.send(CoreEvent::InstallStateUpdated { progress, logs });
                    }
                    CoreCommand::InstallLocalEngine(engine) => {
                        let mgr = worker_state.binary_manager.clone();
                        let state_for_done = worker_state.clone();
                        let tx = event_tx.clone();
                        let repaint_ctx = ctx.clone();
                        tokio::spawn(async move {
                            let done_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                            let poll_flag = done_flag.clone();
                            let poll_mgr = mgr.clone();
                            let poll_tx = tx.clone();
                            let poll_ctx = repaint_ctx.clone();
                            let poller = tokio::spawn(async move {
                                while !poll_flag.load(std::sync::atomic::Ordering::Relaxed) {
                                    let progress = poll_mgr.all_progress().await;
                                    let logs = poll_mgr.logs().await;
                                    let _ = poll_tx.send(CoreEvent::InstallStateUpdated {
                                        progress,
                                        logs,
                                    });
                                    poll_ctx.request_repaint();
                                    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
                                }
                            });

                            let res = mgr.install_engine(engine, None).await;
                            done_flag.store(true, std::sync::atomic::Ordering::Relaxed);
                            let _ = poller.await;

                            let progress = mgr.all_progress().await;
                            let logs = mgr.logs().await;
                            let _ = tx.send(CoreEvent::InstallStateUpdated { progress, logs });
                            let engines = detect_local_engines(&state_for_done).await;
                            let _ = tx.send(CoreEvent::LocalEnginesUpdated(engines));
                            if let Err(e) = res {
                                let _ = tx.send(CoreEvent::Error(e.to_string()));
                            }
                            repaint_ctx.request_repaint();
                        });
                    }
                    CoreCommand::ClearInstallLogs => {
                        worker_state.binary_manager.clear_logs().await;
                        let progress = worker_state.binary_manager.all_progress().await;
                        let _ = event_tx.send(CoreEvent::InstallStateUpdated {
                            progress,
                            logs: Vec::new(),
                        });
                    }
                    CoreCommand::StartLocalEngine(engine) => {
                        match start_local_engine(&worker_state, engine, None, true).await {
                            Ok(started) => {
                                let engines = detect_local_engines(&worker_state).await;
                                let _ = event_tx.send(CoreEvent::LocalEnginesUpdated(engines));
                                send_snapshot(&worker_state, &event_tx).await;
                                if started.connected {
                                    let id = started.connection.id.clone();
                                    let _ = event_tx.send(CoreEvent::Connected(id.clone()));
                                    if let Ok(schema) = worker_state.list_schema(&id).await {
                                        let _ = event_tx.send(CoreEvent::SchemaLoaded {
                                            connection_id: id,
                                            schema,
                                        });
                                    }
                                }
                            }
                            Err(e) => {
                                let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                            }
                        }
                    }
                    CoreCommand::StopLocalEngine(service_id) => {
                        match worker_state.process_manager.stop_service(&service_id).await {
                            Ok(()) => {
                                let engines = detect_local_engines(&worker_state).await;
                                let _ = event_tx.send(CoreEvent::LocalEnginesUpdated(engines));
                            }
                            Err(e) => {
                                let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                            }
                        }
                    }
                }
                ctx.request_repaint();
            }
        });

        let _ = cmd_tx.send(CoreCommand::RefreshLocalEngines);

        Self {
            state,
            runtime,
            cmd_tx,
            event_rx,
            theme: initial_theme,
            locale: Locale::Id,
            logo_texture: None,
            active_dock: DockTab::QueryEditor,
            result_tab: ResultTab::Table,
            migrator_tab: MigratorTab::Export,
            connections: Vec::new(),
            active_ids: HashSet::new(),
            selected_connection_id: None,
            selected_table: None,
            expanded_dbs: HashSet::new(),
            schema: None,
            query: "SELECT id, full_name, email, phone, event_type, total_idr\nFROM users\nLIMIT 25;".to_string(),
            result: None,
            table_sort: None,
            pii_blur: true,
            snapshots: Vec::new(),
            destructive_modal: None,
            status_message: "omnidb-core • ready".to_string(),
            notice_message: None,
            error_message: None,
            busy: false,
            form: AddConnectionForm::default(),
            local_engines: Vec::new(),
            install_progress: Vec::new(),
            install_logs: Vec::new(),
            erd_node_positions: HashMap::new(),
            sql_builder: SqlBuilderState::default(),
            migrator_pg_output: "INTEGER GENERATED ALWAYS AS IDENTITY | BOOLEAN DEFAULT FALSE | \"users\".\"email\"".to_string(),
            diff_output: "+ ALTER TABLE \"public\".\"invoices\" ADD COLUMN \"tax_rate\" NUMERIC(5,2) NOT NULL DEFAULT 11.00;".to_string(),
        }
    }

    pub fn send(&mut self, cmd: CoreCommand) {
        self.error_message = None;
        self.busy = true;
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn try_run_query(&mut self) {
        let Some(conn_id) = self.selected_connection_id.clone() else {
            return;
        };
        let q = self.query.trim().to_string();
        if q.is_empty() {
            return;
        }
        if let Some(info) = detect_destructive_query(&q) {
            self.destructive_modal = Some(DestructivePrompt {
                connection_id: conn_id,
                query: q,
                badge: info.badge,
            });
            return;
        }
        self.send(CoreCommand::RunQuery {
            connection_id: conn_id,
            query: q,
        });
    }

    fn drain_events(&mut self) {
        while let Ok(event) = self.event_rx.try_recv() {
            self.busy = false;
            match event {
                CoreEvent::ConnectionsUpdated {
                    connections,
                    active_ids,
                } => {
                    self.connections = connections;
                    self.active_ids = active_ids;
                }
                CoreEvent::Connected(id) => {
                    self.selected_connection_id = Some(id);
                    self.status_message = "connected".to_string();
                }
                CoreEvent::Selected(id) => {
                    self.selected_connection_id = Some(id);
                }
                CoreEvent::Disconnected(id) => {
                    if self.selected_connection_id.as_deref() == Some(id.as_str()) {
                        self.selected_connection_id = None;
                        self.selected_table = None;
                        self.expanded_dbs.clear();
                        self.schema = None;
                    }
                    self.status_message = "disconnected".to_string();
                }
                CoreEvent::SchemaLoaded {
                    connection_id,
                    schema,
                } => {
                    if self.selected_connection_id.as_deref() == Some(connection_id.as_str()) {
                        if self.expanded_dbs.is_empty() {
                            if let Some(active) = &schema.database {
                                self.expanded_dbs.insert(active.clone());
                            } else if let Some(first_with_tables) = schema
                                .tables
                                .iter()
                                .find_map(|t| t.schema.clone())
                            {
                                self.expanded_dbs.insert(first_with_tables);
                            } else if let Some(first_db) = schema.databases.first() {
                                self.expanded_dbs.insert(first_db.clone());
                            }
                        }
                        self.schema = Some(schema);
                    }
                }
                CoreEvent::QueryExecuted(res) => {
                    self.status_message = format!(
                        "{} ms • {} rows",
                        res.execution_time_ms,
                        res.rows.len()
                    );
                    self.table_sort = None;
                    self.result = Some(res);
                }
                CoreEvent::SnapshotsUpdated(snaps) => {
                    self.snapshots = snaps;
                }
                CoreEvent::SnapshotRolledBack(report) => {
                    self.status_message = format!(
                        "Rolled back #{} ({} tables, {} rows)",
                        report.snapshot_id, report.tables_restored, report.rows_restored
                    );
                }
                CoreEvent::DemoReady {
                    connection_id,
                    schema,
                    result,
                } => {
                    self.selected_connection_id = Some(connection_id);
                    self.schema = Some(schema);
                    self.status_message = format!(
                        "{} ms • {} rows",
                        result.execution_time_ms,
                        result.rows.len()
                    );
                    self.result = Some(result);
                    self.table_sort = None;
                    self.active_dock = DockTab::QueryEditor;
                }
                CoreEvent::LocalEnginesUpdated(engines) => {
                    self.local_engines = engines;
                }
                CoreEvent::InstallStateUpdated { progress, logs } => {
                    self.install_progress = progress;
                    self.install_logs = logs;
                }
                CoreEvent::Error(msg) => {
                    self.error_message = Some(msg.clone());
                    self.status_message = format!("error: {msg}");
                }
            }
        }
    }
}

async fn seed_demo_sqlite(
    state: &AppState,
) -> omnidb_core::Result<(String, SchemaInfo, QueryResult)> {
    let id = Uuid::new_v4().to_string();
    let cfg = ConnectionConfig {
        id: id.clone(),
        name: "pg_demo_local".to_string(),
        engine: DatabaseEngine::Sqlite,
        host: None,
        port: None,
        username: None,
        password: None,
        database: None,
        file_path: Some(":memory:".to_string()),
        uri: None,
    };
    state.add_connection(cfg).await?;
    state.connect(&id).await?;
    state
        .execute_query(
            &id,
            "CREATE TABLE users (id INTEGER PRIMARY KEY, full_name TEXT, email TEXT, phone TEXT, event_type TEXT, total_idr INTEGER);",
        )
        .await?;
    state
        .execute_query(
            &id,
            "CREATE TABLE invoices (id INTEGER PRIMARY KEY, user_id INTEGER, total_idr INTEGER, FOREIGN KEY (user_id) REFERENCES users(id));",
        )
        .await?;
    state
        .execute_query(
            &id,
            "INSERT INTO users VALUES (9041, 'Nadia Putri', 'nadia.putri@kargo.id', '+62 812-8834-9012', 'ORDER_PAID', 2450000), (9042, 'Bagas Pratama', 'bagas.p@logistik.co.id', '+62 811-7721-4410', 'ORDER_PAID', 1890000), (9043, 'Siti Rahmawati', 'siti.r@nusantara.id', '+62 813-9901-3309', 'INVOICE_SYNC', 4120000);",
        )
        .await?;
    let schema = state.list_schema(&id).await?;
    let result = state
        .execute_query(
            &id,
            "SELECT id, full_name, email, phone, event_type, total_idr FROM users LIMIT 25;",
        )
        .await?;
    Ok((id, schema, result))
}

async fn send_snapshot(state: &AppState, tx: &mpsc::UnboundedSender<CoreEvent>) {
    let connections = state.list_connections().await;
    let active_ids = state.active_connection_ids().await.into_iter().collect();
    let _ = tx.send(CoreEvent::ConnectionsUpdated {
        connections,
        active_ids,
    });
}

impl eframe::App for OmniDbApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_events();
        let p = theme::palette(self.theme);
        let s = i18n::strings(self.locale);

        // Left Compact Icon Rail (60px) — matches WebGUI shell
        egui::SidePanel::left("icon_rail")
            .exact_width(60.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(p.surface_lowest)
                    .stroke(egui::Stroke::NONE)
                    .inner_margin(egui::Margin::symmetric(10, 14)),
            )
            .show(ctx, |ui| {
                // Draw subtle right divider hairline
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [rect.right_top() + egui::vec2(10.0, -14.0), rect.right_bottom() + egui::vec2(10.0, 14.0)],
                    egui::Stroke::new(1.0_f32, p.outline_variant),
                );
                ui.vertical_centered(|ui| {
                    let logo = self.logo_texture.get_or_insert_with(|| {
                        let image = egui::ColorImage::from_rgba_unmultiplied(
                            [64, 64],
                            include_bytes!("../../../assets/icon-64.rgba"),
                        );
                        ctx.load_texture("omnidb_logo", image, egui::TextureOptions::LINEAR)
                    });
                    ui.add(
                        egui::Image::new(&*logo)
                            .fit_to_exact_size(egui::vec2(40.0, 40.0))
                            .corner_radius(8),
                    );

                    ui.add_space(18.0);
                    for (tab, icon, label) in [
                        (DockTab::QueryEditor, theme::NavIcon::Terminal, s.dock_query),
                        (DockTab::LocalhostEngine, theme::NavIcon::Server, s.dock_localhost),
                        (DockTab::ErdSqlMaker, theme::NavIcon::Erd, s.dock_erd),
                        (DockTab::MigratorDiff, theme::NavIcon::Migrator, s.dock_migrator),
                    ] {
                        if theme::rail_icon_button(ui, icon, self.active_dock == tab, label, &p)
                            .clicked()
                        {
                            self.active_dock = tab;
                        }
                        ui.add_space(6.0);
                    }

                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                        if theme::rail_icon_button(
                            ui,
                            theme::NavIcon::Key,
                            false,
                            s.conn_modal_title,
                            &p,
                        )
                        .clicked()
                        {
                            self.form.open = true;
                        }
                        ui.add_space(6.0);
                        theme::pill_badge(ui, "NAT", p.surface_variant, p.on_surface_variant);
                    });
                });
            });

        // Contextual Sidebar Drawer (256px)
        views::sidebar::show(ctx, self);

        // Clean Top Header (56px) — matches WebGUI header
        egui::TopBottomPanel::top("header")
            .exact_height(56.0)
            .frame(
                egui::Frame::new()
                    .fill(p.surface_lowest)
                    .stroke(egui::Stroke::NONE)
                    .inner_margin(egui::Margin::symmetric(20, 0)),
            )
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [rect.left_bottom() - egui::vec2(20.0, 0.0), rect.right_bottom() + egui::vec2(20.0, 0.0)],
                    egui::Stroke::new(1.0_f32, p.outline_variant),
                );
                ui.horizontal_centered(|ui| {
                    let section_title = match self.active_dock {
                        DockTab::QueryEditor => s.dock_query,
                        DockTab::LocalhostEngine => s.dock_localhost,
                        DockTab::ErdSqlMaker => s.dock_erd,
                        DockTab::MigratorDiff => s.dock_migrator,
                    };
                    ui.label(
                        egui::RichText::new(section_title)
                            .size(16.0)
                            .strong()
                            .color(p.on_surface),
                    );
                    if self.busy {
                        ui.add_space(8.0);
                        ui.spinner();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let theme_txt = if self.theme.is_dark() {
                            s.theme_dark
                        } else {
                            s.theme_light
                        };
                        if ui
                            .add(theme::secondary_button(theme_txt, &p).min_size(egui::vec2(0.0, 28.0)))
                            .clicked()
                        {
                            self.theme = self.theme.toggle();
                            theme::apply_theme(ctx, self.theme);
                        }
                        if ui
                            .add(theme::secondary_button(self.locale.code(), &p).min_size(egui::vec2(0.0, 28.0)))
                            .clicked()
                        {
                            self.locale = self.locale.toggle();
                        }

                        let has_active_conn = self
                            .selected_connection_id
                            .as_deref()
                            .is_some_and(|id| self.active_ids.contains(id));
                        if !has_active_conn
                            && ui
                                .add_enabled(
                                    !self.busy,
                                    theme::primary_button(s.demo_sqlite, &p)
                                        .min_size(egui::vec2(0.0, 28.0)),
                                )
                                .clicked()
                        {
                            self.send(CoreCommand::SeedDemoSqlite);
                        }

                        theme::pill_badge(
                            ui,
                            &format!("{} Snapshot", self.snapshots.len()),
                            p.surface_variant,
                            p.on_surface_variant,
                        );

                        let conn_label = self
                            .selected_connection_id
                            .as_deref()
                            .and_then(|id| self.connections.iter().find(|c| c.id == id))
                            .map(|c| match c.port {
                                Some(pt) => format!("{} :{pt}", c.name),
                                None => c.name.clone(),
                            })
                            .unwrap_or_else(|| s.no_active_conn.to_string());
                        ui.label(
                            egui::RichText::new(conn_label)
                                .monospace()
                                .small()
                                .color(p.on_surface_variant),
                        );
                    });
                });
            });

        // Scrollable error console docked at bottom.
        let mut auto_start_engine: Option<DatabaseEngine> = None;
        let mut dismiss_error = false;
        if let Some(err) = self.error_message.as_deref() {
            let refused = err.to_ascii_lowercase().contains("connection refused");
            let local_conn = self
                .selected_connection_id
                .as_deref()
                .and_then(|id| self.connections.iter().find(|c| c.id == id))
                .filter(|c| {
                    if c.engine == DatabaseEngine::Sqlite {
                        return false;
                    }
                    let host = c.host.as_deref().unwrap_or("").trim().to_ascii_lowercase();
                    let uri = c.uri.as_deref().unwrap_or("").trim().to_ascii_lowercase();
                    host.is_empty()
                        || host == "127.0.0.1"
                        || host == "localhost"
                        || uri.contains("127.0.0.1")
                        || uri.contains("localhost")
                });
            let engine_to_start = local_conn.map(|c| c.engine);

            egui::TopBottomPanel::bottom("error_console")
                .resizable(false)
                .frame(
                    egui::Frame::new()
                        .fill(p.error_container)
                        .inner_margin(egui::Margin::symmetric(16, 10)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Error")
                                .small()
                                .strong()
                                .color(p.on_error_container),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                dismiss_error = true;
                            }
                            if refused {
                                if let Some(engine) = engine_to_start {
                                    let label = format!("{} {}", s.start, engine);
                                    if ui
                                        .add_enabled(
                                            !self.busy,
                                            theme::primary_button(label, &p)
                                                .min_size(egui::vec2(0.0, 26.0)),
                                        )
                                        .clicked()
                                    {
                                        auto_start_engine = Some(engine);
                                    }
                                }
                            }
                        });
                    });
                    egui::ScrollArea::vertical()
                        .id_salt("error_scroll")
                        .max_height(110.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(err)
                                        .monospace()
                                        .small()
                                        .color(p.on_error_container),
                                )
                                .wrap(),
                            );
                        });
                });
        }
        if dismiss_error {
            self.error_message = None;
        }
        if let Some(engine) = auto_start_engine {
            self.send(CoreCommand::StartLocalEngine(engine));
        }

        views::sidebar::show_add_modal(ctx, self);
        views::sidebar::show_destructive_modal(ctx, self);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(egui::Margin::same(20)),
            )
            .show(ctx, |ui| {
                match self.active_dock {
                    DockTab::QueryEditor => {
                        views::editor::show(ui, self);
                        ui.add_space(12.0);
                        views::table::show(ui, self);
                    }
                    DockTab::LocalhostEngine => views::localhost::show(ui, self),
                    DockTab::ErdSqlMaker => views::erd::show(ui, self),
                    DockTab::MigratorDiff => views::migrator::show(ui, self),
                }
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.runtime
            .block_on(self.state.process_manager.shutdown_all());
    }
}
