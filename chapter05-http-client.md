# 第5章: 簡単なHTTPクライアント

## 学習目標

この章を完了すると、以下のRustの概念を理解できるようになります：

- **非同期プログラミング（async/await）**: 並行処理の基礎
- **Future トレイト**: Rustの非同期処理の核心
- **外部API連携**: reqwestクレートを使ったHTTP通信
- **エラーハンドリングの応用**: 複数のエラー型の統合
- **JSONとHTTPの組み合わせ**: 実際のWeb APIとの通信

## オブジェクト指向との比較

### 非同期処理の違い

| Java/C# | Rust |
|---------|------|
| ```java<br>// Java: CompletableFuture<br>CompletableFuture<String> future = <br>    CompletableFuture.supplyAsync(() -> {<br>        return httpClient.get("https://api.example.com");<br>    });<br><br>String result = future.get(); // ブロッキング``` | ```rust<br>// Rust: async/await<br>async fn fetch_data() -> Result<String, Error> {<br>    let response = reqwest::get("https://api.example.com")<br>        .await?;<br>    let text = response.text().await?;<br>    Ok(text)<br>}``` |

### エラーハンドリングの違い

| Java/C# | Rust |
|---------|------|
| ```java<br>try {<br>    HttpResponse response = client.send(request);<br>    return response.body();<br>} catch (IOException e) {<br>    throw new RuntimeException(e);<br>} catch (InterruptedException e) {<br>    Thread.currentThread().interrupt();<br>    throw new RuntimeException(e);<br>}``` | ```rust<br>let response = client.get(url)<br>    .send()<br>    .await?;  // ? で自動的にエラーを伝播<br><br>let body = response.text().await?;<br>Ok(body)``` |

## プロジェクトのセットアップ

```bash
cargo new chapter05-http-client
cd chapter05-http-client
```

### Cargo.toml の設定

```toml
[package]
name = "chapter05-http-client"
version = "0.1.0"
edition = "2021"

[dependencies]
# HTTP クライアント
reqwest = { version = "0.11", features = ["json", "stream"] }

# 非同期ランタイム
tokio = { version = "1.0", features = ["full"] }

# シリアライゼーション
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# CLI
clap = { version = "4.0", features = ["derive"] }

# エラーハンドリング
anyhow = "1.0"
thiserror = "1.0"

# その他のユーティリティ
chrono = { version = "0.4", features = ["serde"] }
url = "2.0"
```

## ステップ1: 基本的なHTTPクライアント

### src/main.rs

```rust
use anyhow::Result;
use clap::{Parser, Subcommand};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

#[tokio::main]  // 非同期ランタイムを初期化
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    let client = HttpClientTool::new();
    
    match cli.command {
        Commands::Get { url, headers } => {
            client.simple_get(&url, headers).await?;
        }
        Commands::Post { url, data, headers } => {
            client.simple_post(&url, data, headers).await?;
        }
        Commands::Weather { city } => {
            client.get_weather(&city).await?;
        }
        Commands::JsonPlaceholder { action } => {
            client.demo_json_placeholder(action).await?;
        }
    }
    
    Ok(())
}

/// コマンドライン引数の定義
#[derive(Parser)]
#[command(name = "http-client")]
#[command(about = "Rustで作る簡単なHTTPクライアント")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// GET リクエストを送信
    Get {
        /// リクエスト先のURL
        url: String,
        /// ヘッダー（key=value形式）
        #[arg(short = 'H', long = "header")]
        headers: Vec<String>,
    },
    /// POST リクエストを送信
    Post {
        /// リクエスト先のURL
        url: String,
        /// 送信するJSONデータ
        #[arg(short, long)]
        data: String,
        /// ヘッダー（key=value形式）
        #[arg(short = 'H', long = "header")]
        headers: Vec<String>,
    },
    /// 天気情報を取得（OpenWeatherMap風のダミーAPI）
    Weather {
        /// 都市名
        city: String,
    },
    /// JSONPlaceholder APIのデモ
    JsonPlaceholder {
        #[arg(value_enum)]
        action: JsonPlaceholderAction,
    },
}

#[derive(clap::ValueEnum, Clone)]
enum JsonPlaceholderAction {
    ListPosts,
    CreatePost,
    UpdatePost,
    DeletePost,
}

/// HTTPクライアントのメイン実装
struct HttpClientTool {
    client: Client,
}

impl HttpClientTool {
    fn new() -> Self {
        let client = Client::builder()
            .user_agent("rust-http-client/1.0")
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("HTTPクライアントの作成に失敗しました");
        
        HttpClientTool { client }
    }
    
    /// シンプルなGETリクエスト
    async fn simple_get(&self, url: &str, headers: Vec<String>) -> Result<()> {
        println!("🌐 GET リクエスト: {}", url);
        
        let start_time = Instant::now();
        
        let mut request = self.client.get(url);
        
        // ヘッダーを追加
        for header in headers {
            if let Some((key, value)) = header.split_once('=') {
                request = request.header(key.trim(), value.trim());
            }
        }
        
        let response = request.send().await?;
        let elapsed = start_time.elapsed();
        
        println!("📈 ステータス: {}", response.status());
        println!("⏱️  レスポンス時間: {:?}", elapsed);
        
        // レスポンスヘッダーを表示
        println!("\n📋 レスポンスヘッダー:");
        for (name, value) in response.headers() {
            println!("  {}: {:?}", name, value);
        }
        
        let body = response.text().await?;
        println!("\n📄 レスポンスボディ:");
        
        // JSONの場合は整形して表示
        if let Ok(json_value) = serde_json::from_str::<serde_json::Value>(&body) {
            println!("{}", serde_json::to_string_pretty(&json_value)?);
        } else {
            println!("{}", body);
        }
        
        Ok(())
    }
    
    /// シンプルなPOSTリクエスト
    async fn simple_post(&self, url: &str, data: String, headers: Vec<String>) -> Result<()> {
        println!("📤 POST リクエスト: {}", url);
        println!("📦 送信データ: {}", data);
        
        let start_time = Instant::now();
        
        let mut request = self.client.post(url);
        
        // ヘッダーを追加
        for header in headers {
            if let Some((key, value)) = header.split_once('=') {
                request = request.header(key.trim(), value.trim());
            }
        }
        
        // データがJSONかどうかチェック
        let response = if data.trim().starts_with('{') || data.trim().starts_with('[') {
            request
                .header("Content-Type", "application/json")
                .body(data)
                .send()
                .await?
        } else {
            request
                .header("Content-Type", "text/plain")
                .body(data)
                .send()
                .await?
        };
        
        let elapsed = start_time.elapsed();
        
        println!("📈 ステータス: {}", response.status());
        println!("⏱️  レスポンス時間: {:?}", elapsed);
        
        let body = response.text().await?;
        println!("\n📄 レスポンス:");
        
        if let Ok(json_value) = serde_json::from_str::<serde_json::Value>(&body) {
            println!("{}", serde_json::to_string_pretty(&json_value)?);
        } else {
            println!("{}", body);
        }
        
        Ok(())
    }
    
    /// 天気情報を取得（ダミーAPI）
    async fn get_weather(&self, city: &str) -> Result<()> {
        println!("🌤️  {}の天気を取得しています...", city);
        
        // 実際のAPIキーが必要なため、ダミーレスポンスを作成
        let weather_data = WeatherResponse {
            city: city.to_string(),
            temperature: 22.5,
            humidity: 65,
            description: "晴れ".to_string(),
            wind_speed: 3.2,
        };
        
        println!("\n🏙️  都市: {}", weather_data.city);
        println!("🌡️  気温: {}°C", weather_data.temperature);
        println!("💧 湿度: {}%", weather_data.humidity);
        println!("☁️  天気: {}", weather_data.description);
        println!("💨 風速: {} m/s", weather_data.wind_speed);
        
        Ok(())
    }
    
    /// JSONPlaceholder APIのデモ
    async fn demo_json_placeholder(&self, action: JsonPlaceholderAction) -> Result<()> {
        match action {
            JsonPlaceholderAction::ListPosts => self.list_posts().await?,
            JsonPlaceholderAction::CreatePost => self.create_post().await?,
            JsonPlaceholderAction::UpdatePost => self.update_post().await?,
            JsonPlaceholderAction::DeletePost => self.delete_post().await?,
        }
        Ok(())
    }
    
    /// 投稿リストを取得
    async fn list_posts(&self) -> Result<()> {
        println!("📝 投稿リストを取得中...");
        
        let response = self.client
            .get("https://jsonplaceholder.typicode.com/posts")
            .send()
            .await?;
        
        let posts: Vec<Post> = response.json().await?;
        
        println!("\n📋 最初の5件の投稿:");
        for post in posts.iter().take(5) {
            println!("\n--- 投稿 {} ---", post.id);
            println!("タイトル: {}", post.title);
            println!("本文: {}...", 
                post.body.chars().take(50).collect::<String>()
            );
            println!("ユーザーID: {}", post.user_id);
        }
        
        println!("\n📊 総投稿数: {}", posts.len());
        Ok(())
    }
    
    /// 新しい投稿を作成
    async fn create_post(&self) -> Result<()> {
        println!("📝 新しい投稿を作成中...");
        
        let new_post = CreatePost {
            title: "Rustで学ぶHTTPクライアント".to_string(),
            body: "Rustの非同期プログラミングとHTTP通信について学習しています。".to_string(),
            user_id: 1,
        };
        
        let response = self.client
            .post("https://jsonplaceholder.typicode.com/posts")
            .json(&new_post)
            .send()
            .await?;
        
        let created_post: Post = response.json().await?;
        
        println!("✅ 投稿が作成されました:");
        println!("ID: {}", created_post.id);
        println!("タイトル: {}", created_post.title);
        println!("本文: {}", created_post.body);
        
        Ok(())
    }
    
    /// 投稿を更新
    async fn update_post(&self) -> Result<()> {
        println!("📝 投稿を更新中...");
        
        let updated_post = CreatePost {
            title: "更新されたタイトル".to_string(),
            body: "この投稿は更新されました。".to_string(),
            user_id: 1,
        };
        
        let response = self.client
            .put("https://jsonplaceholder.typicode.com/posts/1")
            .json(&updated_post)
            .send()
            .await?;
        
        let updated: Post = response.json().await?;
        
        println!("✅ 投稿が更新されました:");
        println!("ID: {}", updated.id);
        println!("タイトル: {}", updated.title);
        println!("本文: {}", updated.body);
        
        Ok(())
    }
    
    /// 投稿を削除
    async fn delete_post(&self) -> Result<()> {
        println!("🗑️  投稿を削除中...");
        
        let response = self.client
            .delete("https://jsonplaceholder.typicode.com/posts/1")
            .send()
            .await?;
        
        println!("✅ 削除完了 (ステータス: {})", response.status());
        
        Ok(())
    }
}

/// 天気情報のレスポンス構造体
#[derive(Debug, Serialize, Deserialize)]
struct WeatherResponse {
    city: String,
    temperature: f64,
    humidity: u32,
    description: String,
    wind_speed: f64,
}

/// 投稿の構造体
#[derive(Debug, Serialize, Deserialize)]
struct Post {
    id: u32,
    title: String,
    body: String,
    #[serde(rename = "userId")]
    user_id: u32,
}

/// 新しい投稿を作成するための構造体
#[derive(Debug, Serialize)]
struct CreatePost {
    title: String,
    body: String,
    #[serde(rename = "userId")]
    user_id: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_http_client_creation() {
        let client = HttpClientTool::new();
        // クライアントが正常に作成されることを確認
        assert!(client.client.get("https://httpbin.org/get").build().is_ok());
    }

    #[tokio::test]
    async fn test_json_serialization() {
        let post = CreatePost {
            title: "Test Post".to_string(),
            body: "This is a test".to_string(),
            user_id: 1,
        };
        
        let json = serde_json::to_string(&post).unwrap();
        assert!(json.contains("Test Post"));
        assert!(json.contains("userId")); // serde rename の確認
    }
}
```

### 使用例と動作確認

```bash
# 基本的なGETリクエスト
cargo run get "https://httpbin.org/get"

# ヘッダー付きGETリクエスト  
cargo run get "https://httpbin.org/get" -H "Accept=application/json" -H "X-Custom=test"

# POSTリクエスト
cargo run post "https://httpbin.org/post" --data '{"name": "Rust", "type": "programming language"}'

# 天気情報（ダミー）
cargo run weather "Tokyo"

# JSONPlaceholder APIのデモ
cargo run json-placeholder list-posts
cargo run json-placeholder create-post
cargo run json-placeholder update-post
cargo run json-placeholder delete-post
```

## Rustの重要概念の解説

### 1. 非同期プログラミング（async/await）

```rust
#[tokio::main]  // メイン関数を非同期に変換
async fn main() -> Result<()> {
    // async 関数は Future を返す
}

async fn fetch_data() -> Result<String> {
    let response = reqwest::get("https://api.example.com")
        .await?;  // await で Future を待機
    let text = response.text().await?;
    Ok(text)
}
```

**重要なポイント**:
- `async fn` は `Future` を返す
- `.await` でFutureの完了を待機
- 非ブロッキング処理が可能

### 2. Future トレイト

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

// 手動でFutureを実装する例（通常は不要）
struct MyFuture;

impl Future for MyFuture {
    type Output = String;
    
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // 非同期処理の実装
        Poll::Ready("完了".to_string())
    }
}
```

### 3. エラーハンドリングの改善

```rust
use anyhow::Result;  // 簡単なエラーハンドリング
use thiserror::Error; // カスタムエラー型

#[derive(Error, Debug)]
enum HttpClientError {
    #[error("HTTPリクエストエラー: {0}")]
    RequestError(#[from] reqwest::Error),
    
    #[error("JSONパースエラー: {0}")]
    JsonError(#[from] serde_json::Error),
    
    #[error("無効なURL: {url}")]
    InvalidUrl { url: String },
}
```

### 4. HTTP クライアントの設定

```rust
let client = Client::builder()
    .user_agent("rust-http-client/1.0")  // ユーザーエージェント
    .timeout(Duration::from_secs(30))    // タイムアウト
    .build()?;
```

## ステップ2: 高度な非同期処理

### src/main.rs（拡張版）

```rust
use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::time::sleep;
use url::Url;

/// 高度なHTTPクライアント
struct AdvancedHttpClient {
    client: Client,
    base_url: Option<String>,
    default_headers: HashMap<String, String>,
}

impl AdvancedHttpClient {
    fn new() -> Self {
        let client = Client::builder()
            .user_agent("advanced-rust-http-client/1.0")
            .timeout(Duration::from_secs(30))
            .build()
            .expect("HTTPクライアントの作成に失敗しました");
        
        AdvancedHttpClient {
            client,
            base_url: None,
            default_headers: HashMap::new(),
        }
    }
    
    fn with_base_url(mut self, base_url: &str) -> Self {
        self.base_url = Some(base_url.to_string());
        self
    }
    
    fn with_default_header(mut self, key: &str, value: &str) -> Self {
        self.default_headers.insert(key.to_string(), value.to_string());
        self
    }
    
    /// 複数のURLに並行してリクエストを送信
    async fn fetch_multiple_urls(&self, urls: Vec<&str>) -> Result<Vec<ApiResponse>> {
        println!("🚀 {} 個のURLに並行リクエストを送信中...", urls.len());
        
        let start_time = Instant::now();
        
        // 並行処理でリクエストを実行
        let futures = urls.into_iter().map(|url| {
            let client = &self.client;
            async move {
                let request_start = Instant::now();
                
                match client.get(url).send().await {
                    Ok(response) => {
                        let status = response.status();
                        let elapsed = request_start.elapsed();
                        
                        match response.text().await {
                            Ok(body) => ApiResponse {
                                url: url.to_string(),
                                status_code: status.as_u16(),
                                success: status.is_success(),
                                response_time: elapsed,
                                body_length: body.len(),
                                error: None,
                            },
                            Err(e) => ApiResponse {
                                url: url.to_string(),
                                status_code: status.as_u16(),
                                success: false,
                                response_time: elapsed,
                                body_length: 0,
                                error: Some(e.to_string()),
                            }
                        }
                    }
                    Err(e) => ApiResponse {
                        url: url.to_string(),
                        status_code: 0,
                        success: false,
                        response_time: request_start.elapsed(),
                        body_length: 0,
                        error: Some(e.to_string()),
                    }
                }
            }
        });
        
        // 全てのFutureを並行実行
        let results = futures::future::join_all(futures).await;
        
        let total_elapsed = start_time.elapsed();
        
        println!("✅ 全リクエスト完了 (総時間: {:?})", total_elapsed);
        
        // 結果を表示
        for result in &results {
            let status = if result.success { "✅" } else { "❌" };
            println!("{} {} - {} ({:?})", 
                status, result.url, result.status_code, result.response_time);
            
            if let Some(error) = &result.error {
                println!("   エラー: {}", error);
            }
        }
        
        Ok(results)
    }
    
    /// リトライ機能付きのリクエスト
    async fn fetch_with_retry(&self, url: &str, max_retries: u32) -> Result<String> {
        let mut retries = 0;
        let mut last_error = None;
        
        while retries <= max_retries {
            if retries > 0 {
                let delay = Duration::from_millis(1000 * 2_u64.pow(retries - 1)); // 指数バックオフ
                println!("⏳ {}秒後にリトライ... ({}/{})", delay.as_secs(), retries, max_retries);
                sleep(delay).await;
            }
            
            match self.client.get(url).send().await {
                Ok(response) => {
                    if response.status().is_success() {
                        let body = response.text().await
                            .context("レスポンスの読み取りに失敗しました")?;
                        
                        if retries > 0 {
                            println!("✅ リトライ成功 (試行回数: {})", retries + 1);
                        }
                        
                        return Ok(body);
                    } else {
                        last_error = Some(format!("HTTPエラー: {}", response.status()));
                    }
                }
                Err(e) => {
                    last_error = Some(e.to_string());
                }
            }
            
            retries += 1;
        }
        
        Err(anyhow::anyhow!("最大リトライ回数に達しました: {}", 
            last_error.unwrap_or_else(|| "不明なエラー".to_string())))
    }
    
    /// ストリーミングダウンロード
    async fn download_file(&self, url: &str, file_path: &str) -> Result<()> {
        use tokio::fs::File;
        use tokio::io::AsyncWriteExt;
        
        println!("📥 ファイルをダウンロード中: {} -> {}", url, file_path);
        
        let response = self.client.get(url).send().await?;
        let total_size = response.content_length().unwrap_or(0);
        
        let mut file = File::create(file_path).await?;
        let mut downloaded = 0u64;
        let mut stream = response.bytes_stream();
        
        use futures_util::StreamExt;
        
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            downloaded += chunk.len() as u64;
            
            if total_size > 0 {
                let progress = (downloaded as f64 / total_size as f64) * 100.0;
                print!("\r📊 進捗: {:.1}% ({} / {} bytes)", 
                    progress, downloaded, total_size);
            }
        }
        
        println!("\n✅ ダウンロード完了: {}", file_path);
        Ok(())
    }
    
    /// レート制限付きのリクエスト
    async fn fetch_with_rate_limit(&self, urls: Vec<&str>, requests_per_second: u32) -> Result<Vec<String>> {
        let delay = Duration::from_millis(1000 / requests_per_second as u64);
        let mut results = Vec::new();
        
        println!("🐌 レート制限: {}req/sec でリクエストを実行", requests_per_second);
        
        for (i, url) in urls.iter().enumerate() {
            if i > 0 {
                sleep(delay).await;
            }
            
            match self.client.get(*url).send().await {
                Ok(response) => {
                    let body = response.text().await?;
                    results.push(body);
                    println!("✅ {}: 完了", url);
                }
                Err(e) => {
                    println!("❌ {}: エラー - {}", url, e);
                    results.push(String::new());
                }
            }
        }
        
        Ok(results)
    }
}

/// API レスポンスの情報
#[derive(Debug, Serialize)]
struct ApiResponse {
    url: String,
    status_code: u16,
    success: bool,
    response_time: Duration,
    body_length: usize,
    error: Option<String>,
}

/// 高度な機能のデモ
async fn demo_advanced_features() -> Result<()> {
    let client = AdvancedHttpClient::new()
        .with_base_url("https://httpbin.org")
        .with_default_header("User-Agent", "Advanced-Rust-Client");
    
    println!("=== 高度な非同期HTTP処理のデモ ===\n");
    
    // 1. 並行リクエスト
    println!("1️⃣  並行リクエストのテスト");
    let urls = vec![
        "https://httpbin.org/delay/1",
        "https://httpbin.org/delay/2", 
        "https://httpbin.org/get",
        "https://jsonplaceholder.typicode.com/posts/1",
    ];
    
    client.fetch_multiple_urls(urls).await?;
    
    println!("\n" + "=".repeat(50).as_str() + "\n");
    
    // 2. リトライ機能
    println!("2️⃣  リトライ機能のテスト");
    match client.fetch_with_retry("https://httpbin.org/status/503", 3).await {
        Ok(_) => println!("予期しない成功"),
        Err(e) => println!("期待通りのエラー: {}", e),
    }
    
    println!("\n" + "=".repeat(50).as_str() + "\n");
    
    // 3. レート制限
    println!("3️⃣  レート制限のテスト");
    let rate_limited_urls = vec![
        "https://httpbin.org/get",
        "https://httpbin.org/headers",
        "https://httpbin.org/user-agent",
    ];
    
    client.fetch_with_rate_limit(rate_limited_urls, 1).await?;
    
    Ok(())
}

// futures クレートを追加
#[tokio::main]
async fn main() -> Result<()> {
    // 基本機能のデモ
    let basic_client = HttpClientTool::new();
    
    println!("📡 JSONPlaceholder APIのテスト");
    basic_client.demo_json_placeholder(JsonPlaceholderAction::ListPosts).await?;
    
    println!("\n" + "=".repeat(70).as_str() + "\n");
    
    // 高度な機能のデモ
    demo_advanced_features().await?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_advanced_client() {
        let client = AdvancedHttpClient::new();
        let urls = vec!["https://httpbin.org/get"];
        
        let results = client.fetch_multiple_urls(urls).await.unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].success);
    }
    
    #[tokio::test]
    async fn test_retry_logic() {
        let client = AdvancedHttpClient::new();
        
        // 成功するURLでリトライロジックをテスト
        let result = client.fetch_with_retry("https://httpbin.org/get", 2).await;
        assert!(result.is_ok());
    }
}

// HttpClientTool の実装は前のコードと同じ...
```

### Cargo.toml に追加の依存関係

```toml
[dependencies]
# 前の依存関係に加えて以下を追加
futures = "0.3"
futures-util = "0.3"
```

## 重要なRustの概念のより深い理解

### 1. 並行処理と並列処理

```rust
// 逐次実行
for url in urls {
    let response = client.get(url).send().await?;
    // 一つずつ順番に実行
}

// 並行実行
let futures = urls.iter().map(|url| client.get(url).send());
let results = futures::future::join_all(futures).await;
// 全て同時に実行
```

### 2. Stream と非同期イテレータ

```rust
use futures_util::StreamExt;

let mut stream = response.bytes_stream();
while let Some(chunk) = stream.next().await {
    let chunk = chunk?;
    // チャンクを処理
}
```

### 3. 指数バックオフ

```rust
let delay = Duration::from_millis(1000 * 2_u64.pow(retries - 1));
//                                     ^^^^^^^^^^^^^^^^^^^^
//                                     1秒, 2秒, 4秒, 8秒...
```

### 4. エラー型の変換

```rust
use anyhow::{Context, Result};

let body = response.text().await
    .context("レスポンスの読み取りに失敗しました")?;
    //  ^^^^^^^
    //  エラーに追加情報を付与
```

## 演習問題

### 初級

1. **ヘルスチェック機能**: 複数のエンドポイントの生存状況をチェック
2. **APIレスポンス時間測定**: APIの応答時間を記録して統計を表示

### 中級

1. **認証付きリクエスト**: Bearer トークンやBasic認証に対応
2. **ファイルアップロード**: マルチパート形式でのファイルアップロード機能

### 上級

1. **WebSocket クライアント**: リアルタイム通信の実装
2. **HTTP/2 サポート**: HTTP/2の機能を活用したクライアント

### 演習問題のヒント

#### ヘルスチェック機能

```rust
#[derive(Debug, Serialize)]
struct HealthStatus {
    endpoint: String,
    status: String,  // "healthy", "unhealthy", "timeout"
    response_time: Duration,
    error: Option<String>,
}

async fn health_check(endpoints: Vec<&str>) -> Vec<HealthStatus> {
    let futures = endpoints.into_iter().map(|endpoint| async move {
        let start = Instant::now();
        
        match tokio::time::timeout(
            Duration::from_secs(5),
            reqwest::get(endpoint)
        ).await {
            Ok(Ok(response)) => {
                HealthStatus {
                    endpoint: endpoint.to_string(),
                    status: if response.status().is_success() { 
                        "healthy".to_string() 
                    } else { 
                        "unhealthy".to_string() 
                    },
                    response_time: start.elapsed(),
                    error: None,
                }
            }
            Ok(Err(e)) => {
                HealthStatus {
                    endpoint: endpoint.to_string(),
                    status: "unhealthy".to_string(),
                    response_time: start.elapsed(),
                    error: Some(e.to_string()),
                }
            }
            Err(_) => {
                HealthStatus {
                    endpoint: endpoint.to_string(),
                    status: "timeout".to_string(),
                    response_time: start.elapsed(),
                    error: Some("Timeout".to_string()),
                }
            }
        }
    });
    
    futures::future::join_all(futures).await
}
```

#### 認証付きリクエスト

```rust
struct AuthenticatedClient {
    client: Client,
    auth_token: Option<String>,
}

impl AuthenticatedClient {
    fn with_bearer_token(mut self, token: &str) -> Self {
        self.auth_token = Some(format!("Bearer {}", token));
        self
    }
    
    async fn authenticated_get(&self, url: &str) -> Result<reqwest::Response> {
        let mut request = self.client.get(url);
        
        if let Some(ref token) = self.auth_token {
            request = request.header("Authorization", token);
        }
        
        Ok(request.send().await?)
    }
}
```

## まとめ

この章では、HTTPクライアントを通じて、以下のRustの重要な概念を学習しました：

### 技術的な学習内容

- ✅ **非同期プログラミング**: async/await による並行処理
- ✅ **Future トレイト**: Rustの非同期処理の基盤
- ✅ **HTTP クライアント**: reqwest クレートの実践的活用
- ✅ **エラーハンドリング**: anyhow/thiserror による統合的エラー処理
- ✅ **並行処理**: 複数のリクエストの同時実行
- ✅ **ストリーミング**: 大きなデータの効率的な処理
- ✅ **リトライとレート制限**: 実用的なHTTPクライアント機能

### 非同期プログラミングの利点

1. **効率性**: ブロッキング処理を回避
2. **スケーラビリティ**: 多数の同時接続を処理
3. **レスポンシブ**: UIをブロックしない
4. **リソース効率**: 少ないスレッドで多くの処理

### 次のステップ

次の章では、正規表現とログ解析を学習します：
- 正規表現による高度なパターンマッチング
- ファイル処理の応用
- 関数型プログラミングの更なる活用
- パフォーマンス最適化の技法

---

**重要**: 非同期プログラミングは現代のアプリケーション開発において必須のスキルです。この章で学んだ概念は、WebサーバーやAPIクライアントなど、多くの場面で活用できます！