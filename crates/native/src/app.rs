use std::collections::HashSet;

use eframe::egui;
use omnidb_core::{AppState, ConnectionConfig, DatabaseEngine, QueryResult, SchemaInfo};
use tokio::runtime::Handle;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::views;

pub enum CoreCommand {
    AddConnection(ConnectionConfig),
    DeleteConnection(String),
    Connect(String),
    Disconnect(String),
    RunQuery {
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
    QueryExecuted(QueryResult),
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
    pub connections: Vec<ConnectionConfig>,
    pub active_ids: HashSet<String>,
    pub selected_connection_id: Option<String>,
    pub schema: Option<SchemaInfo>,
    pub query: String,
    pub result: Option<QueryResult>,
    pub pii_blur: bool,
    pub status_message: String,
    pub error_message: Option<String>,
    pub busy: bool,
    pub form: AddConnectionForm,
}

impl OmniDbApp {
    pub fn new(cc: &eframe::CreationContext<'_>, state: AppState, runtime: Handle) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());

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
                        connection_id,
                        query,
                    } => match worker_state.execute_query(&connection_id, &query).await {
                        Ok(res) => {
                            let _ = event_tx.send(CoreEvent::QueryExecuted(res));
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
            connections: Vec::new(),
            active_ids: HashSet::new(),
            selected_connection_id: None,
            schema: None,
            query: "SELECT 1 AS status;".to_string(),
            result: None,
            pii_blur: false,
            status_message: "Ready — add or connect a database".to_string(),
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
                CoreEvent::QueryExecuted(res) => {
                    self.status_message = format!(
                        "{} rows | {} affected | {} ms",
                        res.rows.len(),
                        res.affected_rows,
                        res.execution_time_ms
                    );
                    self.result = Some(res);
                }
                CoreEvent::Error(msg) => {
                    self.error_message = Some(msg.clone());
                    self.status_message = format!("Error: {msg}");
                }
            }
        }
    }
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

        views::sidebar::show(ctx, self);
        views::sidebar::show_add_modal(ctx, self);

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if self.busy {
                    ui.spinner();
                }
                if let Some(err) = self.error_message.as_deref() {
                    ui.colored_label(egui::Color32::from_rgb(248, 113, 113), err);
                } else {
                    ui.label(&self.status_message);
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            views::editor::show(ui, self);
            ui.separator();
            views::table::show(ui, self);
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.runtime.block_on(self.state.process_manager.shutdown_all());
    }
}

