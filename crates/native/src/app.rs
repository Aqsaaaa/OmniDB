use std::collections::HashSet;

use eframe::egui;
use omnidb_core::{AppState, ConnectionConfig, DatabaseEngine, QueryResult, SchemaInfo};
use tokio::runtime::Handle;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::theme::{self, ThemeMode};
use crate::views;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarTab {
    Entities,
    History,
}

#[derive(Debug, Clone)]
pub struct WorkspaceTab {
    pub id: String,
    pub title: String,
    pub query: String,
    pub result: Option<QueryResult>,
    pub is_table: bool,
}

impl WorkspaceTab {
    pub fn sql(title: String, query: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            query,
            result: None,
            is_table: false,
        }
    }

    pub fn table(table_name: String, query: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title: table_name,
            query,
            result: None,
            is_table: true,
        }
    }
}

pub enum CoreCommand {
    AddConnection(ConnectionConfig),
    SeedDemoSqlite,
    DeleteConnection(String),
    Connect(String),
    Disconnect(String),
    RunQuery {
        tab_id: String,
        connection_id: String,
        query: String,
    },
    RefreshSchema(String),
}

pub enum CoreEvent {
    ConnectionsUpdated {
        connections: Vec<ConnectionConfig>,
        active_ids: HashSet<String>,
    },
    Connected(String),
    Disconnected(String),
    SchemaLoaded {
        connection_id: String,
        schema: SchemaInfo,
    },
    QueryExecuted {
        tab_id: String,
        query: String,
        result: QueryResult,
    },
    DemoReady {
        connection_id: String,
        schema: SchemaInfo,
        result: QueryResult,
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
            engine: DatabaseEngine::Sqlite,
            host: "127.0.0.1".to_string(),
            port: "5432".to_string(),
            username: String::new(),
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
            name: self.name.trim().to_string(),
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
    pub sidebar_tab: SidebarTab,
    pub connections: Vec<ConnectionConfig>,
    pub active_ids: HashSet<String>,
    pub selected_connection_id: Option<String>,
    pub schema: Option<SchemaInfo>,
    pub tabs: Vec<WorkspaceTab>,
    pub active_tab: usize,
    pub tab_counter: usize,
    pub history: Vec<String>,
    pub pii_blur: bool,
    pub status_message: String,
    pub error_message: Option<String>,
    pub busy: bool,
    pub form: AddConnectionForm,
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
            while let Some(cmd) = cmd_rx.recv().await {
                match cmd {
                    CoreCommand::AddConnection(cfg) => match worker_state.add_connection(cfg).await
                    {
                        Ok(_) => send_snapshot(&worker_state, &event_tx).await,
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
                        tab_id,
                        connection_id,
                        query,
                    } => match worker_state.execute_query(&connection_id, &query).await {
                        Ok(result) => {
                            let _ = event_tx.send(CoreEvent::QueryExecuted {
                                tab_id,
                                query,
                                result,
                            });
                        }
                        Err(e) => {
                            let _ = event_tx.send(CoreEvent::Error(e.to_string()));
                        }
                    },
                }
                ctx.request_repaint();
            }
        });

        Self {
            state,
            runtime,
            cmd_tx,
            event_rx,
            theme: initial_theme,
            sidebar_tab: SidebarTab::Entities,
            connections: Vec::new(),
            active_ids: HashSet::new(),
            selected_connection_id: None,
            schema: None,
            tabs: vec![WorkspaceTab::sql(
                "Query #1".to_string(),
                "SELECT 1 AS status;".to_string(),
            )],
            active_tab: 0,
            tab_counter: 2,
            history: Vec::new(),
            pii_blur: false,
            status_message: "Ready — open Demo SQLite or add a connection".to_string(),
            error_message: None,
            busy: false,
            form: AddConnectionForm::default(),
        }
    }

    pub fn send(&mut self, cmd: CoreCommand) {
        self.error_message = None;
        self.busy = true;
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn current_tab(&self) -> &WorkspaceTab {
        &self.tabs[self.active_tab.min(self.tabs.len() - 1)]
    }

    pub fn current_tab_mut(&mut self) -> &mut WorkspaceTab {
        let idx = self.active_tab.min(self.tabs.len() - 1);
        &mut self.tabs[idx]
    }

    pub fn new_sql_tab(&mut self, query: String) {
        let title = format!("Query #{}", self.tab_counter);
        self.tab_counter += 1;
        self.tabs.push(WorkspaceTab::sql(title, query));
        self.active_tab = self.tabs.len() - 1;
    }

    pub fn close_tab(&mut self, idx: usize) {
        if self.tabs.len() <= 1 {
            self.tabs[0] = WorkspaceTab::sql("Query #1".to_string(), String::new());
            self.active_tab = 0;
            return;
        }
        self.tabs.remove(idx);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
    }

    pub fn open_table_tab(&mut self, table_name: String) {
        let query = match self.active_engine() {
            Some(DatabaseEngine::MongoDb) => format!(
                r#"{{"collection": "{table_name}", "action": "find", "limit": 100}}"#
            ),
            _ => format!("SELECT * FROM {table_name} LIMIT 100;"),
        };

        let tab_idx = if let Some(pos) = self
            .tabs
            .iter()
            .position(|t| t.is_table && t.title == table_name)
        {
            self.tabs[pos].query = query.clone();
            pos
        } else {
            self.tabs.push(WorkspaceTab::table(table_name, query.clone()));
            self.tabs.len() - 1
        };
        self.active_tab = tab_idx;

        if let Some(conn_id) = self.selected_connection_id.clone() {
            let tab_id = self.tabs[tab_idx].id.clone();
            self.send(CoreCommand::RunQuery {
                tab_id,
                connection_id: conn_id,
                query,
            });
        }
    }

    pub fn active_engine(&self) -> Option<DatabaseEngine> {
        let id = self.selected_connection_id.as_deref()?;
        self.connections
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.engine)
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
                    self.status_message = "Connected".to_string();
                }
                CoreEvent::Disconnected(id) => {
                    if self.selected_connection_id.as_deref() == Some(id.as_str()) {
                        self.selected_connection_id = None;
                        self.schema = None;
                    }
                    self.status_message = "Disconnected".to_string();
                }
                CoreEvent::SchemaLoaded {
                    connection_id,
                    schema,
                } => {
                    if self.selected_connection_id.as_deref() == Some(connection_id.as_str()) {
                        self.status_message = format!("Loaded {} tables", schema.tables.len());
                        self.schema = Some(schema);
                    }
                }
                CoreEvent::QueryExecuted {
                    tab_id,
                    query,
                    result,
                } => {
                    let trimmed = query.trim().to_string();
                    if !trimmed.is_empty() && self.history.first() != Some(&trimmed) {
                        self.history.insert(0, trimmed);
                        self.history.truncate(30);
                    }
                    self.status_message = format!(
                        "{} rows | {} affected | {} ms",
                        result.rows.len(),
                        result.affected_rows,
                        result.execution_time_ms
                    );
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.result = Some(result);
                    }
                }
                CoreEvent::DemoReady {
                    connection_id,
                    schema,
                    result,
                } => {
                    self.selected_connection_id = Some(connection_id);
                    self.schema = Some(schema);
                    let mut users_tab =
                        WorkspaceTab::table("users".to_string(), "SELECT * FROM users;".to_string());
                    users_tab.result = Some(result);
                    let sql_tab = WorkspaceTab::sql(
                        "Query #1".to_string(),
                        "SELECT u.full_name, o.item, o.total\nFROM users u\nJOIN orders o ON o.user_id = u.id;".to_string(),
                    );
                    self.tabs = vec![users_tab, sql_tab];
                    self.active_tab = 0;
                    self.tab_counter = 2;
                    self.status_message = "Demo Playground ready!".to_string();
                }
                CoreEvent::Error(msg) => {
                    self.error_message = Some(msg.clone());
                    self.status_message = format!("Error: {msg}");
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
        name: "Demo Playground".to_string(),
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
            "CREATE TABLE users (id INTEGER PRIMARY KEY, full_name TEXT, email TEXT, phone TEXT, role TEXT);",
        )
        .await?;
    state
        .execute_query(
            &id,
            "CREATE TABLE orders (id INTEGER PRIMARY KEY, user_id INTEGER, item TEXT, total INTEGER, FOREIGN KEY (user_id) REFERENCES users(id));",
        )
        .await?;
    state
        .execute_query(
            &id,
            "INSERT INTO users VALUES (1, 'Alya Putri', 'alya@example.com', '0812-3456-7890', 'Admin'), (2, 'Budi Santoso', 'budi@example.com', '0813-9876-5432', 'Editor'), (3, 'Citra Lestari', 'citra@example.com', '0856-1122-3344', 'Viewer');",
        )
        .await?;
    state
        .execute_query(
            &id,
            "INSERT INTO orders VALUES (101, 1, 'Pro License', 490000), (102, 2, 'Team Seat', 250000);",
        )
        .await?;
    let schema = state.list_schema(&id).await?;
    let result = state.execute_query(&id, "SELECT * FROM users;").await?;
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

        // Beekeeper Bottom Status Bar
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(28.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if self.busy {
                        ui.spinner();
                    }
                    if let Some(id) = self.selected_connection_id.as_deref() {
                        if let Some(conn) = self.connections.iter().find(|c| c.id == id) {
                            let dot = if self.active_ids.contains(id) {
                                p.success
                            } else {
                                p.muted
                            };
                            ui.colored_label(dot, "●");
                            ui.strong(&conn.name);
                            ui.colored_label(
                                theme::engine_color(conn.engine, self.theme.is_dark()),
                                views::sidebar::engine_badge(conn.engine),
                            );
                            ui.separator();
                        }
                    }

                    if let Some(err) = self.error_message.as_deref() {
                        ui.colored_label(p.danger, err);
                    } else {
                        ui.colored_label(p.muted, &self.status_message);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let theme_label = if self.theme.is_dark() { "Dark" } else { "Light" };
                        if ui.small_button(theme_label).clicked() {
                            self.theme = self.theme.toggle();
                            theme::apply_theme(ctx, self.theme);
                        }
                        let pii_label = if self.pii_blur {
                            "PII Shield: ON"
                        } else {
                            "PII Shield: OFF"
                        };
                        let pii_btn = if self.pii_blur {
                            egui::Button::new(
                                egui::RichText::new(pii_label).small().color(p.primary_text),
                            )
                            .fill(p.primary)
                        } else {
                            egui::Button::new(egui::RichText::new(pii_label).small())
                        };
                        if ui.add(pii_btn).clicked() {
                            self.pii_blur = !self.pii_blur;
                        }
                    });
                });
            });

        views::sidebar::show(ctx, self);
        views::sidebar::show_add_modal(ctx, self);

        egui::CentralPanel::default().show(ctx, |ui| {
            // Beekeeper Multi-Tab Strip
            let mut select_tab = None;
            let mut close_tab_idx = None;
            let mut add_tab = false;

            ui.horizontal(|ui| {
                for (idx, tab) in self.tabs.iter().enumerate() {
                    let is_active = idx == self.active_tab;
                    let text = if is_active {
                        egui::RichText::new(&tab.title)
                            .strong()
                            .color(p.primary_text)
                    } else {
                        egui::RichText::new(&tab.title).color(p.muted)
                    };
                    let btn = if is_active {
                        egui::Button::new(text).fill(p.primary)
                    } else {
                        egui::Button::new(text).fill(p.card_bg)
                    };
                    if ui.add(btn).clicked() {
                        select_tab = Some(idx);
                    }
                    if ui.small_button("×").clicked() {
                        close_tab_idx = Some(idx);
                    }
                    ui.add_space(4.0);
                }
                if ui.button("+").on_hover_text("New SQL Tab").clicked() {
                    add_tab = true;
                }
            });

            if let Some(idx) = select_tab {
                self.active_tab = idx;
            }
            if let Some(idx) = close_tab_idx {
                self.close_tab(idx);
            }
            if add_tab {
                self.new_sql_tab(String::new());
            }

            ui.separator();
            views::editor::show(ui, self);
            ui.separator();
            views::table::show(ui, self);
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.runtime
            .block_on(self.state.process_manager.shutdown_all());
    }
}
