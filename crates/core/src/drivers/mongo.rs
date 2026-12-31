use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use futures_util::TryStreamExt;
use mongodb::bson::{self, doc, Bson, Document};
use mongodb::options::ClientOptions;
use mongodb::Client;
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::drivers::{
    ColumnInfo, ConnectionConfig, DatabaseDriver, DatabaseEngine, QueryResult, SchemaInfo,
    TableInfo,
};
use crate::error::{OmniError, Result};
use crate::security::pii::detect_pii_columns;

pub struct MongoDriver {
    client: Client,
    database: String,
}

#[derive(Debug, Deserialize)]
struct MongoCommandInput {
    #[serde(default)]
    collection: Option<String>,
    #[serde(default = "default_action")]
    action: String,
    #[serde(default)]
    filter: Option<Value>,
    #[serde(default)]
    document: Option<Value>,
    #[serde(default)]
    pipeline: Option<Vec<Value>>,
    #[serde(default)]
    command: Option<Value>,
    #[serde(default = "default_limit")]
    limit: i64,
}

fn default_action() -> String {
    "find".to_string()
}

fn default_limit() -> i64 {
    100
}

fn build_mongo_uri(config: &ConnectionConfig) -> String {
    if let Some(uri) = config.uri.as_deref().filter(|s| !s.trim().is_empty()) {
        return uri.trim().to_string();
    }
    let host = config.host.as_deref().unwrap_or("127.0.0.1");
    let port = config.port.unwrap_or(27017);
    let db = config.database.as_deref().unwrap_or("admin");
    match (config.username.as_deref(), config.password.as_deref()) {
        (Some(user), Some(pass)) if !user.is_empty() => {
            format!("mongodb://{user}:{pass}@{host}:{port}/{db}")
        }
        _ => format!("mongodb://{host}:{port}/{db}"),
    }
}

impl MongoDriver {
    pub async fn connect(config: &ConnectionConfig) -> Result<Self> {
        let uri = build_mongo_uri(config);
        let mut opts = ClientOptions::parse(&uri)
            .await
            .map_err(|e| OmniError::Connection(e.to_string()))?;
        opts.connect_timeout = Some(Duration::from_secs(8));
        opts.server_selection_timeout = Some(Duration::from_secs(8));
        let client = Client::with_options(opts)
            .map_err(|e| OmniError::Connection(e.to_string()))?;
        let database = config
            .database
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "admin".to_string());

        let driver = Self { client, database };
        driver.ping().await?;
        Ok(driver)
    }
}

/// Converts a BSON value into clean JSON without MongoDB Extended JSON wrappers
/// for common types (`ObjectId`, `DateTime`).
pub fn bson_to_json(val: &Bson) -> Value {
    match val {
        Bson::Null | Bson::Undefined => Value::Null,
        Bson::Boolean(b) => Value::Bool(*b),
        Bson::Int32(i) => Value::from(*i),
        Bson::Int64(i) => Value::from(*i),
        Bson::Double(f) => serde_json::Number::from_f64(*f)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        Bson::String(s) => Value::String(s.clone()),
        Bson::ObjectId(oid) => Value::String(oid.to_hex()),
        Bson::DateTime(dt) => dt
            .try_to_rfc3339_string()
            .map(Value::String)
            .unwrap_or_else(|_| Value::String(dt.timestamp_millis().to_string())),
        Bson::Array(arr) => Value::Array(arr.iter().map(bson_to_json).collect()),
        Bson::Document(doc) => {
            let mut map = Map::with_capacity(doc.len());
            for (k, v) in doc {
                map.insert(k.clone(), bson_to_json(v));
            }
            Value::Object(map)
        }
        other => bson::to_bson(other)
            .ok()
            .map(|b| b.into_relaxed_extjson())
            .unwrap_or(Value::Null),
    }
}

/// Normalizes heterogeneous BSON documents into rectangular `(columns, rows)`.
/// `_id` is always placed first when present; remaining keys are sorted deterministically.
pub fn normalize_documents(docs: &[Document]) -> (Vec<String>, Vec<Vec<Value>>) {
    let mut has_id = false;
    let mut keys = BTreeSet::new();
    for doc in docs {
        for key in doc.keys() {
            if key == "_id" {
                has_id = true;
            } else {
                keys.insert(key.clone());
            }
        }
    }

    let mut columns = Vec::with_capacity(keys.len() + usize::from(has_id));
    if has_id {
        columns.push("_id".to_string());
    }
    columns.extend(keys);

    let rows = docs
        .iter()
        .map(|doc| {
            columns
                .iter()
                .map(|col| doc.get(col).map(bson_to_json).unwrap_or(Value::Null))
                .collect()
        })
        .collect();

    (columns, rows)
}

fn json_to_doc(val: Option<Value>) -> Result<Document> {
    match val {
        None | Some(Value::Null) => Ok(Document::new()),
        Some(v) => bson::to_document(&v)
            .map_err(|e| OmniError::InvalidInput(format!("invalid bson document: {e}"))),
    }
}

fn parse_input(query: &str) -> Result<MongoCommandInput> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Err(OmniError::InvalidInput("query cannot be empty".into()));
    }
    if trimmed.starts_with('{') {
        serde_json::from_str::<MongoCommandInput>(trimmed)
            .map_err(|e| OmniError::InvalidInput(format!("invalid mongo query json: {e}")))
    } else {
        Ok(MongoCommandInput {
            collection: Some(trimmed.to_string()),
            action: "find".to_string(),
            filter: None,
            document: None,
            pipeline: None,
            command: None,
            limit: default_limit(),
        })
    }
}

#[async_trait]
impl DatabaseDriver for MongoDriver {
    fn engine(&self) -> DatabaseEngine {
        DatabaseEngine::MongoDb
    }

    async fn ping(&self) -> Result<()> {
        self.client
            .database(&self.database)
            .run_command(doc! { "ping": 1 })
            .await
            .map_err(|e| OmniError::Connection(e.to_string()))?;
        Ok(())
    }

    async fn execute_query(&self, query: &str) -> Result<QueryResult> {
        let start = Instant::now();
        let input = parse_input(query)?;
        let db = self.client.database(&self.database);

        match input.action.as_str() {
            "find" => {
                let col_name = input
                    .collection
                    .ok_or_else(|| OmniError::InvalidInput("collection is required for find".into()))?;
                let filter = json_to_doc(input.filter)?;
                let mut cursor = db
                    .collection::<Document>(&col_name)
                    .find(filter)
                    .limit(input.limit.max(1))
                    .await
                    .map_err(|e| OmniError::Query(e.to_string()))?;
                let mut docs = Vec::new();
                while let Some(doc) = cursor
                    .try_next()
                    .await
                    .map_err(|e| OmniError::Query(e.to_string()))?
                {
                    docs.push(doc);
                }
                let (columns, rows) = normalize_documents(&docs);
                let pii_columns = detect_pii_columns(&columns);
                Ok(QueryResult {
                    columns,
                    rows,
                    affected_rows: 0,
                    execution_time_ms: start.elapsed().as_millis() as u64,
                    pii_columns,
                })
            }
            "insertOne" => {
                let col_name = input.collection.ok_or_else(|| {
                    OmniError::InvalidInput("collection is required for insertOne".into())
                })?;
                let doc = json_to_doc(input.document)?;
                db.collection::<Document>(&col_name)
                    .insert_one(doc)
                    .await
                    .map_err(|e| OmniError::Query(e.to_string()))?;
                Ok(QueryResult::empty(1, start.elapsed().as_millis() as u64))
            }
            "deleteMany" => {
                let col_name = input.collection.ok_or_else(|| {
                    OmniError::InvalidInput("collection is required for deleteMany".into())
                })?;
                let filter = json_to_doc(input.filter)?;
                let res = db
                    .collection::<Document>(&col_name)
                    .delete_many(filter)
                    .await
                    .map_err(|e| OmniError::Query(e.to_string()))?;
                Ok(QueryResult::empty(
                    res.deleted_count,
                    start.elapsed().as_millis() as u64,
                ))
            }
            "aggregate" => {
                let col_name = input.collection.ok_or_else(|| {
                    OmniError::InvalidInput("collection is required for aggregate".into())
                })?;
                let stages_json = input.pipeline.unwrap_or_default();
                let mut stages = Vec::with_capacity(stages_json.len());
                for stage in stages_json {
                    stages.push(json_to_doc(Some(stage))?);
                }
                let mut cursor = db
                    .collection::<Document>(&col_name)
                    .aggregate(stages)
                    .await
                    .map_err(|e| OmniError::Query(e.to_string()))?;
                let mut docs = Vec::new();
                while let Some(doc) = cursor
                    .try_next()
                    .await
                    .map_err(|e| OmniError::Query(e.to_string()))?
                {
                    docs.push(doc);
                }
                let (columns, rows) = normalize_documents(&docs);
                let pii_columns = detect_pii_columns(&columns);
                Ok(QueryResult {
                    columns,
                    rows,
                    affected_rows: 0,
                    execution_time_ms: start.elapsed().as_millis() as u64,
                    pii_columns,
                })
            }
            "command" => {
                let cmd = json_to_doc(input.command)?;
                let res = db
                    .run_command(cmd)
                    .await
                    .map_err(|e| OmniError::Query(e.to_string()))?;
                let (columns, rows) = normalize_documents(&[res]);
                let pii_columns = detect_pii_columns(&columns);
                Ok(QueryResult {
                    columns,
                    rows,
                    affected_rows: 0,
                    execution_time_ms: start.elapsed().as_millis() as u64,
                    pii_columns,
                })
            }
            other => Err(OmniError::InvalidInput(format!(
                "unsupported mongo action: {other}"
            ))),
        }
    }

    async fn list_schema(&self) -> Result<SchemaInfo> {
        let db = self.client.database(&self.database);
        let names = db
            .list_collection_names()
            .await
            .map_err(|e| OmniError::Query(e.to_string()))?;

        let mut tables = Vec::with_capacity(names.len());
        for name in names {
            let mut field_names = BTreeSet::new();
            if let Ok(mut cursor) = db
                .collection::<Document>(&name)
                .find(Document::new())
                .limit(5)
                .await
            {
                while let Ok(Some(doc)) = cursor.try_next().await {
                    for k in doc.keys() {
                        field_names.insert(k.clone());
                    }
                }
            }
            let columns = field_names
                .into_iter()
                .map(|col_name| ColumnInfo {
                    is_primary_key: col_name == "_id",
                    name: col_name,
                    data_type: "bson".to_string(),
                    nullable: true,
                    foreign_key_table: None,
                    foreign_key_column: None,
                })
                .collect();

            tables.push(TableInfo {
                schema: Some(self.database.clone()),
                name,
                kind: "collection".to_string(),
                columns,
            });
        }

        Ok(SchemaInfo {
            database: Some(self.database.clone()),
            databases: vec![self.database.clone()],
            tables,
        })
    }

    async fn close(&self) -> Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn normalizes_heterogeneous_documents_with_id_first() {
        let oid = bson::oid::ObjectId::new();
        let docs = vec![
            doc! { "name": "Alice", "_id": oid, "email": "alice@example.com" },
            doc! { "name": "Bob", "meta": { "role": "admin" } },
        ];
        let (cols, rows) = normalize_documents(&docs);
        assert_eq!(cols, vec!["_id", "email", "meta", "name"]);
        assert_eq!(detect_pii_columns(&cols), vec![1]);
        assert_eq!(rows[0][0], json!(oid.to_hex()));
        assert_eq!(rows[0][1], json!("alice@example.com"));
        assert_eq!(rows[0][2], Value::Null);
        assert_eq!(rows[0][3], json!("Alice"));
        assert_eq!(rows[1][0], Value::Null);
        assert_eq!(rows[1][2], json!({ "role": "admin" }));
    }

    #[test]
    fn parses_bare_collection_name_and_json_command() {
        let bare = parse_input("users").unwrap();
        assert_eq!(bare.collection.as_deref(), Some("users"));
        assert_eq!(bare.action, "find");

        let json_cmd = parse_input(r#"{"collection":"orders","action":"find","limit":20}"#).unwrap();
        assert_eq!(json_cmd.collection.as_deref(), Some("orders"));
        assert_eq!(json_cmd.limit, 20);
    }
}

