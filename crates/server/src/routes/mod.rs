use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use omnidb_core::security::pii::MASK_PLACEHOLDER;
use omnidb_core::{
    AppState, ConnectionConfig, DatabaseEngine, OmniError, QueryResult, SnapshotMetadata,
};
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(RustEmbed)]
#[folder = "../../apps/web/dist"]
struct WebAssets;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route(
            "/api/connections",
            get(list_connections).post(create_connection),
        )
        .route("/api/connections/test", post(test_connection))
        .route("/api/connections/{id}", delete(delete_connection))
        .route("/api/connections/{id}/connect", post(connect_db))
        .route("/api/connections/{id}/disconnect", post(disconnect_db))
        .route("/api/connections/{id}/schema", get(get_schema))
        .route("/api/connections/{id}/query", post(run_query))
        .route("/api/snapshots", get(list_snapshots))
        .route("/api/connections/{id}/snapshots", post(create_snapshot))
        .route(
            "/api/connections/{id}/snapshots/{snap_id}/rollback",
            post(rollback_snapshot),
        )
        .route("/api/local/services", get(list_services))
        .route("/api/local/engines", get(list_local_engines))
        .route("/api/local/install", post(install_local_engine_route))
        .route("/api/local/install/status", get(install_status_route))
        .route("/api/local/logs/clear", post(clear_local_logs_route))
        .route("/api/local/start", post(start_local_engine_route))
        .route("/api/local/stop/{id}", post(stop_service))
        .route("/api/workspace/projects", get(list_workspace_projects))
        .route("/api/workspace/scan", post(scan_workspace_project))
        .route("/api/workspace/activate", post(activate_workspace_project))
        .route("/api/ws", get(ws_handler))
        .fallback(static_handler)
        .with_state(state)
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

fn map_error(err: OmniError) -> (StatusCode, Json<ErrorBody>) {
    let status = match err {
        OmniError::NotFound(_) => StatusCode::NOT_FOUND,
        OmniError::InvalidInput(_) | OmniError::UnsupportedEngine(_) => StatusCode::BAD_REQUEST,
        OmniError::Connection(_) | OmniError::Query(_) | OmniError::Process(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
        OmniError::Keyring(_) | OmniError::Download(_) | OmniError::Io(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    };
    (
        status,
        Json(ErrorBody {
            error: err.to_string(),
        }),
    )
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": omnidb_core::VERSION
    }))
}

#[derive(Serialize)]
struct ConnectionsResponse {
    connections: Vec<ConnectionConfig>,
    active_ids: Vec<String>,
}

async fn list_connections(State(state): State<AppState>) -> Json<ConnectionsResponse> {
    let connections = state.list_connections().await;
    let active_ids = state.active_connection_ids().await;
    Json(ConnectionsResponse {
        connections,
        active_ids,
    })
}

#[derive(Deserialize)]
struct CreateConnectionRequest {
    id: Option<String>,
    name: String,
    engine: DatabaseEngine,
    host: Option<String>,
    port: Option<u16>,
    username: Option<String>,
    password: Option<String>,
    database: Option<String>,
    file_path: Option<String>,
    uri: Option<String>,
}

async fn create_connection(
    State(state): State<AppState>,
    Json(req): Json<CreateConnectionRequest>,
) -> Result<(StatusCode, Json<ConnectionConfig>), (StatusCode, Json<ErrorBody>)> {
    let cfg = ConnectionConfig {
        id: req
            .id
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| Uuid::new_v4().to_string()),
        name: req.name,
        engine: req.engine,
        host: req.host,
        port: req.port,
        username: req.username,
        password: req.password,
        database: req.database,
        file_path: req.file_path,
        uri: req.uri,
    };
    let saved = state.add_connection(cfg).await.map_err(map_error)?;
    Ok((StatusCode::CREATED, Json(saved)))
}

async fn test_connection(
    Json(req): Json<CreateConnectionRequest>,
) -> Result<Json<Value>, (StatusCode, Json<ErrorBody>)> {
    let cfg = ConnectionConfig {
        id: "test-probe".to_string(),
        name: req.name,
        engine: req.engine,
        host: req.host,
        port: req.port,
        username: req.username,
        password: req.password,
        database: req.database,
        file_path: req.file_path,
        uri: req.uri,
    };
    let driver = omnidb_core::drivers::connect_driver(&cfg)
        .await
        .map_err(map_error)?;
    let ping_res = driver.ping().await;
    let _ = driver.close().await;
    ping_res.map_err(map_error)?;
    Ok(Json(json!({ "ok": true })))
}

async fn delete_connection(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, (StatusCode, Json<ErrorBody>)> {
    state.remove_connection(&id).await.map_err(map_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn connect_db(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<ErrorBody>)> {
    state.connect(&id).await.map_err(map_error)?;
    Ok(Json(json!({ "connected": true, "id": id })))
}

async fn disconnect_db(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<ErrorBody>)> {
    state.disconnect(&id).await.map_err(map_error)?;
    Ok(Json(json!({ "connected": false, "id": id })))
}

async fn get_schema(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<ErrorBody>)> {
    let schema = state.list_schema(&id).await.map_err(map_error)?;
    Ok(Json(serde_json::to_value(schema).unwrap_or(Value::Null)))
}

#[derive(Deserialize)]
struct QueryRequest {
    query: String,
    #[serde(default)]
    pii_blur: bool,
    #[serde(default)]
    auto_snapshot: bool,
}

#[derive(Serialize)]
struct QueryResponseWithSnapshot {
    #[serde(flatten)]
    result: QueryResult,
    #[serde(skip_serializing_if = "Option::is_none")]
    snapshot: Option<SnapshotMetadata>,
}

fn mask_result_if_requested(mut result: QueryResult, pii_blur: bool) -> QueryResult {
    if !pii_blur || result.pii_columns.is_empty() {
        return result;
    }
    for row in &mut result.rows {
        for &col_idx in &result.pii_columns {
            if let Some(cell) = row.get_mut(col_idx) {
                if !cell.is_null() {
                    *cell = Value::String(MASK_PLACEHOLDER.to_string());
                }
            }
        }
    }
    result
}

async fn run_query(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<QueryRequest>,
) -> Result<Json<QueryResponseWithSnapshot>, (StatusCode, Json<ErrorBody>)> {
    let (result, snapshot) = state
        .execute_query_with_snapshot(&id, &req.query, req.auto_snapshot)
        .await
        .map_err(map_error)?;
    Ok(Json(QueryResponseWithSnapshot {
        result: mask_result_if_requested(result, req.pii_blur),
        snapshot,
    }))
}

#[derive(Deserialize)]
struct SnapshotListQuery {
    connection_id: Option<String>,
}

async fn list_snapshots(
    State(state): State<AppState>,
    Query(q): Query<SnapshotListQuery>,
) -> Json<Value> {
    let list = state.list_snapshots(q.connection_id.as_deref()).await;
    Json(serde_json::to_value(list).unwrap_or(Value::Array(vec![])))
}

#[derive(Deserialize)]
struct CreateSnapshotRequest {
    label: String,
    #[serde(default)]
    sql: String,
    target_table: Option<String>,
}

async fn create_snapshot(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<CreateSnapshotRequest>,
) -> Result<(StatusCode, Json<SnapshotMetadata>), (StatusCode, Json<ErrorBody>)> {
    let meta = state
        .create_snapshot(&id, &req.label, &req.sql, req.target_table.as_deref())
        .await
        .map_err(map_error)?;
    Ok((StatusCode::CREATED, Json(meta)))
}

async fn rollback_snapshot(
    State(state): State<AppState>,
    Path((id, snap_id)): Path<(String, String)>,
) -> Result<Json<Value>, (StatusCode, Json<ErrorBody>)> {
    let report = state
        .rollback_snapshot(&id, &snap_id)
        .await
        .map_err(map_error)?;
    Ok(Json(serde_json::to_value(report).unwrap_or(Value::Null)))
}

async fn list_services(State(state): State<AppState>) -> Json<Value> {
    let services = state.process_manager.list_services().await;
    Json(serde_json::to_value(services).unwrap_or(Value::Array(vec![])))
}

async fn list_local_engines(State(state): State<AppState>) -> Json<Value> {
    let engines = omnidb_core::manager::detect_local_engines(&state).await;
    Json(serde_json::to_value(engines).unwrap_or(Value::Array(vec![])))
}

#[derive(Deserialize)]
struct InstallLocalEngineRequest {
    engine: DatabaseEngine,
}

async fn install_local_engine_route(
    State(state): State<AppState>,
    Json(req): Json<InstallLocalEngineRequest>,
) -> (StatusCode, Json<Value>) {
    let mgr = state.binary_manager.clone();
    let engine = req.engine;
    tokio::spawn(async move {
        let _ = mgr.install_engine(engine, None).await;
    });
    (
        StatusCode::ACCEPTED,
        Json(json!({ "started": true, "engine": engine })),
    )
}

async fn install_status_route(State(state): State<AppState>) -> Json<Value> {
    let progress = state.binary_manager.all_progress().await;
    let logs = state.binary_manager.logs().await;
    Json(json!({
        "progress": progress,
        "logs": logs,
    }))
}

async fn clear_local_logs_route(State(state): State<AppState>) -> Json<Value> {
    state.binary_manager.clear_logs().await;
    Json(json!({ "cleared": true }))
}

#[derive(Deserialize)]
struct StartLocalEngineRequest {
    engine: DatabaseEngine,
    port: Option<u16>,
    #[serde(default = "default_true")]
    auto_connect: bool,
}

fn default_true() -> bool {
    true
}

async fn start_local_engine_route(
    State(state): State<AppState>,
    Json(req): Json<StartLocalEngineRequest>,
) -> Result<Json<Value>, (StatusCode, Json<ErrorBody>)> {
    let started = omnidb_core::manager::start_local_engine(
        &state,
        req.engine,
        req.port,
        req.auto_connect,
    )
    .await
    .map_err(map_error)?;
    Ok(Json(serde_json::to_value(started).unwrap_or(Value::Null)))
}

async fn stop_service(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<ErrorBody>)> {
    state
        .process_manager
        .stop_service(&id)
        .await
        .map_err(map_error)?;
    Ok(Json(json!({ "stopped": true, "id": id })))
}

async fn list_workspace_projects(State(state): State<AppState>) -> Json<Value> {
    let projects = state.workspace_manager.list_projects().await;
    Json(serde_json::to_value(projects).unwrap_or(Value::Array(vec![])))
}

#[derive(Deserialize)]
struct ScanWorkspaceRequest {
    path: String,
}

async fn scan_workspace_project(
    State(state): State<AppState>,
    Json(req): Json<ScanWorkspaceRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<ErrorBody>)> {
    let dir = std::path::PathBuf::from(req.path.trim());
    let parsed = omnidb_core::manager::scan_project_dir(&dir).map_err(map_error)?;
    let saved = state.workspace_manager.register_project(parsed).await;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::to_value(saved).unwrap_or(Value::Null)),
    ))
}

#[derive(Deserialize)]
struct ActivateWorkspaceRequest {
    id: String,
}

async fn activate_workspace_project(
    State(state): State<AppState>,
    Json(req): Json<ActivateWorkspaceRequest>,
) -> Result<Json<Value>, (StatusCode, Json<ErrorBody>)> {
    let (project, started) = state
        .workspace_manager
        .activate_project(&state, &req.id)
        .await
        .map_err(map_error)?;
    Ok(Json(json!({
        "project": project,
        "started": started
    })))
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum WsInbound {
    Ping,
    Query {
        connection_id: String,
        query: String,
        #[serde(default)]
        pii_blur: bool,
    },
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

async fn handle_ws(mut socket: WebSocket, state: AppState) {
    while let Some(Ok(msg)) = socket.recv().await {
        let Message::Text(text) = msg else {
            continue;
        };
        let reply = match serde_json::from_str::<WsInbound>(&text) {
            Ok(WsInbound::Ping) => json!({ "type": "pong" }),
            Ok(WsInbound::Query {
                connection_id,
                query,
                pii_blur,
            }) => match state.execute_query(&connection_id, &query).await {
                Ok(res) => json!({
                    "type": "query_result",
                    "result": mask_result_if_requested(res, pii_blur)
                }),
                Err(err) => json!({ "type": "error", "error": err.to_string() }),
            },
            Err(err) => json!({ "type": "error", "error": format!("invalid message: {err}") }),
        };
        if socket.send(Message::Text(reply.to_string().into())).await.is_err() {
            break;
        }
    }
}

async fn static_handler(uri: Uri) -> Response {
    let raw_path = uri.path().trim_start_matches('/');
    if raw_path.starts_with("api/") {
        return (
            StatusCode::NOT_FOUND,
            Json(ErrorBody {
                error: "api route not found".to_string(),
            }),
        )
            .into_response();
    }

    let path = if raw_path.is_empty() {
        "index.html"
    } else {
        raw_path
    };

    if let Some(asset) = WebAssets::get(path) {
        let mime = mime_guess::from_path(path).first_or_octet_stream();
        return (
            [(header::CONTENT_TYPE, mime.as_ref().to_string())],
            asset.data.into_owned(),
        )
            .into_response();
    }

    // SPA fallback to index.html for client-side routes.
    if let Some(index) = WebAssets::get("index.html") {
        return (
            [(header::CONTENT_TYPE, "text/html; charset=utf-8".to_string())],
            index.data.into_owned(),
        )
            .into_response();
    }

    (
        StatusCode::NOT_FOUND,
        "Web UI assets not built yet. Run `cd apps/web && npm run build`.",
    )
        .into_response()
}

