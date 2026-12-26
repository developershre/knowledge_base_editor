use serde::{Deserialize, Serialize};

/// Target database engine for schema & query generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DbEngine {
    #[default]
    Sql,
    Postgres,
    MongoDb,
}

impl DbEngine {
    pub const ALL: [Self; 3] = [Self::Sql, Self::Postgres, Self::MongoDb];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Sql => "SQL",
            Self::Postgres => "PostgreSQL",
            Self::MongoDb => "MongoDB",
        }
    }

    pub const fn file_ext(self) -> &'static str {
        match self {
            Self::Sql | Self::Postgres => "sql",
            Self::MongoDb => "js",
        }
    }

    pub const fn dialect_hint(self) -> &'static str {
        match self {
            Self::Sql => "SQL DDL (CREATE TABLE / INDEX)",
            Self::Postgres => "PostgreSQL DDL (CREATE TABLE / INDEX)",
            Self::MongoDb => "MongoDB (Mongoose Schema & Models)",
        }
    }
}

/// Logical field/column type mapped cleanly across SQL, PostgreSQL, and MongoDB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldType {
    #[default]
    Id,
    Text,
    Integer,
    Float,
    Boolean,
    Timestamp,
    Json,
    Array,
    ObjectId,
}

impl FieldType {
    pub const ALL: [Self; 9] = [
        Self::Id,
        Self::Text,
        Self::Integer,
        Self::Float,
        Self::Boolean,
        Self::Timestamp,
        Self::Json,
        Self::Array,
        Self::ObjectId,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Id => "ID / UUID",
            Self::Text => "Text",
            Self::Integer => "Integer",
            Self::Float => "Float",
            Self::Boolean => "Boolean",
            Self::Timestamp => "Timestamp",
            Self::Json => "JSON",
            Self::Array => "Array",
            Self::ObjectId => "ObjectId",
        }
    }

    pub const fn sql_type(self, engine: DbEngine) -> &'static str {
        match (engine, self) {
            (DbEngine::Postgres, Self::Id) => "UUID",
            (DbEngine::Postgres, Self::Text) => "TEXT",
            (DbEngine::Postgres, Self::Integer) => "BIGINT",
            (DbEngine::Postgres, Self::Float) => "DOUBLE PRECISION",
            (DbEngine::Postgres, Self::Boolean) => "BOOLEAN",
            (DbEngine::Postgres, Self::Timestamp) => "TIMESTAMPTZ",
            (DbEngine::Postgres, Self::Json) => "JSONB",
            (DbEngine::Postgres, Self::Array) => "TEXT[]",
            (DbEngine::Postgres, Self::ObjectId) => "VARCHAR(24)",

            (_, Self::Id) => "TEXT",
            (_, Self::Text) => "TEXT",
            (_, Self::Integer) => "INTEGER",
            (_, Self::Float) => "REAL",
            (_, Self::Boolean) => "BOOLEAN",
            (_, Self::Timestamp) => "DATETIME",
            (_, Self::Json) => "TEXT",
            (_, Self::Array) => "TEXT",
            (_, Self::ObjectId) => "TEXT",
        }
    }

    pub const fn mongo_bson_type(self) -> &'static str {
        match self {
            Self::Id | Self::Text | Self::Json => "string",
            Self::Integer => "int",
            Self::Float => "double",
            Self::Boolean => "bool",
            Self::Timestamp => "date",
            Self::Array => "array",
            Self::ObjectId => "objectId",
        }
    }

    pub const fn mongoose_type(self) -> &'static str {
        match self {
            Self::Id | Self::ObjectId => "Schema.Types.ObjectId",
            Self::Text => "String",
            Self::Integer | Self::Float => "Number",
            Self::Boolean => "Boolean",
            Self::Timestamp => "Date",
            Self::Json => "Schema.Types.Mixed",
            Self::Array => "[String]",
        }
    }

    pub fn from_type_str(raw: &str) -> Self {
        let up = raw.trim().to_ascii_uppercase();
        if up.ends_with("[]") || up.starts_with('[') || up == "ARRAY" {
            return Self::Array;
        }
        if up.contains("OBJECTID") {
            return Self::ObjectId;
        }
        if up.contains("UUID") {
            return Self::Id;
        }
        if up.contains("JSON") || up.contains("MIXED") || up == "OBJECT" {
            return Self::Json;
        }
        if up.contains("BOOL") {
            return Self::Boolean;
        }
        if up.contains("TIMESTAMP") || up.contains("DATETIME") || up == "DATE" || up.contains("TIME") {
            return Self::Timestamp;
        }
        if up.contains("INT") || up.contains("SERIAL") || up == "LONG" || up == "NUMBER" {
            return Self::Integer;
        }
        if up.contains("FLOAT")
            || up.contains("DOUBLE")
            || up.contains("REAL")
            || up.contains("DECIMAL")
            || up.contains("NUMERIC")
        {
            return Self::Float;
        }
        Self::Text
    }
}

/// Column or document field definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DbColumn {
    pub name: String,
    pub field_type: FieldType,
    #[serde(default)]
    pub raw_type: Option<String>,
    pub primary_key: bool,
    pub nullable: bool,
    pub unique: bool,
    pub indexed: bool,
    #[serde(default)]
    pub default_value: String,
    #[serde(default)]
    pub ref_table: Option<String>,
    #[serde(default)]
    pub ref_column: Option<String>,
}

impl DbColumn {
    pub fn new(name: impl Into<String>, field_type: FieldType) -> Self {
        Self {
            name: name.into(),
            field_type,
            raw_type: None,
            primary_key: false,
            nullable: true,
            unique: false,
            indexed: false,
            default_value: String::new(),
            ref_table: None,
            ref_column: None,
        }
    }

    pub fn display_type(&self, engine: DbEngine) -> &str {
        if let Some(ref raw) = self.raw_type {
            if !raw.trim().is_empty() {
                return raw.as_str();
            }
        }
        if engine == DbEngine::MongoDb {
            self.field_type.mongoose_type()
        } else {
            self.field_type.sql_type(engine)
        }
    }
}

/// Table (SQL/PostgreSQL) or Collection (MongoDB) positioned on the visual ERD canvas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DbTable {
    pub id: String,
    pub name: String,
    pub columns: Vec<DbColumn>,
    #[serde(default = "default_table_x")]
    pub x: f64,
    #[serde(default = "default_table_y")]
    pub y: f64,
    #[serde(default = "default_table_color")]
    pub color: String,
}

const fn default_table_x() -> f64 {
    80.0
}

const fn default_table_y() -> f64 {
    80.0
}

fn default_table_color() -> String {
    "#3b82f6".to_string()
}

pub const ERD_PALETTE: [&str; 6] = [
    "#3b82f6", "#10b981", "#8b5cf6", "#f59e0b", "#ec4899", "#06b6d4",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaDiagnostic {
    pub line: usize,
    pub message: String,
    pub is_error: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SchemaParseResult {
    pub document: DbSchemaDocument,
    pub diagnostics: Vec<SchemaDiagnostic>,
}

/// Complete visual database schema document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DbSchemaDocument {
    pub name: String,
    pub engine: DbEngine,
    pub tables: Vec<DbTable>,
}

impl Default for DbSchemaDocument {
    fn default() -> Self {
        Self::starter_blog()
    }
}

impl DbSchemaDocument {
    pub fn starter_blog() -> Self {
        Self {
            name: "blog_platform".to_string(),
            engine: DbEngine::Postgres,
            tables: vec![
                DbTable {
                    id: "tbl_users".to_string(),
                    name: "users".to_string(),
                    x: 80.0,
                    y: 90.0,
                    color: "#3b82f6".to_string(),
                    columns: vec![
                        DbColumn {
                            primary_key: true,
                            nullable: false,
                            ..DbColumn::new("id", FieldType::Id)
                        },
                        DbColumn {
                            nullable: false,
                            unique: true,
                            indexed: true,
                            ..DbColumn::new("email", FieldType::Text)
                        },
                        DbColumn {
                            nullable: false,
                            ..DbColumn::new("display_name", FieldType::Text)
                        },
                        DbColumn {
                            nullable: false,
                            default_value: "CURRENT_TIMESTAMP".to_string(),
                            ..DbColumn::new("created_at", FieldType::Timestamp)
                        },
                    ],
                },
                DbTable {
                    id: "tbl_posts".to_string(),
                    name: "posts".to_string(),
                    x: 430.0,
                    y: 70.0,
                    color: "#10b981".to_string(),
                    columns: vec![
                        DbColumn {
                            primary_key: true,
                            nullable: false,
                            ..DbColumn::new("id", FieldType::Id)
                        },
                        DbColumn {
                            nullable: false,
                            indexed: true,
                            ref_table: Some("users".to_string()),
                            ref_column: Some("id".to_string()),
                            ..DbColumn::new("author_id", FieldType::Id)
                        },
                        DbColumn {
                            nullable: false,
                            ..DbColumn::new("title", FieldType::Text)
                        },
                        DbColumn {
                            nullable: false,
                            default_value: "false".to_string(),
                            ..DbColumn::new("published", FieldType::Boolean)
                        },
                        DbColumn {
                            nullable: true,
                            ..DbColumn::new("tags", FieldType::Array)
                        },
                    ],
                },
                DbTable {
                    id: "tbl_comments".to_string(),
                    name: "comments".to_string(),
                    x: 430.0,
                    y: 340.0,
                    color: "#8b5cf6".to_string(),
                    columns: vec![
                        DbColumn {
                            primary_key: true,
                            nullable: false,
                            ..DbColumn::new("id", FieldType::Id)
                        },
                        DbColumn {
                            nullable: false,
                            indexed: true,
                            ref_table: Some("posts".to_string()),
                            ref_column: Some("id".to_string()),
                            ..DbColumn::new("post_id", FieldType::Id)
                        },
                        DbColumn {
                            nullable: false,
                            indexed: true,
                            ref_table: Some("users".to_string()),
                            ref_column: Some("id".to_string()),
                            ..DbColumn::new("user_id", FieldType::Id)
                        },
                        DbColumn {
                            nullable: false,
                            ..DbColumn::new("body", FieldType::Text)
                        },
                    ],
                },
            ],
        }
    }

    pub fn starter_ecommerce(engine: DbEngine) -> Self {
        Self {
            name: "ecommerce_core".to_string(),
            engine,
            tables: vec![
                DbTable {
                    id: "tbl_customers".to_string(),
                    name: "customers".to_string(),
                    x: 70.0,
                    y: 80.0,
                    color: "#3b82f6".to_string(),
                    columns: vec![
                        DbColumn { primary_key: true, nullable: false, ..DbColumn::new("id", FieldType::Id) },
                        DbColumn { nullable: false, unique: true, indexed: true, ..DbColumn::new("email", FieldType::Text) },
                        DbColumn { nullable: false, ..DbColumn::new("full_name", FieldType::Text) },
                        DbColumn { nullable: false, default_value: "CURRENT_TIMESTAMP".to_string(), ..DbColumn::new("created_at", FieldType::Timestamp) },
                    ],
                },
                DbTable {
                    id: "tbl_products".to_string(),
                    name: "products".to_string(),
                    x: 70.0,
                    y: 330.0,
                    color: "#f59e0b".to_string(),
                    columns: vec![
                        DbColumn { primary_key: true, nullable: false, ..DbColumn::new("id", FieldType::Id) },
                        DbColumn { nullable: false, unique: true, ..DbColumn::new("sku", FieldType::Text) },
                        DbColumn { nullable: false, ..DbColumn::new("name", FieldType::Text) },
                        DbColumn { nullable: false, ..DbColumn::new("price_cents", FieldType::Integer) },
                        DbColumn { nullable: false, default_value: "0".to_string(), ..DbColumn::new("stock", FieldType::Integer) },
                    ],
                },
                DbTable {
                    id: "tbl_orders".to_string(),
                    name: "orders".to_string(),
                    x: 410.0,
                    y: 80.0,
                    color: "#10b981".to_string(),
                    columns: vec![
                        DbColumn { primary_key: true, nullable: false, ..DbColumn::new("id", FieldType::Id) },
                        DbColumn {
                            nullable: false,
                            indexed: true,
                            ref_table: Some("customers".to_string()),
                            ref_column: Some("id".to_string()),
                            ..DbColumn::new("customer_id", FieldType::Id)
                        },
                        DbColumn { nullable: false, default_value: "'pending'".to_string(), ..DbColumn::new("status", FieldType::Text) },
                        DbColumn { nullable: false, ..DbColumn::new("total_cents", FieldType::Integer) },
                        DbColumn { nullable: false, default_value: "CURRENT_TIMESTAMP".to_string(), ..DbColumn::new("ordered_at", FieldType::Timestamp) },
                    ],
                },
                DbTable {
                    id: "tbl_order_items".to_string(),
                    name: "order_items".to_string(),
                    x: 410.0,
                    y: 340.0,
                    color: "#8b5cf6".to_string(),
                    columns: vec![
                        DbColumn { primary_key: true, nullable: false, ..DbColumn::new("id", FieldType::Id) },
                        DbColumn {
                            nullable: false,
                            indexed: true,
                            ref_table: Some("orders".to_string()),
                            ref_column: Some("id".to_string()),
                            ..DbColumn::new("order_id", FieldType::Id)
                        },
                        DbColumn {
                            nullable: false,
                            indexed: true,
                            ref_table: Some("products".to_string()),
                            ref_column: Some("id".to_string()),
                            ..DbColumn::new("product_id", FieldType::Id)
                        },
                        DbColumn { nullable: false, ..DbColumn::new("quantity", FieldType::Integer) },
                        DbColumn { nullable: false, ..DbColumn::new("unit_price_cents", FieldType::Integer) },
                    ],
                },
            ],
        }
    }

    pub fn starter_auth(engine: DbEngine) -> Self {
        Self {
            name: "auth_rbac".to_string(),
            engine,
            tables: vec![
                DbTable {
                    id: "tbl_users".to_string(),
                    name: "users".to_string(),
                    x: 70.0,
                    y: 80.0,
                    color: "#3b82f6".to_string(),
                    columns: vec![
                        DbColumn { primary_key: true, nullable: false, ..DbColumn::new("id", FieldType::Id) },
                        DbColumn { nullable: false, unique: true, indexed: true, ..DbColumn::new("email", FieldType::Text) },
                        DbColumn { nullable: false, ..DbColumn::new("password_hash", FieldType::Text) },
                        DbColumn { nullable: false, default_value: "true".to_string(), ..DbColumn::new("is_active", FieldType::Boolean) },
                    ],
                },
                DbTable {
                    id: "tbl_roles".to_string(),
                    name: "roles".to_string(),
                    x: 70.0,
                    y: 330.0,
                    color: "#ec4899".to_string(),
                    columns: vec![
                        DbColumn { primary_key: true, nullable: false, ..DbColumn::new("id", FieldType::Id) },
                        DbColumn { nullable: false, unique: true, ..DbColumn::new("name", FieldType::Text) },
                        DbColumn { nullable: true, ..DbColumn::new("permissions", FieldType::Json) },
                    ],
                },
                DbTable {
                    id: "tbl_user_roles".to_string(),
                    name: "user_roles".to_string(),
                    x: 410.0,
                    y: 250.0,
                    color: "#8b5cf6".to_string(),
                    columns: vec![
                        DbColumn { primary_key: true, nullable: false, ..DbColumn::new("id", FieldType::Id) },
                        DbColumn {
                            nullable: false,
                            indexed: true,
                            ref_table: Some("users".to_string()),
                            ref_column: Some("id".to_string()),
                            ..DbColumn::new("user_id", FieldType::Id)
                        },
                        DbColumn {
                            nullable: false,
                            indexed: true,
                            ref_table: Some("roles".to_string()),
                            ref_column: Some("id".to_string()),
                            ..DbColumn::new("role_id", FieldType::Id)
                        },
                    ],
                },
                DbTable {
                    id: "tbl_sessions".to_string(),
                    name: "sessions".to_string(),
                    x: 410.0,
                    y: 70.0,
                    color: "#06b6d4".to_string(),
                    columns: vec![
                        DbColumn { primary_key: true, nullable: false, ..DbColumn::new("id", FieldType::Id) },
                        DbColumn {
                            nullable: false,
                            indexed: true,
                            ref_table: Some("users".to_string()),
                            ref_column: Some("id".to_string()),
                            ..DbColumn::new("user_id", FieldType::Id)
                        },
                        DbColumn { nullable: false, unique: true, ..DbColumn::new("token_hash", FieldType::Text) },
                        DbColumn { nullable: false, ..DbColumn::new("expires_at", FieldType::Timestamp) },
                    ],
                },
            ],
        }
    }

    /// Dependency-aware auto layout: root tables on the left, dependent tables to the right.
    pub fn auto_layout(&mut self) {
        let mut depths = vec![0usize; self.tables.len()];
        for _ in 0..self.tables.len() {
            for i in 0..self.tables.len() {
                let mut max_dep = 0usize;
                for col in &self.tables[i].columns {
                    if let Some(ref rt) = col.ref_table {
                        if let Some(j) = self
                            .tables
                            .iter()
                            .position(|t| t.name.eq_ignore_ascii_case(rt))
                        {
                            if j != i {
                                max_dep = max_dep.max(depths[j] + 1);
                            }
                        }
                    }
                }
                if max_dep > depths[i] {
                    depths[i] = max_dep.min(4);
                }
            }
        }

        let mut layer_counts = std::collections::HashMap::<usize, usize>::new();
        let col_w = 340.0_f64;
        let row_h = 250.0_f64;
        for (i, t) in self.tables.iter_mut().enumerate() {
            let layer = depths[i];
            let slot = *layer_counts.get(&layer).unwrap_or(&0);
            layer_counts.insert(layer, slot + 1);
            t.x = 70.0 + (layer as f64) * col_w;
            t.y = 70.0 + (slot as f64) * row_h;
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn from_json(raw: &str) -> Self {
        serde_json::from_str(raw).unwrap_or_default()
    }

    /// Generate DDL / schema script for the selected [`DbEngine`].
    pub fn generate_code(&self) -> String {
        match self.engine {
            DbEngine::Sql | DbEngine::Postgres => self.generate_sql(),
            DbEngine::MongoDb => self.generate_mongodb(),
        }
    }

    /// Parse user-authored SQL, PostgreSQL, or MongoDB schema code into a [`DbSchemaDocument`],
    /// preserving existing canvas positions & colors for matching tables.
    pub fn parse_from_code(&self, code: &str) -> SchemaParseResult {
        match self.engine {
            DbEngine::Sql | DbEngine::Postgres => self.parse_sql(code),
            DbEngine::MongoDb => self.parse_mongodb(code),
        }
    }

    fn preserve_layout(&self, tables: &mut [DbTable]) {
        let mut next_new_idx = 0usize;
        for (idx, t) in tables.iter_mut().enumerate() {
            if let Some(prev) = self
                .tables
                .iter()
                .find(|old| old.name.eq_ignore_ascii_case(&t.name))
            {
                t.x = prev.x;
                t.y = prev.y;
                t.color = prev.color.clone();
            } else {
                let col = next_new_idx % 3;
                let row = next_new_idx / 3;
                t.x = 80.0 + (col as f64) * 330.0;
                t.y = 80.0 + (row as f64) * 250.0;
                t.color = ERD_PALETTE[idx % ERD_PALETTE.len()].to_string();
                next_new_idx += 1;
            }
        }
    }

    fn parse_sql(&self, code: &str) -> SchemaParseResult {
        let mut diagnostics = Vec::new();
        let mut schema_name = self.name.clone();

        // Check header comment for schema name
        for line in code.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed
                .strip_prefix("-- PostgreSQL Schema:")
                .or_else(|| trimmed.strip_prefix("-- SQL Schema:"))
            {
                let candidate = rest.trim();
                if !candidate.is_empty() {
                    schema_name = candidate.to_string();
                }
                break;
            }
        }

        let stripped = strip_sql_comments(code);
        let statements = split_top_level_statements(&stripped);
        let mut tables: Vec<DbTable> = Vec::new();
        let mut pending_indexes: Vec<(String, String, bool)> = Vec::new();
        let mut pending_fks: Vec<(String, String, String, String)> = Vec::new();

        for (stmt_line, stmt) in statements {
            let trimmed = stmt.trim();
            if trimmed.is_empty() {
                continue;
            }
            let upper = trimmed.to_ascii_uppercase();

            if upper.starts_with("CREATE TABLE") {
                match parse_create_table_stmt(trimmed, tables.len()) {
                    Ok(tbl) => tables.push(tbl),
                    Err(msg) => diagnostics.push(SchemaDiagnostic {
                        line: stmt_line,
                        message: msg,
                        is_error: true,
                    }),
                }
            } else if upper.starts_with("CREATE UNIQUE INDEX") || upper.starts_with("CREATE INDEX") {
                let is_unique = upper.starts_with("CREATE UNIQUE INDEX");
                if let Some((tname, cols)) = parse_create_index_stmt(trimmed) {
                    for c in cols {
                        pending_indexes.push((tname.clone(), c, is_unique));
                    }
                }
            } else if upper.starts_with("ALTER TABLE") {
                if let Some((tname, col, rt, rc)) = parse_alter_table_fk(trimmed) {
                    pending_fks.push((tname, col, rt, rc));
                }
            } else if upper.starts_with("CREATE SCHEMA") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if let Some(last) = parts.last() {
                    schema_name = clean_ident(last);
                }
            }
        }

        // Apply indexes
        for (tname, cname, is_unique) in pending_indexes {
            if let Some(tbl) = tables.iter_mut().find(|t| t.name.eq_ignore_ascii_case(&tname)) {
                if let Some(col) = tbl.columns.iter_mut().find(|c| c.name.eq_ignore_ascii_case(&cname)) {
                    col.indexed = true;
                    if is_unique {
                        col.unique = true;
                    }
                }
            }
        }

        // Apply ALTER TABLE FKs
        for (tname, cname, rt, rc) in pending_fks {
            if let Some(tbl) = tables.iter_mut().find(|t| t.name.eq_ignore_ascii_case(&tname)) {
                if let Some(col) = tbl.columns.iter_mut().find(|c| c.name.eq_ignore_ascii_case(&cname)) {
                    col.ref_table = Some(rt);
                    col.ref_column = Some(rc);
                }
            }
        }

        // Validate FK targets
        let known_tables: Vec<String> = tables.iter().map(|t| t.name.to_ascii_lowercase()).collect();
        for tbl in &tables {
            for col in &tbl.columns {
                if let Some(ref rt) = col.ref_table {
                    if !known_tables.contains(&rt.to_ascii_lowercase()) {
                        diagnostics.push(SchemaDiagnostic {
                            line: 1,
                            message: format!(
                                "{}.{}: references unknown table '{}'",
                                tbl.name, col.name, rt
                            ),
                            is_error: false,
                        });
                    }
                }
            }
        }

        self.preserve_layout(&mut tables);

        SchemaParseResult {
            document: DbSchemaDocument {
                name: schema_name,
                engine: self.engine,
                tables,
            },
            diagnostics,
        }
    }

    fn parse_mongodb(&self, code: &str) -> SchemaParseResult {
        let mut diagnostics = Vec::new();
        let mut schema_name = self.name.clone();
        for line in code.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("// MongoDB Mongoose Schema:") {
                let candidate = rest.trim();
                if !candidate.is_empty() {
                    schema_name = candidate.to_string();
                }
                break;
            }
        }

        let stripped = strip_js_comments(code);

        // Parse use("db_name") if present
        if let Some(idx) = stripped.find("use(") {
            let after = &stripped[idx + 4..];
            if let Some(end) = after.find(')') {
                let candidate = clean_ident(&after[..end]);
                if !candidate.is_empty() {
                    schema_name = candidate;
                }
            }
        }

        let mut tables: Vec<DbTable> = Vec::new();
        let mut schema_var_to_table: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();

        // 1. Parse Mongoose: const XxxSchema = new Schema({ ... }) or new mongoose.Schema({ ... })
        let mut search_pos = 0usize;
        while let Some(rel_idx) = find_next_mongoose_schema(&stripped[search_pos..]) {
            let match_start = search_pos + rel_idx;
            let prefix = &stripped[..match_start];
            let var_name = extract_assigned_var(prefix).unwrap_or_else(|| format!("Model{}", tables.len() + 1));
            let after_kw = &stripped[match_start..];
            let Some(open_paren) = after_kw.find('(') else {
                break;
            };
            let after_paren = &after_kw[open_paren + 1..];
            let Some(open_brace) = after_paren.find('{') else {
                diagnostics.push(SchemaDiagnostic {
                    line: line_number_at(&stripped, match_start),
                    message: format!("Schema '{var_name}' missing fields object '{{'"),
                    is_error: true,
                });
                search_pos = match_start + open_paren + 1;
                continue;
            };
            if let Some(close_brace) = find_matching_brace(after_paren, open_brace) {
                let fields_block = &after_paren[open_brace + 1..close_brace];
                let table_name = var_name
                    .strip_suffix("Schema")
                    .or_else(|| var_name.strip_suffix("_schema"))
                    .unwrap_or(&var_name)
                    .to_ascii_lowercase();
                let tbl = parse_mongoose_schema_fields(&table_name, fields_block, tables.len());
                schema_var_to_table.insert(var_name, tbl.name.clone());
                tables.push(tbl);
                search_pos = match_start + open_paren + 1 + close_brace + 1;
            } else {
                diagnostics.push(SchemaDiagnostic {
                    line: line_number_at(&stripped, match_start),
                    message: format!("Unclosed '{{' in Mongoose Schema '{var_name}'"),
                    is_error: true,
                });
                break;
            }
        }

        // Map mongoose.model('ModelName', VarSchema) -> rename table if needed
        let mut model_pos = 0usize;
        while let Some(rel) = stripped[model_pos..].find("mongoose.model(") {
            let start = model_pos + rel + "mongoose.model(".len();
            if let Some(end) = stripped[start..].find(')') {
                let args = &stripped[start..start + end];
                if let Some((mname, svar)) = args.split_once(',') {
                    let clean_m = clean_ident(mname).to_ascii_lowercase();
                    let clean_v = clean_ident(svar);
                    if let Some(old_tname) = schema_var_to_table.get(&clean_v) {
                        if let Some(tbl) = tables.iter_mut().find(|t| t.name == *old_tname) {
                            if !clean_m.is_empty() {
                                tbl.name = clean_m;
                            }
                        }
                    }
                }
                model_pos = start + end;
            } else {
                break;
            }
        }

        // Parse <Var>.index({ field: 1 }, { unique: true })
        let mut midx_pos = 0usize;
        while let Some(rel) = stripped[midx_pos..].find(".index(") {
            let dot_pos = midx_pos + rel;
            let prefix = stripped[..dot_pos].trim_end();
            let var_name = prefix
                .rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()
                .unwrap_or("");
            let after = &stripped[dot_pos + ".index(".len()..];
            if let Some(close_paren) = after.find(')') {
                let args = &after[..close_paren];
                let is_unique = args.contains("unique: true") || args.contains("unique:true");
                if let Some(tname) = schema_var_to_table.get(var_name) {
                    if let (Some(ob), Some(cb)) = (args.find('{'), args.find('}')) {
                        for part in args[ob + 1..cb].split(',') {
                            if let Some((f, _)) = part.split_once(':') {
                                let fname = clean_ident(f);
                                if let Some(tbl) = tables.iter_mut().find(|t| &t.name == tname) {
                                    if let Some(col) = tbl
                                        .columns
                                        .iter_mut()
                                        .find(|c| c.name.eq_ignore_ascii_case(&fname))
                                    {
                                        col.indexed = true;
                                        if is_unique {
                                            col.unique = true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                midx_pos = dot_pos + ".index(".len() + close_paren;
            } else {
                break;
            }
        }

        // 2. Also support native db.createCollection(...) if no Mongoose schemas matched
        if tables.is_empty() {
            let mut c_pos = 0usize;
            while let Some(rel_idx) = stripped[c_pos..].find("db.createCollection(") {
                let start = c_pos + rel_idx + "db.createCollection(".len();
                let rest = &stripped[start..];
                let Some(comma_idx) = rest.find(',') else {
                    break;
                };
                let cname = clean_ident(&rest[..comma_idx]);
                let body_rest = &rest[comma_idx + 1..];
                let Some(open_brace) = body_rest.find('{') else {
                    c_pos = start + comma_idx + 1;
                    continue;
                };
                if let Some(close_brace) = find_matching_brace(body_rest, open_brace) {
                    let block = &body_rest[open_brace..=close_brace];
                    tables.push(parse_mongo_collection(&cname, block, tables.len()));
                    c_pos = start + comma_idx + 1 + close_brace + 1;
                } else {
                    break;
                }
            }
        }

        self.preserve_layout(&mut tables);

        SchemaParseResult {
            document: DbSchemaDocument {
                name: schema_name,
                engine: self.engine,
                tables,
            },
            diagnostics,
        }
    }

    fn generate_sql(&self) -> String {
        let mut out = String::new();
        let header = match self.engine {
            DbEngine::Postgres => format!("-- PostgreSQL Schema: {}\n\n", self.name),
            _ => format!("-- SQL Schema: {}\n\n", self.name),
        };
        out.push_str(&header);

        for table in &self.tables {
            let tname = sanitize_ident(&table.name, "table_name");
            out.push_str(&format!("CREATE TABLE IF NOT EXISTS {tname} (\n"));
            let mut defs = Vec::new();
            let mut fks = Vec::new();
            let mut idx_stmts = Vec::new();

            for col in &table.columns {
                let cname = sanitize_ident(&col.name, "col");
                let ty = col.display_type(self.engine);
                let mut parts = vec![format!("    {cname} {ty}")];
                if col.primary_key {
                    parts.push("PRIMARY KEY".to_string());
                    if self.engine == DbEngine::Postgres
                        && col.field_type == FieldType::Id
                        && col.default_value.trim().is_empty()
                    {
                        parts.push("DEFAULT gen_random_uuid()".to_string());
                    }
                }
                if !col.nullable && !col.primary_key {
                    parts.push("NOT NULL".to_string());
                }
                if col.unique && !col.primary_key {
                    parts.push("UNIQUE".to_string());
                }
                if !col.default_value.trim().is_empty() {
                    parts.push(format!("DEFAULT {}", col.default_value.trim()));
                }
                defs.push(parts.join(" "));

                if let (Some(rt), Some(rc)) = (&col.ref_table, &col.ref_column) {
                    if !rt.trim().is_empty() && !rc.trim().is_empty() {
                        fks.push(format!(
                            "    CONSTRAINT fk_{tname}_{cname} FOREIGN KEY ({cname}) REFERENCES {}({}) ON DELETE CASCADE",
                            sanitize_ident(rt, "ref_table"),
                            sanitize_ident(rc, "id")
                        ));
                    }
                }
                if col.indexed && !col.primary_key && !col.unique {
                    idx_stmts.push(format!(
                        "CREATE INDEX IF NOT EXISTS idx_{tname}_{cname} ON {tname} ({cname});"
                    ));
                }
            }

            defs.extend(fks);
            out.push_str(&defs.join(",\n"));
            out.push_str("\n);\n");
            for idx in idx_stmts {
                out.push_str(&idx);
                out.push('\n');
            }
            out.push('\n');
        }
        out
    }

    fn generate_mongodb(&self) -> String {
        let mut out = format!(
            "// MongoDB Mongoose Schema: {}\nimport mongoose from 'mongoose';\nconst {{ Schema }} = mongoose;\n\n",
            self.name
        );
        for table in &self.tables {
            let cname = sanitize_ident(&table.name, "collection");
            let model_name = to_pascal_case(&cname);
            let schema_var = format!("{model_name}Schema");

            out.push_str(&format!("const {schema_var} = new Schema({{\n"));

            let mut prop_lines = Vec::new();
            for col in &table.columns {
                let fname = if col.primary_key && col.name == "id" {
                    "_id".to_string()
                } else {
                    sanitize_ident(&col.name, "field")
                };
                let mongoose_ty = col.field_type.mongoose_type();
                let mut opts = vec![format!("type: {mongoose_ty}")];
                if !col.nullable || col.primary_key {
                    opts.push("required: true".to_string());
                }
                if col.unique && !col.primary_key {
                    opts.push("unique: true".to_string());
                }
                if col.indexed && !col.primary_key && !col.unique {
                    opts.push("index: true".to_string());
                }
                if let Some(ref rt) = col.ref_table {
                    if !rt.trim().is_empty() {
                        opts.push(format!("ref: '{}'", to_pascal_case(&sanitize_ident(rt, "Model"))));
                    }
                }
                if !col.default_value.trim().is_empty() {
                    let def = if col.default_value.eq_ignore_ascii_case("CURRENT_TIMESTAMP") {
                        "Date.now"
                    } else {
                        col.default_value.trim()
                    };
                    opts.push(format!("default: {def}"));
                }
                prop_lines.push(format!("  {fname}: {{ {} }}", opts.join(", ")));
            }
            out.push_str(&prop_lines.join(",\n"));
            out.push_str(&format!(
                "\n}}, {{ timestamps: true }});\n\nexport const {model_name} = mongoose.model('{model_name}', {schema_var});\n\n"
            ));
        }
        out
    }
}

fn sanitize_ident(raw: &str, fallback: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    if cleaned.is_empty() {
        fallback.to_string()
    } else {
        cleaned
    }
}

fn clean_ident(raw: &str) -> String {
    raw.trim()
        .trim_matches(|c| c == '"' || c == '`' || c == '\'' || c == '[' || c == ']')
        .split('.')
        .next_back()
        .unwrap_or("")
        .trim_matches(|c| c == '"' || c == '`' || c == '\'')
        .to_string()
}

fn strip_sql_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let bytes = src.as_bytes();
    let mut i = 0;
    let mut in_single = false;
    let mut in_double = false;
    while i < bytes.len() {
        if in_single {
            out.push(bytes[i] as char);
            if bytes[i] == b'\'' {
                in_single = false;
            }
            i += 1;
            continue;
        }
        if in_double {
            out.push(bytes[i] as char);
            if bytes[i] == b'"' {
                in_double = false;
            }
            i += 1;
            continue;
        }
        if bytes[i] == b'\'' {
            in_single = true;
            out.push('\'');
            i += 1;
        } else if bytes[i] == b'"' {
            in_double = true;
            out.push('"');
            i += 1;
        } else if i + 1 < bytes.len() && bytes[i] == b'-' && bytes[i + 1] == b'-' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            i = (i + 2).min(bytes.len());
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

fn strip_js_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let bytes = src.as_bytes();
    let mut i = 0;
    let mut in_single = false;
    let mut in_double = false;
    while i < bytes.len() {
        if in_single {
            out.push(bytes[i] as char);
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                out.push(bytes[i + 1] as char);
                i += 2;
                continue;
            }
            if bytes[i] == b'\'' {
                in_single = false;
            }
            i += 1;
            continue;
        }
        if in_double {
            out.push(bytes[i] as char);
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                out.push(bytes[i + 1] as char);
                i += 2;
                continue;
            }
            if bytes[i] == b'"' {
                in_double = false;
            }
            i += 1;
            continue;
        }
        if bytes[i] == b'\'' {
            in_single = true;
            out.push('\'');
            i += 1;
        } else if bytes[i] == b'"' {
            in_double = true;
            out.push('"');
            i += 1;
        } else if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            i = (i + 2).min(bytes.len());
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

fn split_top_level_statements(src: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0usize;
    let mut in_single = false;
    let mut in_double = false;
    let mut line = 1usize;
    let mut stmt_start_line = 1usize;

    for ch in src.chars() {
        if ch == '\n' {
            line += 1;
        }
        if cur.trim().is_empty() && !ch.is_whitespace() {
            stmt_start_line = line;
        }
        if in_single {
            cur.push(ch);
            if ch == '\'' {
                in_single = false;
            }
            continue;
        }
        if in_double {
            cur.push(ch);
            if ch == '"' {
                in_double = false;
            }
            continue;
        }
        match ch {
            '\'' => {
                in_single = true;
                cur.push(ch);
            }
            '"' => {
                in_double = true;
                cur.push(ch);
            }
            '(' => {
                depth += 1;
                cur.push(ch);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                cur.push(ch);
            }
            ';' if depth == 0 => {
                if !cur.trim().is_empty() {
                    out.push((stmt_start_line, std::mem::take(&mut cur)));
                } else {
                    cur.clear();
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push((stmt_start_line, cur));
    }
    out
}

fn split_top_level_commas(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0usize;
    let mut in_single = false;
    let mut in_double = false;

    for ch in src.chars() {
        if in_single {
            cur.push(ch);
            if ch == '\'' {
                in_single = false;
            }
            continue;
        }
        if in_double {
            cur.push(ch);
            if ch == '"' {
                in_double = false;
            }
            continue;
        }
        match ch {
            '\'' => {
                in_single = true;
                cur.push(ch);
            }
            '"' => {
                in_double = true;
                cur.push(ch);
            }
            '(' => {
                depth += 1;
                cur.push(ch);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                cur.push(ch);
            }
            ',' if depth == 0 => {
                if !cur.trim().is_empty() {
                    out.push(std::mem::take(&mut cur));
                } else {
                    cur.clear();
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

fn parse_create_table_stmt(stmt: &str, idx: usize) -> Result<DbTable, String> {
    let open_paren = stmt
        .find('(')
        .ok_or_else(|| "Missing '(' in CREATE TABLE statement".to_string())?;
    let close_paren = stmt
        .rfind(')')
        .ok_or_else(|| "Missing ')' in CREATE TABLE statement".to_string())?;
    if close_paren <= open_paren {
        return Err("Malformed parentheses in CREATE TABLE statement".to_string());
    }

    let header = stmt[..open_paren].trim();
    let table_name = header
        .split_whitespace()
        .last()
        .map(clean_ident)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Missing table name in CREATE TABLE".to_string())?;

    let body = &stmt[open_paren + 1..close_paren];
    let items = split_top_level_commas(body);

    let mut columns: Vec<DbColumn> = Vec::new();
    let mut table_pks: Vec<String> = Vec::new();
    let mut table_uniques: Vec<String> = Vec::new();
    let mut table_fks: Vec<(String, String, String)> = Vec::new();

    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        let upper = trimmed.to_ascii_uppercase();

        if upper.starts_with("PRIMARY KEY")
            || upper.starts_with("FOREIGN KEY")
            || upper.starts_with("UNIQUE")
            || upper.starts_with("CONSTRAINT")
            || upper.starts_with("CHECK")
        {
            if let Some(fk_pos) = upper.find("FOREIGN KEY") {
                let after_fk = &trimmed[fk_pos + "FOREIGN KEY".len()..];
                if let (Some(c1), Some(c2)) = (after_fk.find('('), after_fk.find(')')) {
                    let fk_col = clean_ident(&after_fk[c1 + 1..c2]);
                    let after_col = &after_fk[c2 + 1..];
                    if let Some((rt, rc)) = parse_references_clause(after_col) {
                        table_fks.push((fk_col, rt, rc));
                    }
                }
            } else if let Some(pk_pos) = upper.find("PRIMARY KEY") {
                let after_pk = &trimmed[pk_pos + "PRIMARY KEY".len()..];
                if let (Some(p1), Some(p2)) = (after_pk.find('('), after_pk.find(')')) {
                    for c in after_pk[p1 + 1..p2].split(',') {
                        table_pks.push(clean_ident(c));
                    }
                }
            } else if let Some(uq_pos) = upper.find("UNIQUE") {
                let after_uq = &trimmed[uq_pos + "UNIQUE".len()..];
                if let (Some(u1), Some(u2)) = (after_uq.find('('), after_uq.find(')')) {
                    for c in after_uq[u1 + 1..u2].split(',') {
                        table_uniques.push(clean_ident(c));
                    }
                }
            }
            continue;
        }

        if let Some(col) = parse_sql_column_def(trimmed) {
            columns.push(col);
        }
    }

    for pk in table_pks {
        if let Some(col) = columns.iter_mut().find(|c| c.name.eq_ignore_ascii_case(&pk)) {
            col.primary_key = true;
            col.nullable = false;
        }
    }
    for uq in table_uniques {
        if let Some(col) = columns.iter_mut().find(|c| c.name.eq_ignore_ascii_case(&uq)) {
            col.unique = true;
        }
    }
    for (fk_col, rt, rc) in table_fks {
        if let Some(col) = columns
            .iter_mut()
            .find(|c| c.name.eq_ignore_ascii_case(&fk_col))
        {
            col.ref_table = Some(rt);
            col.ref_column = Some(rc);
        }
    }

    Ok(DbTable {
        id: format!("tbl_{}_{}", sanitize_ident(&table_name, "t"), idx),
        name: table_name,
        columns,
        x: 80.0,
        y: 80.0,
        color: ERD_PALETTE[idx % ERD_PALETTE.len()].to_string(),
    })
}

fn parse_sql_column_def(def: &str) -> Option<DbColumn> {
    let tokens = tokenize_sql_col(def);
    if tokens.len() < 2 {
        return None;
    }
    let col_name = clean_ident(&tokens[0]);
    if col_name.is_empty() {
        return None;
    }

    // Detect multi-word SQL types like DOUBLE PRECISION, CHARACTER VARYING(...), TIMESTAMP WITH TIME ZONE
    let mut type_end = 2usize;
    let t1_up = tokens[1].to_ascii_uppercase();
    if tokens.len() > 2 {
        let t2_up = tokens[2].to_ascii_uppercase();
        if (t1_up == "DOUBLE" && t2_up == "PRECISION")
            || (t1_up == "CHARACTER" && t2_up.starts_with("VARYING"))
        {
            type_end = 3;
        } else if t1_up == "TIMESTAMP" && (t2_up == "WITH" || t2_up == "WITHOUT") {
            type_end = (tokens.len()).min(5);
        }
    }
    let raw_type_str = tokens[1..type_end].join(" ");
    let field_type = FieldType::from_type_str(&raw_type_str);

    let mut col = DbColumn::new(col_name, field_type);
    col.raw_type = Some(raw_type_str);

    let rest = tokens[type_end..].join(" ");
    let rest_up = rest.to_ascii_uppercase();
    if rest_up.contains("PRIMARY KEY") {
        col.primary_key = true;
        col.nullable = false;
    }
    if rest_up.contains("NOT NULL") {
        col.nullable = false;
    }
    if rest_up.contains("UNIQUE") {
        col.unique = true;
    }
    if let Some((rt, rc)) = parse_references_clause(&rest) {
        col.ref_table = Some(rt);
        col.ref_column = Some(rc);
    }
    if let Some(def_pos) = rest_up.find("DEFAULT") {
        let after_def = rest[def_pos + "DEFAULT".len()..].trim();
        let val = after_def
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_end_matches(',');
        if !val.is_empty() {
            col.default_value = val.to_string();
        }
    }

    Some(col)
}

fn tokenize_sql_col(def: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0usize;
    let mut in_single = false;
    let mut in_double = false;

    for ch in def.chars() {
        if in_single {
            cur.push(ch);
            if ch == '\'' {
                in_single = false;
            }
            continue;
        }
        if in_double {
            cur.push(ch);
            if ch == '"' {
                in_double = false;
            }
            continue;
        }
        match ch {
            '\'' => {
                in_single = true;
                cur.push(ch);
            }
            '"' => {
                in_double = true;
                cur.push(ch);
            }
            '(' => {
                depth += 1;
                cur.push(ch);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                cur.push(ch);
            }
            c if c.is_whitespace() && depth == 0 => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn parse_references_clause(text: &str) -> Option<(String, String)> {
    let up = text.to_ascii_uppercase();
    let pos = up.find("REFERENCES")?;
    let after = text[pos + "REFERENCES".len()..].trim();
    if let (Some(p1), Some(p2)) = (after.find('('), after.find(')')) {
        let rt = clean_ident(&after[..p1]);
        let rc = clean_ident(&after[p1 + 1..p2]);
        if !rt.is_empty() {
            return Some((rt, if rc.is_empty() { "id".to_string() } else { rc }));
        }
    } else if let Some(rt) = after.split_whitespace().next() {
        let rt_clean = clean_ident(rt);
        if !rt_clean.is_empty() {
            return Some((rt_clean, "id".to_string()));
        }
    }
    None
}

fn parse_create_index_stmt(stmt: &str) -> Option<(String, Vec<String>)> {
    let up = stmt.to_ascii_uppercase();
    let on_pos = up.find(" ON ")?;
    let after_on = stmt[on_pos + 4..].trim();
    let p1 = after_on.find('(')?;
    let p2 = after_on.find(')')?;
    let tname = clean_ident(&after_on[..p1]);
    let cols = after_on[p1 + 1..p2]
        .split(',')
        .map(clean_ident)
        .filter(|s| !s.is_empty())
        .collect();
    Some((tname, cols))
}

fn parse_alter_table_fk(stmt: &str) -> Option<(String, String, String, String)> {
    let up = stmt.to_ascii_uppercase();
    let after_alter = stmt["ALTER TABLE".len()..].trim();
    let tname = clean_ident(after_alter.split_whitespace().next()?);
    let fk_pos = up.find("FOREIGN KEY")?;
    let after_fk = &stmt[fk_pos + "FOREIGN KEY".len()..];
    let c1 = after_fk.find('(')?;
    let c2 = after_fk.find(')')?;
    let col = clean_ident(&after_fk[c1 + 1..c2]);
    let (rt, rc) = parse_references_clause(&after_fk[c2 + 1..])?;
    Some((tname, col, rt, rc))
}

fn parse_mongo_collection(cname: &str, block: &str, idx: usize) -> DbTable {
    let mut required_fields: Vec<String> = Vec::new();
    if let Some(req_pos) = block.find("required:") {
        let after = &block[req_pos + "required:".len()..];
        if let (Some(b1), Some(b2)) = (after.find('['), after.find(']')) {
            for item in after[b1 + 1..b2].split(',') {
                let cleaned = clean_ident(item);
                if !cleaned.is_empty() {
                    required_fields.push(cleaned);
                }
            }
        }
    }

    let mut columns: Vec<DbColumn> = Vec::new();
    if let Some(prop_pos) = block.find("properties:") {
        let after_prop = &block[prop_pos + "properties:".len()..];
        if let Some(ob) = after_prop.find('{') {
            if let Some(cb) = find_matching_brace(after_prop, ob) {
                let props_body = &after_prop[ob + 1..cb];
                let mut pos = 0usize;
                while pos < props_body.len() {
                    let slice = &props_body[pos..];
                    let Some(colon) = slice.find(':') else {
                        break;
                    };
                    let fname = clean_ident(slice[..colon].trim().trim_start_matches(','));
                    let after_colon = &slice[colon + 1..];
                    let Some(fob) = after_colon.find('{') else {
                        break;
                    };
                    let Some(fcb) = find_matching_brace(after_colon, fob) else {
                        break;
                    };
                    let fblock = &after_colon[fob..=fcb];
                    if !fname.is_empty() {
                        let bson_ty = extract_js_string_prop(fblock, "bsonType")
                            .unwrap_or_else(|| "string".to_string());
                        let field_type = FieldType::from_type_str(&bson_ty);
                        let is_pk = fname == "_id" || fname == "id";
                        let is_req = is_pk
                            || required_fields
                                .iter()
                                .any(|r| r.eq_ignore_ascii_case(&fname));
                        let mut col = DbColumn::new(fname, field_type);
                        col.raw_type = Some(bson_ty);
                        col.primary_key = is_pk;
                        col.nullable = !is_req;
                        if let Some(desc) = extract_js_string_prop(fblock, "description") {
                            if let Some(ref_part) = desc.strip_prefix("Ref ->") {
                                if let Some((rt, rc)) = ref_part.trim().split_once('.') {
                                    col.ref_table = Some(rt.trim().to_string());
                                    col.ref_column = Some(rc.trim().to_string());
                                }
                            }
                        }
                        columns.push(col);
                    }
                    pos += colon + 1 + fcb + 1;
                }
            }
        }
    }

    DbTable {
        id: format!("tbl_{}_{}", sanitize_ident(cname, "c"), idx),
        name: cname.to_string(),
        columns,
        x: 80.0,
        y: 80.0,
        color: ERD_PALETTE[idx % ERD_PALETTE.len()].to_string(),
    }
}

fn extract_js_string_prop(block: &str, key: &str) -> Option<String> {
    let needle = format!("{key}:");
    let pos = block.find(&needle)?;
    let after = block[pos + needle.len()..].trim();
    let quote = after.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &after[1..];
    let end = rest.find(quote)?;
    Some(rest[..end].to_string())
}

fn find_matching_brace(s: &str, open_idx: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_single = false;
    let mut in_double = false;
    for (offset, ch) in s[open_idx..].char_indices() {
        if in_single {
            if ch == '\'' {
                in_single = false;
            }
            continue;
        }
        if in_double {
            if ch == '"' {
                in_double = false;
            }
            continue;
        }
        match ch {
            '\'' => in_single = true,
            '"' => in_double = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(open_idx + offset);
                }
            }
            _ => {}
        }
    }
    None
}

fn to_pascal_case(raw: &str) -> String {
    raw.split('_')
        .filter(|s| !s.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect()
}

fn find_next_mongoose_schema(s: &str) -> Option<usize> {
    let a = s.find("new Schema(");
    let b = s.find("new mongoose.Schema(");
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

fn extract_assigned_var(prefix: &str) -> Option<String> {
    let trimmed = prefix.trim_end();
    let before_eq = trimmed.strip_suffix('=')?.trim_end();
    let var = before_eq
        .rsplit(|c: char| c.is_whitespace() || c == ';')
        .next()?
        .trim();
    if var.is_empty() {
        None
    } else {
        Some(var.to_string())
    }
}

fn parse_mongoose_schema_fields(table_name: &str, fields_block: &str, idx: usize) -> DbTable {
    let mut columns = Vec::new();
    let items = split_top_level_commas_or_braces(fields_block);
    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((raw_key, raw_val)) = trimmed.split_once(':') else {
            continue;
        };
        let fname = clean_ident(raw_key);
        if fname.is_empty() {
            continue;
        }
        let val = raw_val.trim();
        let is_pk = fname == "_id" || fname == "id";
        if val.starts_with('{') {
            let ty_str = extract_js_prop_value(val, "type").unwrap_or_else(|| "String".to_string());
            let mut col = DbColumn::new(fname, FieldType::from_type_str(&ty_str));
            col.raw_type = Some(ty_str);
            col.primary_key = is_pk;
            col.nullable = !(is_pk || val.contains("required: true") || val.contains("required:true"));
            col.unique = val.contains("unique: true") || val.contains("unique:true");
            col.indexed = val.contains("index: true") || val.contains("index:true");
            if let Some(ref_model) = extract_js_string_prop(val, "ref") {
                col.ref_table = Some(ref_model.to_ascii_lowercase());
                col.ref_column = Some("_id".to_string());
            }
            if let Some(def) = extract_js_prop_value(val, "default") {
                col.default_value = def;
            }
            columns.push(col);
        } else {
            let ty_clean = val.trim_end_matches(',').trim();
            let mut col = DbColumn::new(fname, FieldType::from_type_str(ty_clean));
            col.raw_type = Some(ty_clean.to_string());
            col.primary_key = is_pk;
            col.nullable = !is_pk;
            columns.push(col);
        }
    }

    DbTable {
        id: format!("tbl_{}_{}", sanitize_ident(table_name, "c"), idx),
        name: table_name.to_string(),
        columns,
        x: 80.0,
        y: 80.0,
        color: ERD_PALETTE[idx % ERD_PALETTE.len()].to_string(),
    }
}

fn split_top_level_commas_or_braces(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0usize;
    let mut in_single = false;
    let mut in_double = false;
    for ch in src.chars() {
        if in_single {
            cur.push(ch);
            if ch == '\'' {
                in_single = false;
            }
            continue;
        }
        if in_double {
            cur.push(ch);
            if ch == '"' {
                in_double = false;
            }
            continue;
        }
        match ch {
            '\'' => {
                in_single = true;
                cur.push(ch);
            }
            '"' => {
                in_double = true;
                cur.push(ch);
            }
            '{' | '[' | '(' => {
                depth += 1;
                cur.push(ch);
            }
            '}' | ']' | ')' => {
                depth = depth.saturating_sub(1);
                cur.push(ch);
            }
            ',' if depth == 0 => {
                if !cur.trim().is_empty() {
                    out.push(std::mem::take(&mut cur));
                } else {
                    cur.clear();
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

fn extract_js_prop_value(block: &str, key: &str) -> Option<String> {
    let needle = format!("{key}:");
    let pos = block.find(&needle)?;
    let after = block[pos + needle.len()..].trim();
    let mut end = after.len();
    for (i, ch) in after.char_indices() {
        if ch == ',' || ch == '}' || ch == '\n' {
            end = i;
            break;
        }
    }
    let val = after[..end].trim().trim_matches(|c| c == '\'' || c == '"');
    if val.is_empty() {
        None
    } else {
        Some(val.to_string())
    }
}

fn line_number_at(s: &str, byte_idx: usize) -> usize {
    s[..byte_idx.min(s.len())]
        .bytes()
        .filter(|&b| b == b'\n')
        .count()
        + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_postgres_roundtrip() {
        let starter = DbSchemaDocument::starter_blog();
        let code = starter.generate_code();
        let parsed = starter.parse_from_code(&code);
        assert!(parsed.diagnostics.is_empty(), "diagnostics: {:?}", parsed.diagnostics);
        assert_eq!(parsed.document.tables.len(), 3);
        assert_eq!(parsed.document.tables[1].name, "posts");
        let author_col = parsed.document.tables[1]
            .columns
            .iter()
            .find(|c| c.name == "author_id")
            .unwrap();
        assert_eq!(author_col.ref_table.as_deref(), Some("users"));
        assert_eq!(author_col.ref_column.as_deref(), Some("id"));
    }

    #[test]
    fn parses_mongodb_roundtrip() {
        let mut starter = DbSchemaDocument::starter_blog();
        starter.engine = DbEngine::MongoDb;
        let code = starter.generate_code();
        let parsed = starter.parse_from_code(&code);
        assert!(parsed.diagnostics.is_empty(), "diagnostics: {:?}", parsed.diagnostics);
        assert_eq!(parsed.document.tables.len(), 3);
        assert_eq!(parsed.document.tables[0].name, "users");
        assert!(parsed.document.tables[0].columns[0].primary_key);
    }
}
