# 第7章: マルチスレッドWebサーバー

## 学習目標

この章を完了すると、以下のRustの概念を理解できるようになります：

- **並行性とスレッド**: 安全なマルチスレッドプログラミング
- **ライフタイム**: より複雑なライフタイム関係の理解
- **Arc と Mutex**: スレッド間の安全なデータ共有
- **チャンネル**: スレッド間通信の実践
- **所有権の高度な活用**: スレッド境界での所有権管理

## オブジェクト指向との比較

### スレッド安全性の違い

| Java/C# | Rust |
|---------|------|
| ```java<br>// Java: 実行時にスレッド安全性をチェック<br>private volatile Map<String, String> cache<br>    = new ConcurrentHashMap<>();<br><br>// データ競合の可能性<br>public void updateCache(String key, String value) {<br>    cache.put(key, value); // スレッド安全<br>}``` | ```rust<br>// Rust: コンパイル時にスレッド安全性を保証<br>use std::sync::{Arc, Mutex};<br>type Cache = Arc<Mutex<HashMap<String, String>>>;<br><br>// データ競合は不可能<br>fn update_cache(cache: &Cache, key: String, value: String) {<br>    cache.lock().unwrap().insert(key, value);<br>}``` |

### 共有状態の管理

| Java/C# | Rust |
|---------|------|
| ```java<br>// synchronized ブロック<br>synchronized(sharedResource) {<br>    sharedResource.modify();<br>}``` | ```rust<br>// Mutex による排他制御<br>let guard = shared_resource.lock().unwrap();<br>guard.modify(); // guard が Drop されると自動的にロック解除``` |

## プロジェクトのセットアップ

```bash
cargo new chapter07-web-server
cd chapter07-web-server
```

### Cargo.toml の設定

```toml
[package]
name = "chapter07-web-server"
version = "0.1.0"
edition = "2021"

[dependencies]
# 基本的なユーティリティ
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# CLI
clap = { version = "4.0", features = ["derive"] }

# エラーハンドリング
anyhow = "1.0"
thiserror = "1.0"

# 日時処理
chrono = { version = "0.4", features = ["serde"] }

# ログ
env_logger = "0.10"
log = "0.4"

# ファイル操作
mime_guess = "2.0"

# 設定管理
dirs = "5.0"
```

## ステップ1: 基本的なWebサーバー

### src/main.rs

```rust
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use log::{error, info, warn};
use std::collections::HashMap;
use std::fs;
use std::io::prelude::*;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn main() -> Result<()> {
    env_logger::init();
    
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Serve { port, threads, directory } => {
            let config = ServerConfig {
                port,
                thread_pool_size: threads,
                static_dir: directory,
                max_request_size: 1024 * 1024, // 1MB
            };
            
            let server = WebServer::new(config)?;
            server.start()?;
        }
        Commands::Benchmark { url, requests, concurrency } => {
            benchmark_server(&url, requests, concurrency)?;
        }
    }
    
    Ok(())
}

#[derive(Parser)]
#[command(name = "web-server")]
#[command(about = "Rustで作るマルチスレッドWebサーバー")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Webサーバーを起動
    Serve {
        /// ポート番号
        #[arg(short, long, default_value = "8080")]
        port: u16,
        /// ワーカースレッド数
        #[arg(short, long, default_value = "4")]
        threads: usize,
        /// 静的ファイルディレクトリ
        #[arg(short, long, default_value = "./static")]
        directory: String,
    },
    /// サーバーのベンチマーク
    Benchmark {
        /// ベンチマーク対象のURL
        #[arg(default_value = "http://localhost:8080")]
        url: String,
        /// リクエスト数
        #[arg(short, long, default_value = "1000")]
        requests: usize,
        /// 並行数
        #[arg(short, long, default_value = "10")]
        concurrency: usize,
    },
}

/// サーバー設定
#[derive(Debug, Clone)]
struct ServerConfig {
    port: u16,
    thread_pool_size: usize,
    static_dir: String,
    max_request_size: usize,
}

/// HTTPリクエスト
#[derive(Debug)]
struct HttpRequest {
    method: String,
    path: String,
    version: String,
    headers: HashMap<String, String>,
    body: String,
}

/// HTTPレスポンス
#[derive(Debug)]
struct HttpResponse {
    status_code: u16,
    status_text: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl HttpResponse {
    fn new(status_code: u16, status_text: &str) -> Self {
        HttpResponse {
            status_code,
            status_text: status_text.to_string(),
            headers: HashMap::new(),
            body: Vec::new(),
        }
    }
    
    fn header(mut self, key: &str, value: &str) -> Self {
        self.headers.insert(key.to_string(), value.to_string());
        self
    }
    
    fn body(mut self, content: Vec<u8>) -> Self {
        self.body = content;
        self
    }
    
    fn to_bytes(&self) -> Vec<u8> {
        let mut response = format!(
            "HTTP/1.1 {} {}\r\n",
            self.status_code, self.status_text
        );
        
        // ヘッダーを追加
        for (key, value) in &self.headers {
            response.push_str(&format!("{}: {}\r\n", key, value));
        }
        
        // Content-Length を自動設定
        response.push_str(&format!("Content-Length: {}\r\n", self.body.len()));
        response.push_str("\r\n");
        
        let mut bytes = response.into_bytes();
        bytes.extend(&self.body);
        bytes
    }
}

/// スレッドプール
struct ThreadPool {
    workers: Vec<Worker>,
    sender: std::sync::mpsc::Sender<Job>,
}

type Job = Box<dyn FnOnce() + Send + 'static>;

impl ThreadPool {
    fn new(size: usize) -> Result<ThreadPool> {
        assert!(size > 0);
        
        let (sender, receiver) = std::sync::mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        
        let mut workers = Vec::with_capacity(size);
        
        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver))?);
        }
        
        Ok(ThreadPool { workers, sender })
    }
    
    fn execute<F>(&self, f: F) -> Result<()>
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.send(job).context("ワーカーへのジョブ送信に失敗")?;
        Ok(())
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        info!("スレッドプールをシャットダウン中...");
        
        for worker in &mut self.workers {
            info!("ワーカー {} をシャットダウン中", worker.id);
            
            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}

/// ワーカースレッド
struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<std::sync::mpsc::Receiver<Job>>>) -> Result<Worker> {
        let thread = thread::spawn(move || loop {
            let job = receiver.lock().unwrap().recv();
            
            match job {
                Ok(job) => {
                    info!("ワーカー {} がジョブを実行中", id);
                    job();
                }
                Err(_) => {
                    info!("ワーカー {} は終了します", id);
                    break;
                }
            }
        });
        
        Ok(Worker {
            id,
            thread: Some(thread),
        })
    }
}

/// Webサーバーのメインクラス
struct WebServer {
    config: ServerConfig,
    request_stats: Arc<Mutex<RequestStats>>,
}

/// リクエスト統計
#[derive(Debug, Default)]
struct RequestStats {
    total_requests: usize,
    successful_requests: usize,
    failed_requests: usize,
    total_bytes_sent: usize,
    start_time: Option<SystemTime>,
}

impl RequestStats {
    fn record_request(&mut self, success: bool, bytes_sent: usize) {
        self.total_requests += 1;
        if success {
            self.successful_requests += 1;
        } else {
            self.failed_requests += 1;
        }
        self.total_bytes_sent += bytes_sent;
        
        if self.start_time.is_none() {
            self.start_time = Some(SystemTime::now());
        }
    }
    
    fn get_summary(&self) -> String {
        let uptime = self.start_time
            .map(|start| SystemTime::now().duration_since(start).unwrap_or_default())
            .unwrap_or_default();
            
        format!(
            "統計: {} リクエスト ({} 成功, {} 失敗), {} バイト送信, 稼働時間 {:.1}秒",
            self.total_requests,
            self.successful_requests,
            self.failed_requests,
            self.total_bytes_sent,
            uptime.as_secs_f64()
        )
    }
}

impl WebServer {
    fn new(config: ServerConfig) -> Result<Self> {
        // 静的ファイルディレクトリの作成
        if !Path::new(&config.static_dir).exists() {
            fs::create_dir_all(&config.static_dir)
                .context("静的ファイルディレクトリの作成に失敗")?;
            
            // デフォルトファイルの作成
            fs::write(
                Path::new(&config.static_dir).join("index.html"),
                include_str!("../static/index.html")
            )?;
        }
        
        Ok(WebServer {
            config,
            request_stats: Arc::new(Mutex::new(RequestStats::default())),
        })
    }
    
    fn start(&self) -> Result<()> {
        let addr = format!("127.0.0.1:{}", self.config.port);
        let listener = TcpListener::bind(&addr)
            .context(format!("ポート {} でのリスニングに失敗", self.config.port))?;
        
        info!("🚀 サーバーを開始しました: http://{}", addr);
        info!("📁 静的ファイル: {}", self.config.static_dir);
        info!("🧵 スレッドプール: {} ワーカー", self.config.thread_pool_size);
        
        let pool = ThreadPool::new(self.config.thread_pool_size)?;
        
        // 統計表示用の別スレッドを開始
        let stats_clone = Arc::clone(&self.request_stats);
        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_secs(30));
                let stats = stats_clone.lock().unwrap();
                info!("📊 {}", stats.get_summary());
            }
        });
        
        for stream in listener.incoming() {
            let stream = stream.context("接続の受け入れに失敗")?;
            let config = self.config.clone();
            let stats = Arc::clone(&self.request_stats);
            
            pool.execute(move || {
                if let Err(e) = handle_connection(stream, &config, &stats) {
                    error!("接続処理でエラー: {}", e);
                }
            })?;
        }
        
        Ok(())
    }
}

/// 接続処理
fn handle_connection(
    mut stream: TcpStream,
    config: &ServerConfig,
    stats: &Arc<Mutex<RequestStats>>,
) -> Result<()> {
    let request = parse_request(&mut stream, config.max_request_size)?;
    let response = route_request(request, config)?;
    
    let response_bytes = response.to_bytes();
    let bytes_sent = response_bytes.len();
    
    stream.write_all(&response_bytes)?;
    stream.flush()?;
    
    // 統計を更新
    {
        let mut stats = stats.lock().unwrap();
        stats.record_request(response.status_code < 400, bytes_sent);
    }
    
    Ok(())
}

/// HTTPリクエストのパース
fn parse_request(stream: &mut TcpStream, max_size: usize) -> Result<HttpRequest> {
    let mut buffer = vec![0; max_size];
    let bytes_read = stream.read(&mut buffer)?;
    let request_str = String::from_utf8_lossy(&buffer[..bytes_read]);
    
    let lines: Vec<&str> = request_str.lines().collect();
    if lines.is_empty() {
        return Err(anyhow::anyhow!("空のリクエスト"));
    }
    
    // リクエストラインをパース
    let request_line_parts: Vec<&str> = lines[0].split_whitespace().collect();
    if request_line_parts.len() != 3 {
        return Err(anyhow::anyhow!("無効なリクエストライン"));
    }
    
    let method = request_line_parts[0].to_string();
    let path = request_line_parts[1].to_string();
    let version = request_line_parts[2].to_string();
    
    // ヘッダーをパース
    let mut headers = HashMap::new();
    let mut body_start = None;
    
    for (i, line) in lines.iter().enumerate().skip(1) {
        if line.is_empty() {
            body_start = Some(i + 1);
            break;
        }
        
        if let Some((key, value)) = line.split_once(':') {
            headers.insert(
                key.trim().to_lowercase(),
                value.trim().to_string()
            );
        }
    }
    
    // ボディをパース
    let body = if let Some(start) = body_start {
        lines[start..].join("\n")
    } else {
        String::new()
    };
    
    Ok(HttpRequest {
        method,
        path,
        version,
        headers,
        body,
    })
}

/// ルーティング
fn route_request(request: HttpRequest, config: &ServerConfig) -> Result<HttpResponse> {
    info!("{} {}", request.method, request.path);
    
    match request.method.as_str() {
        "GET" => handle_get(request, config),
        "POST" => handle_post(request),
        "PUT" => handle_put(request),
        "DELETE" => handle_delete(request),
        _ => Ok(HttpResponse::new(405, "Method Not Allowed")
            .header("Allow", "GET, POST, PUT, DELETE")
            .body(b"Method not allowed".to_vec())),
    }
}

/// GETリクエスト処理
fn handle_get(request: HttpRequest, config: &ServerConfig) -> Result<HttpResponse> {
    match request.path.as_str() {
        "/" => serve_static_file("index.html", config),
        "/api/status" => {
            let status = serde_json::json!({
                "status": "running",
                "timestamp": chrono::Utc::now().to_rfc3339(),
                "server": "Rust Web Server v1.0"
            });
            Ok(HttpResponse::new(200, "OK")
                .header("Content-Type", "application/json")
                .body(status.to_string().into_bytes()))
        }
        "/api/health" => {
            Ok(HttpResponse::new(200, "OK")
                .header("Content-Type", "text/plain")
                .body(b"healthy".to_vec()))
        }
        path if path.starts_with("/api/") => {
            handle_api_request(path, &request)
        }
        _ => serve_static_file(&request.path.trim_start_matches('/'), config),
    }
}

/// 静的ファイル配信
fn serve_static_file(file_path: &str, config: &ServerConfig) -> Result<HttpResponse> {
    let safe_path = file_path.trim_start_matches('/');
    let full_path = Path::new(&config.static_dir).join(safe_path);
    
    // パストラバーサル攻撃を防ぐ
    if !full_path.starts_with(&config.static_dir) {
        return Ok(HttpResponse::new(403, "Forbidden")
            .header("Content-Type", "text/plain")
            .body(b"Access denied".to_vec()));
    }
    
    if full_path.is_file() {
        let content = fs::read(&full_path)
            .context("ファイル読み取りエラー")?;
        
        let content_type = mime_guess::from_path(&full_path)
            .first_or_text_plain()
            .to_string();
        
        Ok(HttpResponse::new(200, "OK")
            .header("Content-Type", &content_type)
            .header("Cache-Control", "public, max-age=3600")
            .body(content))
    } else {
        Ok(HttpResponse::new(404, "Not Found")
            .header("Content-Type", "text/html")
            .body(include_bytes!("../static/404.html").to_vec()))
    }
}

/// APIリクエスト処理
fn handle_api_request(path: &str, request: &HttpRequest) -> Result<HttpResponse> {
    match path {
        "/api/echo" => {
            let echo_response = serde_json::json!({
                "method": request.method,
                "path": request.path,
                "headers": request.headers,
                "body": request.body,
                "timestamp": chrono::Utc::now().to_rfc3339()
            });
            
            Ok(HttpResponse::new(200, "OK")
                .header("Content-Type", "application/json")
                .body(echo_response.to_string().into_bytes()))
        }
        _ => Ok(HttpResponse::new(404, "Not Found")
            .header("Content-Type", "application/json")
            .body(br#"{"error": "API endpoint not found"}"#.to_vec())),
    }
}

/// POSTリクエスト処理
fn handle_post(request: HttpRequest) -> Result<HttpResponse> {
    if request.path == "/api/data" {
        // JSONデータを受け取る例
        match serde_json::from_str::<serde_json::Value>(&request.body) {
            Ok(data) => {
                let response = serde_json::json!({
                    "status": "received",
                    "data": data,
                    "timestamp": chrono::Utc::now().to_rfc3339()
                });
                
                Ok(HttpResponse::new(200, "OK")
                    .header("Content-Type", "application/json")
                    .body(response.to_string().into_bytes()))
            }
            Err(_) => {
                Ok(HttpResponse::new(400, "Bad Request")
                    .header("Content-Type", "application/json")
                    .body(br#"{"error": "Invalid JSON"}"#.to_vec()))
            }
        }
    } else {
        Ok(HttpResponse::new(404, "Not Found")
            .body(b"Not found".to_vec()))
    }
}

/// PUTリクエスト処理
fn handle_put(request: HttpRequest) -> Result<HttpResponse> {
    Ok(HttpResponse::new(200, "OK")
        .header("Content-Type", "application/json")
        .body(format!(r#"{{"message": "PUT received", "path": "{}"}}"#, request.path).into_bytes()))
}

/// DELETEリクエスト処理
fn handle_delete(request: HttpRequest) -> Result<HttpResponse> {
    Ok(HttpResponse::new(200, "OK")
        .header("Content-Type", "application/json")
        .body(format!(r#"{{"message": "DELETE received", "path": "{}"}}"#, request.path).into_bytes()))
}

/// ベンチマーク機能
fn benchmark_server(url: &str, requests: usize, concurrency: usize) -> Result<()> {
    println!("🚀 ベンチマーク開始");
    println!("URL: {}", url);
    println!("リクエスト数: {}", requests);
    println!("並行数: {}", concurrency);
    println!();
    
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::Instant;
    
    let completed = Arc::new(AtomicUsize::new(0));
    let errors = Arc::new(AtomicUsize::new(0));
    let start_time = Instant::now();
    
    let requests_per_thread = requests / concurrency;
    let remaining_requests = requests % concurrency;
    
    let mut handles = Vec::new();
    
    for i in 0..concurrency {
        let thread_requests = if i < remaining_requests {
            requests_per_thread + 1
        } else {
            requests_per_thread
        };
        
        let url = url.to_string();
        let completed = Arc::clone(&completed);
        let errors = Arc::clone(&errors);
        
        let handle = thread::spawn(move || {
            for _ in 0..thread_requests {
                // 簡易HTTPクライアント（実際の使用では reqwest を使用）
                match make_http_request(&url) {
                    Ok(_) => {
                        completed.fetch_add(1, Ordering::SeqCst);
                    }
                    Err(_) => {
                        errors.fetch_add(1, Ordering::SeqCst);
                    }
                }
            }
        });
        
        handles.push(handle);
    }
    
    // 進捗表示
    let progress_completed = Arc::clone(&completed);
    let progress_handle = thread::spawn(move || {
        while progress_completed.load(Ordering::SeqCst) < requests {
            let current = progress_completed.load(Ordering::SeqCst);
            let progress = (current as f64 / requests as f64) * 100.0;
            print!("\r進捗: {:.1}% ({}/{})", progress, current, requests);
            std::io::stdout().flush().unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });
    
    // 全スレッドの完了を待機
    for handle in handles {
        handle.join().unwrap();
    }
    
    progress_handle.join().unwrap();
    
    let elapsed = start_time.elapsed();
    let completed_requests = completed.load(Ordering::SeqCst);
    let error_count = errors.load(Ordering::SeqCst);
    
    println!("\n\n📊 ベンチマーク結果:");
    println!("総リクエスト数: {}", requests);
    println!("成功: {}", completed_requests);
    println!("失敗: {}", error_count);
    println!("実行時間: {:.2}秒", elapsed.as_secs_f64());
    println!("RPS (Requests per Second): {:.2}", completed_requests as f64 / elapsed.as_secs_f64());
    
    Ok(())
}

/// 簡易HTTPリクエスト（ベンチマーク用）
fn make_http_request(url: &str) -> Result<()> {
    use std::io::Write;
    
    // URLをパース（簡易版）
    if !url.starts_with("http://") {
        return Err(anyhow::anyhow!("HTTPのみサポート"));
    }
    
    let url_without_protocol = &url[7..];
    let parts: Vec<&str> = url_without_protocol.splitn(2, '/').collect();
    let host_port = parts[0];
    let path = if parts.len() > 1 { 
        format!("/{}", parts[1]) 
    } else { 
        "/".to_string() 
    };
    
    let mut stream = TcpStream::connect(host_port)
        .context("サーバーへの接続に失敗")?;
    
    let request = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        path, host_port
    );
    
    stream.write_all(request.as_bytes())?;
    
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    
    if response.starts_with("HTTP/1.1 200") {
        Ok(())
    } else {
        Err(anyhow::anyhow!("非200レスポンス"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_response_creation() {
        let response = HttpResponse::new(200, "OK")
            .header("Content-Type", "text/html")
            .body(b"Hello, World!".to_vec());
        
        let bytes = response.to_bytes();
        let response_str = String::from_utf8_lossy(&bytes);
        
        assert!(response_str.contains("HTTP/1.1 200 OK"));
        assert!(response_str.contains("Content-Type: text/html"));
        assert!(response_str.contains("Content-Length: 13"));
        assert!(response_str.ends_with("Hello, World!"));
    }

    #[test]
    fn test_thread_pool_creation() {
        let pool = ThreadPool::new(4);
        assert!(pool.is_ok());
    }
}
```

### 静的ファイル用ディレクトリの作成

```bash
mkdir -p static

# index.html
cat << 'EOF' > static/index.html
<!DOCTYPE html>
<html lang="ja">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Rust Web Server</title>
    <style>
        body { 
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; 
            max-width: 800px; 
            margin: 0 auto; 
            padding: 20px; 
            line-height: 1.6; 
            background: #f5f5f5;
        }
        .container { 
            background: white; 
            padding: 30px; 
            border-radius: 10px; 
            box-shadow: 0 2px 10px rgba(0,0,0,0.1); 
        }
        .header { 
            text-align: center; 
            color: #333; 
            margin-bottom: 30px; 
        }
        .api-section { 
            background: #f8f9fa; 
            padding: 20px; 
            border-radius: 5px; 
            margin: 20px 0; 
        }
        .endpoint { 
            background: #e9ecef; 
            padding: 10px; 
            border-radius: 3px; 
            margin: 10px 0; 
            font-family: monospace; 
        }
        button { 
            background: #007bff; 
            color: white; 
            border: none; 
            padding: 10px 20px; 
            border-radius: 5px; 
            cursor: pointer; 
            margin: 5px; 
        }
        button:hover { background: #0056b3; }
        #output { 
            background: #f8f9fa; 
            border: 1px solid #dee2e6; 
            padding: 15px; 
            border-radius: 5px; 
            margin-top: 20px; 
            white-space: pre-wrap; 
            font-family: monospace; 
        }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>🦀 Rust Web Server</h1>
            <p>マルチスレッド対応のWebサーバーが稼働中です</p>
        </div>
        
        <div class="api-section">
            <h2>📡 API エンドポイント</h2>
            
            <div class="endpoint">
                <strong>GET /api/status</strong> - サーバーステータス
                <button onclick="fetchAPI('/api/status')">テスト</button>
            </div>
            
            <div class="endpoint">
                <strong>GET /api/health</strong> - ヘルスチェック
                <button onclick="fetchAPI('/api/health')">テスト</button>
            </div>
            
            <div class="endpoint">
                <strong>GET /api/echo</strong> - エコーサービス
                <button onclick="fetchAPI('/api/echo')">テスト</button>
            </div>
            
            <div class="endpoint">
                <strong>POST /api/data</strong> - データ受信テスト
                <button onclick="postData()">テスト</button>
            </div>
        </div>
        
        <div>
            <h2>📊 機能</h2>
            <ul>
                <li>✅ マルチスレッド処理</li>
                <li>✅ 静的ファイル配信</li>
                <li>✅ REST API サポート</li>
                <li>✅ JSON レスポンス</li>
                <li>✅ エラーハンドリング</li>
                <li>✅ セキュリティ (パストラバーサル防止)</li>
                <li>✅ アクセス統計</li>
                <li>✅ ベンチマーク機能</li>
            </ul>
        </div>
        
        <div id="output"></div>
    </div>
    
    <script>
        async function fetchAPI(endpoint) {
            const output = document.getElementById('output');
            output.textContent = 'リクエスト中...';
            
            try {
                const response = await fetch(endpoint);
                const contentType = response.headers.get('content-type');
                
                let data;
                if (contentType && contentType.includes('application/json')) {
                    data = await response.json();
                    output.textContent = JSON.stringify(data, null, 2);
                } else {
                    data = await response.text();
                    output.textContent = data;
                }
            } catch (error) {
                output.textContent = 'エラー: ' + error.message;
            }
        }
        
        async function postData() {
            const output = document.getElementById('output');
            output.textContent = 'POSTリクエスト送信中...';
            
            try {
                const response = await fetch('/api/data', {
                    method: 'POST',
                    headers: {
                        'Content-Type': 'application/json',
                    },
                    body: JSON.stringify({
                        message: 'Hello from Rust Web Server!',
                        timestamp: new Date().toISOString(),
                        data: { test: true, number: 42 }
                    })
                });
                
                const data = await response.json();
                output.textContent = JSON.stringify(data, null, 2);
            } catch (error) {
                output.textContent = 'エラー: ' + error.message;
            }
        }
        
        // ページロード時にステータスを取得
        window.onload = () => fetchAPI('/api/status');
    </script>
</body>
</html>
EOF

# 404.html
cat << 'EOF' > static/404.html
<!DOCTYPE html>
<html lang="ja">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>404 - ページが見つかりません</title>
    <style>
        body { 
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; 
            text-align: center; 
            margin-top: 100px; 
            background: #f5f5f5; 
        }
        .container { 
            max-width: 500px; 
            margin: 0 auto; 
            background: white; 
            padding: 50px; 
            border-radius: 10px; 
            box-shadow: 0 2px 10px rgba(0,0,0,0.1); 
        }
        h1 { color: #dc3545; font-size: 4em; margin: 0; }
        p { color: #666; font-size: 1.2em; }
        a { color: #007bff; text-decoration: none; }
        a:hover { text-decoration: underline; }
    </style>
</head>
<body>
    <div class="container">
        <h1>404</h1>
        <p>申し訳ございません。お探しのページが見つかりません。</p>
        <p><a href="/">ホームに戻る</a></p>
    </div>
</body>
</html>
EOF
```

### 使用例と動作確認

```bash
# Webサーバーを起動（デフォルト: ポート8080、4スレッド）
cargo run serve

# カスタム設定でサーバーを起動
cargo run serve --port 3000 --threads 8 --directory ./my-static

# ベンチマークを実行
cargo run benchmark --requests 1000 --concurrency 10

# 別のターミナルでテスト
curl http://localhost:8080/api/status
curl -X POST http://localhost:8080/api/data -H "Content-Type: application/json" -d '{"test": "data"}'
```

## Rustの重要概念の解説

### 1. Arc (Atomically Reference Counted)

```rust
let stats = Arc::new(Mutex::new(RequestStats::default()));
let stats_clone = Arc::clone(&stats);  // 参照カウントをインクリメント

// 複数のスレッドで安全に共有できる
thread::spawn(move || {
    let stats = stats_clone.lock().unwrap();  // Mutexでロック
    // スレッド安全な操作
});
```

**Arc の特徴**:
- **参照カウント**: 自動的にメモリを管理
- **スレッド安全**: 原子的操作で参照カウントを更新
- **不変共有**: データへの読み取りアクセスを安全に共有

### 2. Mutex (Mutual Exclusion)

```rust
let shared_data = Arc::new(Mutex::new(Vec::new()));

// ロックを取得してデータにアクセス
{
    let mut data = shared_data.lock().unwrap();
    data.push(42);  // 排他的にアクセス
}  // スコープを抜けると自動的にロック解除
```

**Mutex の特徴**:
- **排他制御**: 一度に一つのスレッドのみアクセス許可
- **自動解放**: ガード（MutexGuard）がDropされると自動でロック解除
- **デッドロック防止**: Rustの所有権システムが多くのデッドロックを防ぐ

### 3. チャンネル（mpsc: multiple producer, single consumer）

```rust
let (sender, receiver) = std::sync::mpsc::channel();
let receiver = Arc::new(Mutex::new(receiver));

// 複数のスレッドから送信
for i in 0..4 {
    let sender = sender.clone();
    thread::spawn(move || {
        sender.send(format!("Message {}", i)).unwrap();
    });
}

// 一つのスレッドで受信
let job = receiver.lock().unwrap().recv();
```

### 4. 所有権とライフタイム

```rust
fn handle_connection(
    mut stream: TcpStream,          // streamの所有権を取得
    config: &ServerConfig,          // 不変借用
    stats: &Arc<Mutex<RequestStats>>, // Arcへの参照
) -> Result<()> {
    // この関数内でstreamを自由に使用可能
    // config は読み取り専用
    // stats は共有可能
    Ok(())
}
```

## ステップ2: 高度なWebサーバー機能

### 追加機能の実装

```rust
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::Instant;

/// キャッシュシステム
#[derive(Clone)]
struct CacheEntry {
    data: Vec<u8>,
    created_at: Instant,
    access_count: usize,
}

/// 高度なWebサーバー
struct AdvancedWebServer {
    basic_server: WebServer,
    cache: Arc<RwLock<HashMap<String, CacheEntry>>>,
    rate_limiter: Arc<RwLock<HashMap<String, RateLimitEntry>>>,
}

#[derive(Clone)]
struct RateLimitEntry {
    requests: usize,
    window_start: Instant,
}

impl AdvancedWebServer {
    fn new(config: ServerConfig) -> Result<Self> {
        Ok(AdvancedWebServer {
            basic_server: WebServer::new(config)?,
            cache: Arc::new(RwLock::new(HashMap::new())),
            rate_limiter: Arc::new(RwLock::new(HashMap::new())),
        })
    }
    
    /// キャッシュ機能付きファイル配信
    fn serve_cached_file(&self, path: &str, config: &ServerConfig) -> Result<HttpResponse> {
        let cache_key = format!("static:{}", path);
        
        // まず読み取り専用ロックでキャッシュを確認
        {
            let cache = self.cache.read().unwrap();
            if let Some(entry) = cache.get(&cache_key) {
                // キャッシュの有効期限をチェック（1時間）
                if entry.created_at.elapsed().as_secs() < 3600 {
                    info!("キャッシュヒット: {}", path);
                    
                    // アクセス回数をインクリメント（書き込みロックが必要）
                    drop(cache);  // 読み取りロックを解除
                    {
                        let mut cache = self.cache.write().unwrap();
                        if let Some(entry) = cache.get_mut(&cache_key) {
                            entry.access_count += 1;
                        }
                    }
                    
                    let content_type = mime_guess::from_path(path)
                        .first_or_text_plain()
                        .to_string();
                    
                    return Ok(HttpResponse::new(200, "OK")
                        .header("Content-Type", &content_type)
                        .header("X-Cache", "HIT")
                        .body(entry.data.clone()));
                }
            }
        }
        
        // キャッシュミス：ファイルを読み込んでキャッシュに保存
        info!("キャッシュミス: {}", path);
        let safe_path = path.trim_start_matches('/');
        let full_path = Path::new(&config.static_dir).join(safe_path);
        
        if full_path.is_file() {
            let content = fs::read(&full_path)?;
            let content_type = mime_guess::from_path(&full_path)
                .first_or_text_plain()
                .to_string();
            
            // キャッシュに保存
            {
                let mut cache = self.cache.write().unwrap();
                cache.insert(cache_key, CacheEntry {
                    data: content.clone(),
                    created_at: Instant::now(),
                    access_count: 1,
                });
            }
            
            Ok(HttpResponse::new(200, "OK")
                .header("Content-Type", &content_type)
                .header("X-Cache", "MISS")
                .body(content))
        } else {
            Ok(HttpResponse::new(404, "Not Found")
                .body(b"File not found".to_vec()))
        }
    }
    
    /// レート制限チェック
    fn check_rate_limit(&self, client_ip: &str) -> bool {
        const MAX_REQUESTS: usize = 100;  // 1分間に100リクエスト
        const WINDOW_SECONDS: u64 = 60;
        
        let mut rate_limiter = self.rate_limiter.write().unwrap();
        let now = Instant::now();
        
        let entry = rate_limiter.entry(client_ip.to_string())
            .or_insert_with(|| RateLimitEntry {
                requests: 0,
                window_start: now,
            });
        
        // 時間窓をリセット
        if now.duration_since(entry.window_start).as_secs() >= WINDOW_SECONDS {
            entry.requests = 0;
            entry.window_start = now;
        }
        
        entry.requests += 1;
        
        if entry.requests > MAX_REQUESTS {
            warn!("レート制限に達しました: {} ({} requests)", client_ip, entry.requests);
            false
        } else {
            true
        }
    }
    
    /// キャッシュ統計
    fn get_cache_stats(&self) -> serde_json::Value {
        let cache = self.cache.read().unwrap();
        let total_entries = cache.len();
        let total_access_count: usize = cache.values().map(|e| e.access_count).sum();
        let total_size: usize = cache.values().map(|e| e.data.len()).sum();
        
        serde_json::json!({
            "total_entries": total_entries,
            "total_access_count": total_access_count,
            "total_size_bytes": total_size,
            "avg_size_bytes": if total_entries > 0 { total_size / total_entries } else { 0 }
        })
    }
    
    /// キャッシュクリア
    fn clear_cache(&self) {
        let mut cache = self.cache.write().unwrap();
        let cleared_count = cache.len();
        cache.clear();
        info!("キャッシュをクリアしました: {} エントリ", cleared_count);
    }
}

/// WebSocket 対応の基本実装
#[derive(Debug)]
struct WebSocketConnection {
    stream: TcpStream,
    connected: bool,
}

impl WebSocketConnection {
    fn new(stream: TcpStream) -> Self {
        WebSocketConnection {
            stream,
            connected: false,
        }
    }
    
    /// WebSocket ハンドシェイク
    fn handshake(&mut self, request: &HttpRequest) -> Result<()> {
        if let Some(key) = request.headers.get("sec-websocket-key") {
            // WebSocket キーを処理（実際の実装では SHA-1 + Base64 が必要）
            let accept_key = format!("{}258EAFA5-E914-47DA-95CA-C5AB0DC85B11", key);
            
            let response = format!(
                "HTTP/1.1 101 Switching Protocols\r\n\
                 Upgrade: websocket\r\n\
                 Connection: Upgrade\r\n\
                 Sec-WebSocket-Accept: {}\r\n\r\n",
                base64_encode(&accept_key)  // 実際の実装では proper base64 encoding
            );
            
            self.stream.write_all(response.as_bytes())?;
            self.connected = true;
            info!("WebSocket 接続が確立されました");
        }
        
        Ok(())
    }
}

/// 簡易Base64エンコード（実際の使用では base64 クレートを使用）
fn base64_encode(input: &str) -> String {
    // 簡易実装：実際の Base64 エンコードではない
    format!("{}==", input.chars().take(20).collect::<String>())
}

/// ミドルウェア システム
trait Middleware: Send + Sync {
    fn before_request(&self, request: &mut HttpRequest) -> Result<Option<HttpResponse>>;
    fn after_request(&self, request: &HttpRequest, response: &mut HttpResponse) -> Result<()>;
}

/// ロギングミドルウェア
struct LoggingMiddleware;

impl Middleware for LoggingMiddleware {
    fn before_request(&self, request: &mut HttpRequest) -> Result<Option<HttpResponse>> {
        let start_time = Instant::now();
        // リクエスト開始時刻をヘッダーに記録（実際の実装では別の方法を使用）
        request.headers.insert("x-start-time".to_string(), 
                             format!("{:?}", start_time));
        Ok(None)  // レスポンスを返さない（処理続行）
    }
    
    fn after_request(&self, request: &HttpRequest, response: &mut HttpResponse) -> Result<()> {
        if let Some(start_str) = request.headers.get("x-start-time") {
            // 処理時間を計算してログ出力
            info!("Request processed: {} {} - {} (response time: calculated)", 
                request.method, request.path, response.status_code);
        }
        
        // レスポンスヘッダーにサーバー情報を追加
        response.headers.insert("Server".to_string(), "Rust-Web-Server/1.0".to_string());
        Ok(())
    }
}

/// CORS ミドルウェア
struct CorsMiddleware;

impl Middleware for CorsMiddleware {
    fn before_request(&self, _request: &mut HttpRequest) -> Result<Option<HttpResponse>> {
        Ok(None)
    }
    
    fn after_request(&self, request: &HttpRequest, response: &mut HttpResponse) -> Result<()> {
        // CORS ヘッダーを追加
        response.headers.insert("Access-Control-Allow-Origin".to_string(), "*".to_string());
        response.headers.insert("Access-Control-Allow-Methods".to_string(), 
                              "GET, POST, PUT, DELETE, OPTIONS".to_string());
        response.headers.insert("Access-Control-Allow-Headers".to_string(), 
                              "Content-Type, Authorization".to_string());
        
        // OPTIONS リクエストの場合は 200 を返す
        if request.method == "OPTIONS" {
            response.status_code = 200;
            response.status_text = "OK".to_string();
        }
        
        Ok(())
    }
}
```

## 重要なRustの概念のより深い理解

### 1. RwLock（読み書きロック）

```rust
let cache = Arc::new(RwLock::new(HashMap::new()));

// 複数のスレッドで同時に読み取り可能
let data = cache.read().unwrap();

// 書き込み時は排他的
let mut data = cache.write().unwrap();
data.insert("key".to_string(), "value".to_string());
```

**RwLock の利点**:
- **並行読み取り**: 複数スレッドが同時に読み取り可能
- **排他書き込み**: 書き込み時は完全に排他的
- **パフォーマンス**: 読み取りが多い場合に Mutex より高速

### 2. トレイトオブジェクト

```rust
trait Middleware: Send + Sync {
    fn before_request(&self, request: &mut HttpRequest) -> Result<Option<HttpResponse>>;
}

// 異なる実装を統一的に扱う
let middlewares: Vec<Box<dyn Middleware>> = vec![
    Box::new(LoggingMiddleware),
    Box::new(CorsMiddleware),
];
```

### 3. 所有権の移動とクローン

```rust
// 所有権の移動
let handle = thread::spawn(move || {
    // クロージャ内でconfigを使用
    // moveキーワードで所有権を移動
});

// Arc::clone は安価（参照カウントのみインクリメント）
let stats_clone = Arc::clone(&stats);  // データ自体はコピーされない
```

## 演習問題

### 初級

1. **ログ機能の拡張**: アクセスログを日付別のファイルに分けて保存
2. **設定可能なレスポンス**: 設定ファイルでカスタムレスポンスを定義

### 中級

1. **セッション管理**: クッキーベースの簡単なセッション機能
2. **テンプレートエンジン**: HTMLテンプレートの動的レンダリング

### 上級

1. **HTTP/2 サポート**: HTTP/2 プロトコルに対応
2. **リバースプロキシ**: 他のサーバーへのリクエスト転送機能

### 演習問題のヒント

#### セッション管理

```rust
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone)]
struct Session {
    id: String,
    data: HashMap<String, String>,
    created_at: Instant,
    last_accessed: Instant,
}

struct SessionManager {
    sessions: Arc<RwLock<HashMap<String, Session>>>,
}

impl SessionManager {
    fn create_session(&self) -> String {
        let session_id = Uuid::new_v4().to_string();
        let session = Session {
            id: session_id.clone(),
            data: HashMap::new(),
            created_at: Instant::now(),
            last_accessed: Instant::now(),
        };
        
        self.sessions.write().unwrap().insert(session_id.clone(), session);
        session_id
    }
    
    fn get_session(&self, session_id: &str) -> Option<Session> {
        let mut sessions = self.sessions.write().unwrap();
        if let Some(session) = sessions.get_mut(session_id) {
            session.last_accessed = Instant::now();
            Some(session.clone())
        } else {
            None
        }
    }
}
```

#### テンプレートエンジン（簡易版）

```rust
struct TemplateEngine {
    templates: Arc<RwLock<HashMap<String, String>>>,
}

impl TemplateEngine {
    fn render(&self, template_name: &str, data: &HashMap<String, String>) -> Result<String> {
        let templates = self.templates.read().unwrap();
        if let Some(template) = templates.get(template_name) {
            let mut result = template.clone();
            
            // {{variable}} を置換
            for (key, value) in data {
                let placeholder = format!("{{{{{}}}}}", key);
                result = result.replace(&placeholder, value);
            }
            
            Ok(result)
        } else {
            Err(anyhow::anyhow!("テンプレートが見つかりません: {}", template_name))
        }
    }
}
```

## まとめ

この章では、マルチスレッドWebサーバーを通じて、以下のRustの重要な概念を学習しました：

### 技術的な学習内容

- ✅ **並行性とスレッド**: 安全なマルチスレッドプログラミング
- ✅ **Arc と Mutex**: スレッド間の安全なデータ共有
- ✅ **RwLock**: 読み書き分離による高性能な共有状態
- ✅ **チャンネル**: スレッド間通信の実践
- ✅ **所有権の応用**: 複雑なライフタイム関係の管理
- ✅ **トレイトオブジェクト**: 動的ディスパッチの活用
- ✅ **エラーハンドリング**: 実用的なWebアプリケーションでの処理

### Rustの並行性の利点

1. **コンパイル時安全性**: データ競合をコンパイル時に防ぐ
2. **ゼロコスト抽象化**: 抽象化によるパフォーマンスのペナルティなし
3. **明確な所有権**: メモリリークや二重解放の回避
4. **型安全性**: Send/Sync トレイトによるスレッド安全性の保証

### 次のステップ

次の章では、unsafe コードとパフォーマンス最適化を学習します：
- unsafe ブロックの適切な使用法
- メモリレイアウトの最適化
- SIMD や並列化による高速化
- プロファイリングとベンチマーク

---

**重要**: この章で学んだ並行性の概念は、Rustの最も強力な特徴の一つです。他の多くの言語では実行時エラーとなるデータ競合を、Rustはコンパイル時に防ぐことができます！