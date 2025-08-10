# 第4章: JSONパーサー

## 学習目標

この章を完了すると、以下のRustの概念を理解できるようになります：

- **構造体（Struct）**: カスタムデータ型の定義
- **トレイト（Trait）**: 共通インターフェースの実装
- **外部クレートの使用**: serdeクレートによるシリアライゼーション
- **ジェネリクス**: 型パラメータによる汎用的なコード
- **派生マクロ**: コンパイラによる自動実装

## オブジェクト指向との比較

### クラスと構造体の違い

| Java/C# | Rust |
|---------|------|
| ```java<br>public class Person {<br>    private String name;<br>    private int age;<br>    <br>    public Person(String name, int age) {<br>        this.name = name;<br>        this.age = age;<br>    }<br>    <br>    public String getName() { return name; }<br>}``` | ```rust<br>struct Person {<br>    name: String,<br>    age: u32,<br>}<br><br>impl Person {<br>    fn new(name: String, age: u32) -> Self {<br>        Person { name, age }<br>    }<br>    <br>    fn name(&self) -> &str { &self.name }<br>}``` |

### インターフェースとトレイトの比較

| Java/C# | Rust |
|---------|------|
| ```java<br>public interface Serializable {<br>    String toJson();<br>    void fromJson(String json);<br>}``` | ```rust<br>trait Serializable {<br>    fn to_json(&self) -> String;<br>    fn from_json(json: &str) -> Self;<br>}``` |

## プロジェクトのセットアップ

```bash
cargo new chapter04-json-parser
cd chapter04-json-parser
```

### Cargo.toml の設定

```toml
[package]
name = "chapter04-json-parser"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
clap = { version = "4.0", features = ["derive"] }
chrono = { version = "0.4", features = ["serde"] }
```

## ステップ1: 基本的な設定管理システム

### src/main.rs

```rust
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn main() {
    println!("=== JSON設定管理システム ===");
    
    let config_manager = ConfigManager::new("config.json");
    
    // デモデータの作成
    demo_configuration_system(&config_manager);
}

/// 設定管理のメインシステム
struct ConfigManager {
    config_path: String,
}

impl ConfigManager {
    fn new(config_path: &str) -> Self {
        ConfigManager {
            config_path: config_path.to_string(),
        }
    }
    
    /// 設定ファイルが存在するかチェック
    fn config_exists(&self) -> bool {
        Path::new(&self.config_path).exists()
    }
    
    /// 設定を保存
    fn save_config<T>(&self, config: &T) -> Result<(), ConfigError> 
    where
        T: Serialize,
    {
        let json_string = serde_json::to_string_pretty(config)
            .map_err(|e| ConfigError::SerializationError(e.to_string()))?;
            
        fs::write(&self.config_path, json_string)
            .map_err(|e| ConfigError::FileError(e.to_string()))?;
            
        println!("設定を '{}' に保存しました", self.config_path);
        Ok(())
    }
    
    /// 設定を読み込み
    fn load_config<T>(&self) -> Result<T, ConfigError> 
    where
        T: for<'a> Deserialize<'a>,
    {
        if !self.config_exists() {
            return Err(ConfigError::FileNotFound(self.config_path.clone()));
        }
        
        let json_string = fs::read_to_string(&self.config_path)
            .map_err(|e| ConfigError::FileError(e.to_string()))?;
            
        let config: T = serde_json::from_str(&json_string)
            .map_err(|e| ConfigError::DeserializationError(e.to_string()))?;
            
        println!("設定を '{}' から読み込みました", self.config_path);
        Ok(config)
    }
}

/// カスタムエラー型
#[derive(Debug)]
enum ConfigError {
    FileNotFound(String),
    FileError(String),
    SerializationError(String),
    DeserializationError(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::FileNotFound(path) => write!(f, "設定ファイルが見つかりません: {}", path),
            ConfigError::FileError(msg) => write!(f, "ファイルエラー: {}", msg),
            ConfigError::SerializationError(msg) => write!(f, "シリアライゼーションエラー: {}", msg),
            ConfigError::DeserializationError(msg) => write!(f, "デシリアライゼーションエラー: {}", msg),
        }
    }
}

impl std::error::Error for ConfigError {}

/// アプリケーション設定の構造体
#[derive(Serialize, Deserialize, Debug, Clone)]
struct AppConfig {
    app_name: String,
    version: String,
    debug_mode: bool,
    server: ServerConfig,
    database: DatabaseConfig,
    features: Vec<String>,
    user_preferences: HashMap<String, serde_json::Value>,
}

/// サーバー設定
#[derive(Serialize, Deserialize, Debug, Clone)]
struct ServerConfig {
    host: String,
    port: u16,
    max_connections: u32,
    timeout_seconds: u64,
    ssl_enabled: bool,
}

/// データベース設定
#[derive(Serialize, Deserialize, Debug, Clone)]
struct DatabaseConfig {
    host: String,
    port: u16,
    database_name: String,
    username: String,
    #[serde(skip_serializing)] // パスワードはJSONに出力しない
    password: String,
    connection_pool_size: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut user_preferences = HashMap::new();
        user_preferences.insert("theme".to_string(), serde_json::Value::String("dark".to_string()));
        user_preferences.insert("language".to_string(), serde_json::Value::String("ja".to_string()));
        user_preferences.insert("notifications".to_string(), serde_json::Value::Bool(true));
        
        AppConfig {
            app_name: "MyApp".to_string(),
            version: "1.0.0".to_string(),
            debug_mode: false,
            server: ServerConfig {
                host: "localhost".to_string(),
                port: 8080,
                max_connections: 100,
                timeout_seconds: 30,
                ssl_enabled: false,
            },
            database: DatabaseConfig {
                host: "localhost".to_string(),
                port: 5432,
                database_name: "myapp_db".to_string(),
                username: "user".to_string(),
                password: "secret".to_string(),
                connection_pool_size: 10,
            },
            features: vec!["auth".to_string(), "logging".to_string(), "metrics".to_string()],
            user_preferences,
        }
    }
}

/// 設定管理システムのデモ
fn demo_configuration_system(config_manager: &ConfigManager) {
    println!("\n1. デフォルト設定の作成と保存");
    
    let default_config = AppConfig::default();
    println!("作成された設定:");
    print_config(&default_config);
    
    if let Err(e) = config_manager.save_config(&default_config) {
        eprintln!("設定保存エラー: {}", e);
        return;
    }
    
    println!("\n2. 設定ファイルからの読み込み");
    
    match config_manager.load_config::<AppConfig>() {
        Ok(loaded_config) => {
            println!("読み込まれた設定:");
            print_config(&loaded_config);
            
            println!("\n3. 設定の変更と再保存");
            let mut modified_config = loaded_config;
            modified_config.debug_mode = true;
            modified_config.server.port = 9090;
            modified_config.features.push("new_feature".to_string());
            
            if let Err(e) = config_manager.save_config(&modified_config) {
                eprintln!("設定保存エラー: {}", e);
                return;
            }
            
            println!("設定を変更して保存しました");
            print_config(&modified_config);
        }
        Err(e) => {
            eprintln!("設定読み込みエラー: {}", e);
        }
    }
    
    println!("\n4. JSON形式でのファイル内容確認");
    if let Ok(content) = fs::read_to_string("config.json") {
        println!("config.json の内容:");
        println!("{}", content);
    }
}

/// 設定を見やすく表示
fn print_config(config: &AppConfig) {
    println!("  アプリ名: {}", config.app_name);
    println!("  バージョン: {}", config.version);
    println!("  デバッグモード: {}", config.debug_mode);
    println!("  サーバー: {}:{}", config.server.host, config.server.port);
    println!("  データベース: {}:{}/{}", config.database.host, config.database.port, config.database.database_name);
    println!("  有効な機能: {:?}", config.features);
    println!("  ユーザー設定: {:?}", config.user_preferences);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_config_serialization() {
        let config = AppConfig::default();
        let json = serde_json::to_string(&config).unwrap();
        
        // JSONが有効であることを確認
        assert!(json.contains("app_name"));
        assert!(json.contains("MyApp"));
    }

    #[test]
    fn test_config_deserialization() {
        let json = r#"
        {
            "app_name": "TestApp",
            "version": "2.0.0",
            "debug_mode": true,
            "server": {
                "host": "0.0.0.0",
                "port": 3000,
                "max_connections": 50,
                "timeout_seconds": 60,
                "ssl_enabled": true
            },
            "database": {
                "host": "db.example.com",
                "port": 5432,
                "database_name": "test_db",
                "username": "testuser",
                "connection_pool_size": 5
            },
            "features": ["auth", "logging"],
            "user_preferences": {
                "theme": "light"
            }
        }"#;
        
        let config: AppConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.app_name, "TestApp");
        assert_eq!(config.server.port, 3000);
        assert!(config.debug_mode);
    }

    #[test]
    fn test_config_manager() {
        let test_config_path = "test_config.json";
        let config_manager = ConfigManager::new(test_config_path);
        
        // テスト用設定
        let test_config = AppConfig {
            app_name: "TestConfig".to_string(),
            version: "0.1.0".to_string(),
            ..AppConfig::default()
        };
        
        // 保存
        config_manager.save_config(&test_config).unwrap();
        
        // 読み込み
        let loaded_config: AppConfig = config_manager.load_config().unwrap();
        assert_eq!(loaded_config.app_name, "TestConfig");
        
        // クリーンアップ
        let _ = fs::remove_file(test_config_path);
    }
}
```

### 実行と動作確認

```bash
cargo run
```

出力例：
```
=== JSON設定管理システム ===

1. デフォルト設定の作成と保存
作成された設定:
  アプリ名: MyApp
  バージョン: 1.0.0
  デバッグモード: false
  サーバー: localhost:8080
  データベース: localhost:5432/myapp_db
  有効な機能: ["auth", "logging", "metrics"]
  ユーザー設定: {"language": String("ja"), "notifications": Bool(true), "theme": String("dark")}
設定を 'config.json' に保存しました

2. 設定ファイルからの読み込み
設定を 'config.json' から読み込みました
読み込まれた設定:
  アプリ名: MyApp
  バージョン: 1.0.0
  デバッグモード: false
  ...
```

## Rustの重要概念の解説

### 1. 構造体とメソッドの実装

```rust
struct ConfigManager {
    config_path: String,  // 所有される文字列
}

impl ConfigManager {
    // 関連関数（static method相当）
    fn new(config_path: &str) -> Self {  // Self は ConfigManager の別名
        ConfigManager {
            config_path: config_path.to_string(),
        }
    }
    
    // インスタンスメソッド
    fn config_exists(&self) -> bool {  // &self は不変借用
        Path::new(&self.config_path).exists()
    }
}
```

### 2. ジェネリクス（型パラメータ）

```rust
fn save_config<T>(&self, config: &T) -> Result<(), ConfigError> 
where
    T: Serialize,  // Tは Serialize トレイトを実装している型
{
    // Tがどんな型でも、Serializeを実装していれば処理できる
}
```

### 3. トレイト境界（Trait Bounds）

```rust
where
    T: for<'a> Deserialize<'a>,  // 高階ライフタイム境界
    //  ^^^^^^^^
    //  任意のライフタイムに対してDeserializeを実装
```

### 4. 派生マクロの威力

```rust
#[derive(Serialize, Deserialize, Debug, Clone)]
struct AppConfig {
    // フィールドの定義だけで、必要なメソッドが自動生成される
}
```

**自動生成される機能**:
- `Serialize`: JSON文字列への変換
- `Deserialize`: JSON文字列からの復元
- `Debug`: デバッグ出力
- `Clone`: インスタンスの複製

### 5. serde の属性による制御

```rust
#[serde(skip_serializing)]  // JSONに出力しない
password: String,

#[serde(rename = "db_host")]  // JSONでは異なる名前を使用
database_host: String,

#[serde(default)]  // 値がない場合はDefault::defaultを使用
optional_field: bool,
```

## ステップ2: 高度なJSON処理機能

### src/main.rs（拡張版）

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn main() {
    println!("=== 高度なJSON設定管理システム ===");
    
    let config_manager = AdvancedConfigManager::new("advanced_config.json");
    demo_advanced_features(&config_manager);
}

/// 高度な設定管理システム
struct AdvancedConfigManager {
    config_path: String,
}

impl AdvancedConfigManager {
    fn new(config_path: &str) -> Self {
        AdvancedConfigManager {
            config_path: config_path.to_string(),
        }
    }
    
    /// バックアップ付きで設定を保存
    fn save_config_with_backup<T>(&self, config: &T) -> Result<(), ConfigError>
    where
        T: Serialize,
    {
        // 既存の設定ファイルをバックアップ
        if Path::new(&self.config_path).exists() {
            let backup_path = format!("{}.backup", self.config_path);
            fs::copy(&self.config_path, &backup_path)
                .map_err(|e| ConfigError::FileError(format!("バックアップ失敗: {}", e)))?;
            println!("設定をバックアップしました: {}", backup_path);
        }
        
        // 新しい設定を保存
        let json_string = serde_json::to_string_pretty(config)
            .map_err(|e| ConfigError::SerializationError(e.to_string()))?;
            
        fs::write(&self.config_path, json_string)
            .map_err(|e| ConfigError::FileError(e.to_string()))?;
            
        println!("設定を保存しました: {}", self.config_path);
        Ok(())
    }
    
    /// 設定のマージ
    fn merge_configs<T>(&self, base_config: &T, overlay_path: &str) -> Result<T, ConfigError>
    where
        T: Serialize + for<'a> Deserialize<'a> + Clone,
    {
        // ベース設定をJSONに変換
        let mut base_value: serde_json::Value = serde_json::to_value(base_config)
            .map_err(|e| ConfigError::SerializationError(e.to_string()))?;
        
        // オーバーレイ設定を読み込み
        if Path::new(overlay_path).exists() {
            let overlay_content = fs::read_to_string(overlay_path)
                .map_err(|e| ConfigError::FileError(e.to_string()))?;
            let overlay_value: serde_json::Value = serde_json::from_str(&overlay_content)
                .map_err(|e| ConfigError::DeserializationError(e.to_string()))?;
            
            // 再帰的にマージ
            merge_json_values(&mut base_value, overlay_value);
            println!("設定をマージしました: {} + {}", self.config_path, overlay_path);
        }
        
        // 最終的な設定に変換
        let merged_config: T = serde_json::from_value(base_value)
            .map_err(|e| ConfigError::DeserializationError(e.to_string()))?;
        
        Ok(merged_config)
    }
    
    /// 設定の検証
    fn validate_config<T>(&self, config: &T) -> Result<ValidationReport, ConfigError>
    where
        T: Serialize + ConfigValidation,
    {
        let mut report = ValidationReport::new();
        
        // カスタム検証ロジック
        config.validate(&mut report);
        
        // JSON構造の検証
        let json_value = serde_json::to_value(config)
            .map_err(|e| ConfigError::SerializationError(e.to_string()))?;
        validate_json_structure(&json_value, &mut report);
        
        Ok(report)
    }
}

/// JSONの値を再帰的にマージ
fn merge_json_values(base: &mut serde_json::Value, overlay: serde_json::Value) {
    match (base, overlay) {
        (serde_json::Value::Object(base_map), serde_json::Value::Object(overlay_map)) => {
            for (key, overlay_value) in overlay_map {
                match base_map.get_mut(&key) {
                    Some(base_value) => merge_json_values(base_value, overlay_value),
                    None => {
                        base_map.insert(key, overlay_value);
                    }
                }
            }
        }
        (base_value, overlay_value) => {
            *base_value = overlay_value;
        }
    }
}

/// JSON構造を検証
fn validate_json_structure(value: &serde_json::Value, report: &mut ValidationReport) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, val) in map {
                if key.is_empty() {
                    report.add_warning("空のキー名が見つかりました".to_string());
                }
                validate_json_structure(val, report);
            }
        }
        serde_json::Value::Array(arr) => {
            if arr.len() > 1000 {
                report.add_warning(format!("配列のサイズが大きすぎます: {} 要素", arr.len()));
            }
            for item in arr {
                validate_json_structure(item, report);
            }
        }
        serde_json::Value::String(s) => {
            if s.len() > 10000 {
                report.add_warning("文字列が長すぎます".to_string());
            }
        }
        _ => {}
    }
}

/// 設定検証のトレイト
trait ConfigValidation {
    fn validate(&self, report: &mut ValidationReport);
}

/// 検証レポート
#[derive(Debug)]
struct ValidationReport {
    errors: Vec<String>,
    warnings: Vec<String>,
}

impl ValidationReport {
    fn new() -> Self {
        ValidationReport {
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }
    
    fn add_error(&mut self, error: String) {
        self.errors.push(error);
    }
    
    fn add_warning(&mut self, warning: String) {
        self.warnings.push(warning);
    }
    
    fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
    
    fn print_report(&self) {
        if !self.errors.is_empty() {
            println!("エラー:");
            for error in &self.errors {
                println!("  ❌ {}", error);
            }
        }
        
        if !self.warnings.is_empty() {
            println!("警告:");
            for warning in &self.warnings {
                println!("  ⚠️  {}", warning);
            }
        }
        
        if self.errors.is_empty() && self.warnings.is_empty() {
            println!("✅ 設定は有効です");
        }
    }
}

/// エラー型（前章から拡張）
#[derive(Debug)]
enum ConfigError {
    FileNotFound(String),
    FileError(String),
    SerializationError(String),
    DeserializationError(String),
    ValidationError(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::FileNotFound(path) => write!(f, "設定ファイルが見つかりません: {}", path),
            ConfigError::FileError(msg) => write!(f, "ファイルエラー: {}", msg),
            ConfigError::SerializationError(msg) => write!(f, "シリアライゼーションエラー: {}", msg),
            ConfigError::DeserializationError(msg) => write!(f, "デシリアライゼーションエラー: {}", msg),
            ConfigError::ValidationError(msg) => write!(f, "設定検証エラー: {}", msg),
        }
    }
}

impl std::error::Error for ConfigError {}

/// より複雑な設定構造
#[derive(Serialize, Deserialize, Debug, Clone)]
struct AdvancedConfig {
    metadata: ConfigMetadata,
    application: ApplicationConfig,
    services: Vec<ServiceConfig>,
    environments: HashMap<String, EnvironmentConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    experimental_features: Option<ExperimentalFeatures>,
}

/// 設定のメタデータ
#[derive(Serialize, Deserialize, Debug, Clone)]
struct ConfigMetadata {
    schema_version: String,
    created_at: DateTime<Utc>,
    last_modified: DateTime<Utc>,
    created_by: String,
    description: String,
}

/// アプリケーション設定
#[derive(Serialize, Deserialize, Debug, Clone)]
struct ApplicationConfig {
    name: String,
    version: String,
    #[serde(default = "default_log_level")]
    log_level: String,
    #[serde(default)]
    debug_mode: bool,
    features: HashMap<String, bool>,
}

fn default_log_level() -> String {
    "info".to_string()
}

/// サービス設定
#[derive(Serialize, Deserialize, Debug, Clone)]
struct ServiceConfig {
    name: String,
    #[serde(rename = "type")]
    service_type: String,
    enabled: bool,
    config: serde_json::Value,  // 動的な設定値
}

/// 環境別設定
#[derive(Serialize, Deserialize, Debug, Clone)]
struct EnvironmentConfig {
    database_url: String,
    redis_url: Option<String>,
    external_apis: HashMap<String, String>,
    resource_limits: ResourceLimits,
}

/// リソース制限
#[derive(Serialize, Deserialize, Debug, Clone)]
struct ResourceLimits {
    max_memory_mb: u32,
    max_cpu_percent: f32,
    max_connections: u32,
}

/// 実験的機能
#[derive(Serialize, Deserialize, Debug, Clone)]
struct ExperimentalFeatures {
    ml_recommendations: bool,
    advanced_analytics: bool,
    beta_ui: bool,
}

/// AdvancedConfig の検証実装
impl ConfigValidation for AdvancedConfig {
    fn validate(&self, report: &mut ValidationReport) {
        // バージョンの検証
        if !self.metadata.schema_version.starts_with("v") {
            report.add_error("schema_version は 'v' で始まる必要があります".to_string());
        }
        
        // アプリケーション名の検証
        if self.application.name.is_empty() {
            report.add_error("アプリケーション名は必須です".to_string());
        }
        
        // ログレベルの検証
        let valid_log_levels = ["error", "warn", "info", "debug", "trace"];
        if !valid_log_levels.contains(&self.application.log_level.as_str()) {
            report.add_error(format!("無効なログレベル: {}", self.application.log_level));
        }
        
        // サービス設定の検証
        for service in &self.services {
            if service.name.is_empty() {
                report.add_error("サービス名は必須です".to_string());
            }
        }
        
        // 環境設定の検証
        for (env_name, env_config) in &self.environments {
            if env_config.database_url.is_empty() {
                report.add_error(format!("環境 '{}' のデータベースURLは必須です", env_name));
            }
            
            if env_config.resource_limits.max_memory_mb == 0 {
                report.add_warning(format!("環境 '{}' のメモリ制限が0に設定されています", env_name));
            }
        }
    }
}

impl Default for AdvancedConfig {
    fn default() -> Self {
        let mut features = HashMap::new();
        features.insert("authentication".to_string(), true);
        features.insert("logging".to_string(), true);
        features.insert("metrics".to_string(), false);
        
        let mut external_apis = HashMap::new();
        external_apis.insert("payment_gateway".to_string(), "https://api.payment.example.com".to_string());
        external_apis.insert("email_service".to_string(), "https://api.email.example.com".to_string());
        
        let mut environments = HashMap::new();
        environments.insert("development".to_string(), EnvironmentConfig {
            database_url: "postgres://localhost:5432/myapp_dev".to_string(),
            redis_url: Some("redis://localhost:6379".to_string()),
            external_apis: external_apis.clone(),
            resource_limits: ResourceLimits {
                max_memory_mb: 512,
                max_cpu_percent: 50.0,
                max_connections: 10,
            },
        });
        
        environments.insert("production".to_string(), EnvironmentConfig {
            database_url: "postgres://prod-db:5432/myapp".to_string(),
            redis_url: Some("redis://prod-redis:6379".to_string()),
            external_apis,
            resource_limits: ResourceLimits {
                max_memory_mb: 4096,
                max_cpu_percent: 80.0,
                max_connections: 100,
            },
        });
        
        AdvancedConfig {
            metadata: ConfigMetadata {
                schema_version: "v1.0.0".to_string(),
                created_at: Utc::now(),
                last_modified: Utc::now(),
                created_by: "system".to_string(),
                description: "アプリケーションの高度な設定".to_string(),
            },
            application: ApplicationConfig {
                name: "MyAdvancedApp".to_string(),
                version: "1.0.0".to_string(),
                log_level: default_log_level(),
                debug_mode: false,
                features,
            },
            services: vec![
                ServiceConfig {
                    name: "web_server".to_string(),
                    service_type: "http".to_string(),
                    enabled: true,
                    config: serde_json::json!({
                        "port": 8080,
                        "workers": 4
                    }),
                },
                ServiceConfig {
                    name: "background_jobs".to_string(),
                    service_type: "worker".to_string(),
                    enabled: true,
                    config: serde_json::json!({
                        "queue_size": 1000,
                        "retry_attempts": 3
                    }),
                }
            ],
            environments,
            experimental_features: Some(ExperimentalFeatures {
                ml_recommendations: false,
                advanced_analytics: true,
                beta_ui: false,
            }),
        }
    }
}

/// 高度な機能のデモ
fn demo_advanced_features(config_manager: &AdvancedConfigManager) {
    println!("\n=== 高度なJSON処理のデモ ===");
    
    let default_config = AdvancedConfig::default();
    
    println!("\n1. 設定の検証");
    match config_manager.validate_config(&default_config) {
        Ok(report) => {
            report.print_report();
        }
        Err(e) => {
            eprintln!("検証エラー: {}", e);
        }
    }
    
    println!("\n2. バックアップ付き保存");
    if let Err(e) = config_manager.save_config_with_backup(&default_config) {
        eprintln!("保存エラー: {}", e);
        return;
    }
    
    // オーバーレイ設定の作成
    let overlay_json = r#"
    {
        "application": {
            "debug_mode": true,
            "log_level": "debug"
        },
        "environments": {
            "development": {
                "resource_limits": {
                    "max_memory_mb": 1024
                }
            }
        }
    }"#;
    
    fs::write("overlay_config.json", overlay_json).unwrap();
    
    println!("\n3. 設定のマージ");
    match config_manager.merge_configs(&default_config, "overlay_config.json") {
        Ok(merged_config) => {
            println!("マージ後の設定:");
            println!("  デバッグモード: {}", merged_config.application.debug_mode);
            println!("  ログレベル: {}", merged_config.application.log_level);
            
            if let Some(dev_config) = merged_config.environments.get("development") {
                println!("  開発環境メモリ制限: {} MB", dev_config.resource_limits.max_memory_mb);
            }
        }
        Err(e) => {
            eprintln!("マージエラー: {}", e);
        }
    }
    
    // クリーンアップ
    let _ = fs::remove_file("overlay_config.json");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_advanced_config_validation() {
        let mut config = AdvancedConfig::default();
        let config_manager = AdvancedConfigManager::new("test.json");
        
        let report = config_manager.validate_config(&config).unwrap();
        assert!(report.is_valid());
        
        // 無効な設定をテスト
        config.application.log_level = "invalid".to_string();
        let report = config_manager.validate_config(&config).unwrap();
        assert!(!report.is_valid());
    }

    #[test]
    fn test_json_merge() {
        let mut base = serde_json::json!({
            "a": 1,
            "b": {
                "c": 2,
                "d": 3
            }
        });
        
        let overlay = serde_json::json!({
            "b": {
                "d": 4,
                "e": 5
            },
            "f": 6
        });
        
        merge_json_values(&mut base, overlay);
        
        assert_eq!(base["a"], 1);
        assert_eq!(base["b"]["c"], 2);
        assert_eq!(base["b"]["d"], 4);
        assert_eq!(base["b"]["e"], 5);
        assert_eq!(base["f"], 6);
    }
}
```

### 実行とテスト

```bash
# メイン機能の実行
cargo run

# テストの実行
cargo test
```

## 重要なRustの概念のより深い理解

### 1. 高階トレイト境界

```rust
fn load_config<T>(&self) -> Result<T, ConfigError> 
where
    T: for<'a> Deserialize<'a>,  // 高階ライフタイム境界
    //  ^^^^^^^^
    //  「任意のライフタイム 'a に対して」という意味
{
    // どんなライフタイムのデータでもデシリアライズできる型T
}
```

### 2. serde_json::Value による動的JSON処理

```rust
config: serde_json::Value,  // 任意のJSON値を格納

// 使用例
let dynamic_config = serde_json::json!({
    "port": 8080,
    "workers": 4,
    "features": ["auth", "logging"]
});
```

### 3. 条件付きシリアライゼーション

```rust
#[serde(skip_serializing_if = "Option::is_none")]
experimental_features: Option<ExperimentalFeatures>,
//     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
//     Noneの場合はJSONに含めない

#[serde(skip_serializing)]
password: String,  // 常にJSONから除外

#[serde(default = "default_log_level")]
log_level: String,  // デフォルト値を指定
```

### 4. カスタムトレイトの実装

```rust
trait ConfigValidation {
    fn validate(&self, report: &mut ValidationReport);
}

impl ConfigValidation for AdvancedConfig {
    fn validate(&self, report: &mut ValidationReport) {
        // カスタム検証ロジック
    }
}
```

## 演習問題

### 初級

1. **環境変数サポート**: 環境変数から設定値を読み込む機能を追加
2. **設定のバージョン管理**: 設定ファイルのバージョンアップ機能を実装

### 中級

1. **YAML サポート**: JSONに加えてYAML形式もサポート
2. **設定の暗号化**: 機密情報を暗号化して保存する機能

### 上級

1. **設定の動的リロード**: ファイル変更を検知して設定を自動リロード
2. **分散設定管理**: 複数のサーバー間で設定を同期する仕組み

### 演習問題のヒント

#### 環境変数サポート

```rust
use std::env;

fn load_with_env_override<T>(mut config: T) -> T 
where
    T: Serialize + for<'a> Deserialize<'a>,
{
    // 環境変数のプレフィックス
    let prefix = "MYAPP_";
    
    let mut config_value = serde_json::to_value(config).unwrap();
    
    for (key, value) in env::vars() {
        if key.starts_with(prefix) {
            let config_key = key.strip_prefix(prefix).unwrap().to_lowercase();
            // JSONパスに変換して設定を上書き
        }
    }
    
    serde_json::from_value(config_value).unwrap()
}
```

#### YAML サポート

```toml
# Cargo.toml に追加
serde_yaml = "0.9"
```

```rust
// YAML の読み書き
fn load_yaml_config<T>(path: &str) -> Result<T, ConfigError>
where
    T: for<'a> Deserialize<'a>,
{
    let content = fs::read_to_string(path)?;
    let config: T = serde_yaml::from_str(&content)
        .map_err(|e| ConfigError::DeserializationError(e.to_string()))?;
    Ok(config)
}
```

## まとめ

この章では、JSONパーサーを通じて、以下のRustの重要な概念を学習しました：

### 技術的な学習内容

- ✅ **構造体とメソッド**: カスタム型の定義と実装
- ✅ **トレイト**: 共通インターフェースの定義と実装
- ✅ **ジェネリクス**: 型パラメータによる汎用的なコード
- ✅ **派生マクロ**: コンパイラによる自動実装
- ✅ **serde**: 強力なシリアライゼーションライブラリ
- ✅ **エラーハンドリング**: カスタムエラー型の実装
- ✅ **外部クレート**: 実践的なライブラリの活用

### オブジェクト指向との主な違い

1. **構造体 vs クラス**: データと振る舞いの分離
2. **トレイト vs インターフェース**: より柔軟な共通化
3. **所有権**: 明確なメモリ管理
4. **コンパイル時の安全性**: ランタイムエラーの削減

### 次のステップ

次の章では、非同期プログラミングを学習します：
- async/await による非同期処理
- HTTPクライアントの実装
- エラーハンドリングの応用
- 実世界のAPIとの連携

---

**重要**: serdeは Rust エコシステムで最も重要なライブラリの一つです。この章で学んだ概念は、多くのRustプロジェクトで活用できる基盤となります！