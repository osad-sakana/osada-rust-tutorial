# 第6章: ログ解析ツール

## 学習目標

この章を完了すると、以下のRustの概念を理解できるようになります：

- **正規表現（Regex）**: 強力なパターンマッチング
- **関数型プログラミング**: map、filter、reduce の実践的活用
- **イテレータの高度な使用法**: chaining、collect、fold の組み合わせ
- **並列処理**: Rayon クレートによる高速化
- **大きなファイルの効率的処理**: メモリ効率とパフォーマンス

## オブジェクト指向との比較

### ログ解析アプローチの違い

| Java/C# | Rust |
|---------|------|
| ```java<br>List<LogEntry> logs = new ArrayList<>();<br>try (BufferedReader reader = ...) {<br>    String line;<br>    while ((line = reader.readLine()) != null) {<br>        LogEntry entry = parseLogLine(line);<br>        if (entry.level.equals("ERROR")) {<br>            logs.add(entry);<br>        }<br>    }<br>}``` | ```rust<br>let error_logs: Vec<LogEntry> = BufReader::new(file)<br>    .lines()<br>    .filter_map(\|line\| line.ok())<br>    .filter_map(\|line\| parse_log_line(&line))<br>    .filter(\|entry\| entry.level == LogLevel::Error)<br>    .collect();``` |

### 正規表現の使用

| Java/C# | Rust |
|---------|------|
| ```java<br>Pattern pattern = Pattern.compile(regex);<br>Matcher matcher = pattern.matcher(text);<br>if (matcher.find()) {<br>    String group1 = matcher.group(1);<br>}``` | ```rust<br>let re = Regex::new(regex)?;<br>if let Some(captures) = re.captures(text) {<br>    let group1 = &captures[1];<br>}``` |

## プロジェクトのセットアップ

```bash
cargo new chapter06-log-analyzer
cd chapter06-log-analyzer
```

### Cargo.toml の設定

```toml
[package]
name = "chapter06-log-analyzer"
version = "0.1.0"
edition = "2021"

[dependencies]
# 正規表現
regex = "1.10"

# 日付・時刻処理
chrono = { version = "0.4", features = ["serde"] }

# シリアライゼーション
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# CLI
clap = { version = "4.0", features = ["derive"] }

# エラーハンドリング
anyhow = "1.0"
thiserror = "1.0"

# 並列処理
rayon = "1.7"

# 進捗表示
indicatif = "0.17"

# カラー出力
colored = "2.0"

# CSV出力
csv = "1.1"
```

## ステップ1: 基本的なログ解析

### src/main.rs

```rust
use anyhow::{Context, Result};
use chrono::{DateTime, NaiveDateTime, Utc};
use clap::{Parser, Subcommand};
use colored::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    let analyzer = LogAnalyzer::new()?;
    
    match cli.command {
        Commands::Analyze { file, output_format } => {
            analyzer.analyze_log_file(&file, output_format).await?;
        }
        Commands::Monitor { file, level, follow } => {
            analyzer.monitor_log_file(&file, level, follow).await?;
        }
        Commands::Search { file, pattern, context } => {
            analyzer.search_in_log(&file, &pattern, context).await?;
        }
        Commands::Stats { file } => {
            analyzer.generate_statistics(&file).await?;
        }
    }
    
    Ok(())
}

#[derive(Parser)]
#[command(name = "log-analyzer")]
#[command(about = "高性能なログ解析ツール")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// ログファイルを解析して統計を表示
    Analyze {
        /// ログファイルのパス
        file: String,
        /// 出力形式
        #[arg(short, long, value_enum, default_value = "console")]
        output_format: OutputFormat,
    },
    /// リアルタイムログ監視
    Monitor {
        /// ログファイルのパス
        file: String,
        /// フィルタリングするログレベル
        #[arg(short, long, value_enum)]
        level: Option<LogLevel>,
        /// ファイルを継続監視
        #[arg(short, long)]
        follow: bool,
    },
    /// ログ内容を検索
    Search {
        /// ログファイルのパス
        file: String,
        /// 検索パターン（正規表現）
        pattern: String,
        /// コンテキスト行数（前後何行を表示するか）
        #[arg(short = 'C', long, default_value = "2")]
        context: usize,
    },
    /// ログ統計を生成
    Stats {
        /// ログファイルのパス
        file: String,
    },
}

#[derive(clap::ValueEnum, Clone)]
enum OutputFormat {
    Console,
    Json,
    Csv,
}

/// ログレベルの定義
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, clap::ValueEnum)]
enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

impl std::str::FromStr for LogLevel {
    type Err = String;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "TRACE" => Ok(LogLevel::Trace),
            "DEBUG" => Ok(LogLevel::Debug),
            "INFO" => Ok(LogLevel::Info),
            "WARN" | "WARNING" => Ok(LogLevel::Warn),
            "ERROR" => Ok(LogLevel::Error),
            "FATAL" => Ok(LogLevel::Fatal),
            _ => Err(format!("不明なログレベル: {}", s)),
        }
    }
}

impl std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let colored_level = match self {
            LogLevel::Trace => "TRACE".bright_black(),
            LogLevel::Debug => "DEBUG".blue(),
            LogLevel::Info => "INFO".green(),
            LogLevel::Warn => "WARN".yellow(),
            LogLevel::Error => "ERROR".red(),
            LogLevel::Fatal => "FATAL".bright_red().bold(),
        };
        write!(f, "{}", colored_level)
    }
}

/// ログエントリの構造体
#[derive(Debug, Clone, Serialize, Deserialize)]
struct LogEntry {
    timestamp: DateTime<Utc>,
    level: LogLevel,
    message: String,
    source: Option<String>,      // ソースファイルやクラス名
    thread: Option<String>,      // スレッドID
    request_id: Option<String>,  // リクエストID（トレーシング用）
    raw_line: String,           // 元の行
}

/// ログ解析器のメイン構造体
struct LogAnalyzer {
    // 一般的なログフォーマットに対応する正規表現パターン
    patterns: Vec<(String, Regex)>,
}

impl LogAnalyzer {
    fn new() -> Result<Self> {
        let patterns = vec![
            // Apache/Nginx エラーログ形式
            (
                "apache".to_string(),
                Regex::new(r"^\[([^\]]+)\] \[([^\]]+)\] (.+)$")?
            ),
            // Java ログバック形式
            (
                "logback".to_string(), 
                Regex::new(r"^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}),\d+ \[([^\]]+)\] (\w+) +([^-]+) - (.+)$")?
            ),
            // Python ログ形式
            (
                "python".to_string(),
                Regex::new(r"^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}),\d+ - (\w+) - (.+)$")?
            ),
            // Rust env_logger 形式
            (
                "rust".to_string(),
                Regex::new(r"^\[(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z?) (\w+) ([^\]]+)\] (.+)$")?
            ),
            // 一般的なsyslog形式
            (
                "syslog".to_string(),
                Regex::new(r"^(\w+ +\d+ \d+:\d+:\d+) (\w+) ([^:]+): (.+)$")?
            ),
            // カスタム形式（タイムスタンプ + レベル + メッセージ）
            (
                "simple".to_string(),
                Regex::new(r"^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}) \[(\w+)\] (.+)$")?
            ),
        ];
        
        Ok(LogAnalyzer { patterns })
    }
    
    /// ログファイル全体を解析
    async fn analyze_log_file(&self, file_path: &str, format: OutputFormat) -> Result<()> {
        println!("📊 ログファイルを解析中: {}", file_path.bright_cyan());
        
        let file = File::open(file_path)
            .with_context(|| format!("ファイルを開けません: {}", file_path))?;
        
        let reader = BufReader::new(file);
        let mut total_lines = 0;
        let mut parsed_lines = 0;
        let mut log_entries = Vec::new();
        
        use indicatif::{ProgressBar, ProgressStyle};
        
        // 進捗バーの設定
        let pb = ProgressBar::new_spinner();
        pb.set_style(
            ProgressStyle::default_spinner()
                .template("{spinner:.green} {msg} [{elapsed_precise}] {pos} lines processed")?
        );
        
        for line in reader.lines() {
            let line = line?;
            total_lines += 1;
            
            if let Some(entry) = self.parse_log_line(&line) {
                log_entries.push(entry);
                parsed_lines += 1;
            }
            
            if total_lines % 1000 == 0 {
                pb.set_position(total_lines);
                pb.set_message("Processing...");
            }
        }
        
        pb.finish_with_message("完了!");
        
        println!("\n📈 解析結果:");
        println!("  総行数: {}", total_lines.to_string().bright_white());
        println!("  解析成功: {}", parsed_lines.to_string().bright_green());
        println!("  解析失敗: {}", (total_lines - parsed_lines).to_string().bright_red());
        
        let stats = self.generate_log_statistics(&log_entries)?;
        
        match format {
            OutputFormat::Console => self.print_statistics(&stats),
            OutputFormat::Json => {
                let json = serde_json::to_string_pretty(&stats)?;
                println!("\n{}", json);
            }
            OutputFormat::Csv => self.export_to_csv(&log_entries, "log_analysis.csv")?,
        }
        
        Ok(())
    }
    
    /// ログ行をパース
    fn parse_log_line(&self, line: &str) -> Option<LogEntry> {
        for (format_name, regex) in &self.patterns {
            if let Some(captures) = regex.captures(line) {
                return self.extract_log_entry(format_name, &captures, line);
            }
        }
        None
    }
    
    /// 正規表現のキャプチャからLogEntryを構築
    fn extract_log_entry(&self, format: &str, captures: &regex::Captures, raw_line: &str) -> Option<LogEntry> {
        match format {
            "logback" => {
                let timestamp_str = captures.get(1)?.as_str();
                let thread = Some(captures.get(2)?.as_str().to_string());
                let level_str = captures.get(3)?.as_str();
                let source = Some(captures.get(4)?.as_str().to_string());
                let message = captures.get(5)?.as_str().to_string();
                
                let timestamp = self.parse_timestamp(timestamp_str)?;
                let level = level_str.parse().ok()?;
                
                Some(LogEntry {
                    timestamp,
                    level,
                    message,
                    source,
                    thread,
                    request_id: None,
                    raw_line: raw_line.to_string(),
                })
            }
            "rust" => {
                let timestamp_str = captures.get(1)?.as_str();
                let level_str = captures.get(2)?.as_str();
                let source = Some(captures.get(3)?.as_str().to_string());
                let message = captures.get(4)?.as_str().to_string();
                
                let timestamp = self.parse_timestamp(timestamp_str)?;
                let level = level_str.parse().ok()?;
                
                Some(LogEntry {
                    timestamp,
                    level,
                    message,
                    source,
                    thread: None,
                    request_id: None,
                    raw_line: raw_line.to_string(),
                })
            }
            "simple" => {
                let timestamp_str = captures.get(1)?.as_str();
                let level_str = captures.get(2)?.as_str();
                let message = captures.get(3)?.as_str().to_string();
                
                let timestamp = self.parse_timestamp(timestamp_str)?;
                let level = level_str.parse().ok()?;
                
                Some(LogEntry {
                    timestamp,
                    level,
                    message,
                    source: None,
                    thread: None,
                    request_id: None,
                    raw_line: raw_line.to_string(),
                })
            }
            _ => None,
        }
    }
    
    /// タイムスタンプをパース
    fn parse_timestamp(&self, timestamp_str: &str) -> Option<DateTime<Utc>> {
        // 複数の時刻フォーマットを試行
        let formats = [
            "%Y-%m-%d %H:%M:%S",           // 2023-12-25 10:30:45
            "%Y-%m-%dT%H:%M:%SZ",          // 2023-12-25T10:30:45Z
            "%Y-%m-%dT%H:%M:%S%.3fZ",      // 2023-12-25T10:30:45.123Z
            "%Y-%m-%d %H:%M:%S%.3f",       // 2023-12-25 10:30:45.123
        ];
        
        for format in &formats {
            if let Ok(naive_dt) = NaiveDateTime::parse_from_str(timestamp_str, format) {
                return Some(DateTime::from_utc(naive_dt, Utc));
            }
        }
        
        None
    }
    
    /// ログ統計を生成
    fn generate_log_statistics(&self, entries: &[LogEntry]) -> Result<LogStatistics> {
        use rayon::prelude::*;
        
        if entries.is_empty() {
            return Ok(LogStatistics::default());
        }
        
        // 並列処理で統計を計算
        let total_entries = entries.len();
        
        // ログレベル別カウント
        let level_counts = entries
            .par_iter()
            .fold(
                || HashMap::new(),
                |mut acc, entry| {
                    *acc.entry(entry.level.clone()).or_insert(0) += 1;
                    acc
                },
            )
            .reduce(
                || HashMap::new(),
                |mut acc, map| {
                    for (k, v) in map {
                        *acc.entry(k).or_insert(0) += v;
                    }
                    acc
                },
            );
        
        // 時間範囲
        let start_time = entries.iter().map(|e| e.timestamp).min().unwrap();
        let end_time = entries.iter().map(|e| e.timestamp).max().unwrap();
        
        // ソース別カウント
        let source_counts = entries
            .par_iter()
            .filter_map(|e| e.source.as_ref())
            .fold(
                || HashMap::new(),
                |mut acc, source| {
                    *acc.entry(source.clone()).or_insert(0) += 1;
                    acc
                },
            )
            .reduce(
                || HashMap::new(),
                |mut acc, map| {
                    for (k, v) in map {
                        *acc.entry(k).or_insert(0) += v;
                    }
                    acc
                },
            );
        
        // 時間別分布（1時間ごと）
        let hourly_distribution = entries
            .par_iter()
            .map(|e| e.timestamp.format("%Y-%m-%d %H:00:00").to_string())
            .fold(
                || HashMap::new(),
                |mut acc, hour| {
                    *acc.entry(hour).or_insert(0) += 1;
                    acc
                },
            )
            .reduce(
                || HashMap::new(),
                |mut acc, map| {
                    for (k, v) in map {
                        *acc.entry(k).or_insert(0) += v;
                    }
                    acc
                },
            );
        
        Ok(LogStatistics {
            total_entries,
            level_counts,
            source_counts,
            hourly_distribution,
            start_time,
            end_time,
            duration_hours: (end_time - start_time).num_hours() as f64 + 
                           (end_time - start_time).num_minutes() as f64 / 60.0,
        })
    }
    
    /// 統計情報の表示
    fn print_statistics(&self, stats: &LogStatistics) {
        println!("\n📊 {} 統計情報 {}", "=".repeat(20).bright_blue(), "=".repeat(20).bright_blue());
        
        println!("\n🕒 期間情報:");
        println!("  開始時刻: {}", stats.start_time.format("%Y-%m-%d %H:%M:%S UTC").to_string().bright_cyan());
        println!("  終了時刻: {}", stats.end_time.format("%Y-%m-%d %H:%M:%S UTC").to_string().bright_cyan());
        println!("  期間: {:.1} 時間", stats.duration_hours.to_string().bright_cyan());
        
        println!("\n📈 ログレベル別統計:");
        let mut level_pairs: Vec<_> = stats.level_counts.iter().collect();
        level_pairs.sort_by(|a, b| b.1.cmp(a.1)); // カウント降順でソート
        
        for (level, count) in level_pairs {
            let percentage = (*count as f64 / stats.total_entries as f64) * 100.0;
            println!("  {}: {} ({:.1}%)", 
                level, 
                count.to_string().bright_white(), 
                percentage.to_string().bright_yellow()
            );
        }
        
        if !stats.source_counts.is_empty() {
            println!("\n🎯 ソース別統計 (Top 10):");
            let mut source_pairs: Vec<_> = stats.source_counts.iter().collect();
            source_pairs.sort_by(|a, b| b.1.cmp(a.1));
            
            for (source, count) in source_pairs.iter().take(10) {
                let percentage = (**count as f64 / stats.total_entries as f64) * 100.0;
                println!("  {}: {} ({:.1}%)", 
                    source.bright_green(), 
                    count.to_string().bright_white(),
                    percentage.to_string().bright_yellow()
                );
            }
        }
        
        println!("\n⏰ 時間別分布 (Top 10):");
        let mut hourly_pairs: Vec<_> = stats.hourly_distribution.iter().collect();
        hourly_pairs.sort_by(|a, b| b.1.cmp(a.1));
        
        for (hour, count) in hourly_pairs.iter().take(10) {
            println!("  {}: {}", 
                hour.bright_magenta(), 
                count.to_string().bright_white()
            );
        }
    }
    
    /// CSV エクスポート
    fn export_to_csv(&self, entries: &[LogEntry], filename: &str) -> Result<()> {
        use csv::Writer;
        
        let mut writer = Writer::from_path(filename)?;
        
        for entry in entries {
            writer.serialize((
                entry.timestamp.to_rfc3339(),
                format!("{:?}", entry.level),
                &entry.message,
                entry.source.as_deref().unwrap_or(""),
                entry.thread.as_deref().unwrap_or(""),
                entry.request_id.as_deref().unwrap_or(""),
            ))?;
        }
        
        writer.flush()?;
        println!("📁 CSVファイルにエクスポートしました: {}", filename.bright_green());
        
        Ok(())
    }
    
    /// ログ監視（基本版）
    async fn monitor_log_file(&self, file_path: &str, level_filter: Option<LogLevel>, _follow: bool) -> Result<()> {
        println!("👁️  ログ監視を開始: {}", file_path.bright_cyan());
        
        if let Some(level) = &level_filter {
            println!("🔍 フィルタ: {} レベル以上", level);
        }
        
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        
        for line in reader.lines() {
            let line = line?;
            
            if let Some(entry) = self.parse_log_line(&line) {
                if let Some(filter_level) = &level_filter {
                    if entry.level != *filter_level {
                        continue;
                    }
                }
                
                println!("{} [{}] {} - {}", 
                    entry.timestamp.format("%H:%M:%S").to_string().bright_black(),
                    entry.level,
                    entry.source.as_deref().unwrap_or("unknown").bright_blue(),
                    entry.message
                );
            }
        }
        
        Ok(())
    }
    
    /// ログ内検索
    async fn search_in_log(&self, file_path: &str, pattern: &str, context: usize) -> Result<()> {
        println!("🔍 パターン検索: {} in {}", pattern.bright_yellow(), file_path.bright_cyan());
        
        let search_regex = Regex::new(pattern)
            .with_context(|| format!("無効な正規表現: {}", pattern))?;
        
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        let lines: Vec<String> = reader.lines().collect::<Result<Vec<_>, _>>()?;
        
        let mut matches = Vec::new();
        
        for (line_num, line) in lines.iter().enumerate() {
            if search_regex.is_match(line) {
                matches.push(line_num);
            }
        }
        
        println!("📋 {} 件のマッチが見つかりました\n", matches.len().to_string().bright_green());
        
        for &match_line in &matches {
            let start = if match_line >= context { match_line - context } else { 0 };
            let end = (match_line + context + 1).min(lines.len());
            
            println!("{}:", format!("--- Match at line {} ---", match_line + 1).bright_blue());
            
            for i in start..end {
                let prefix = if i == match_line {
                    ">>".bright_red()
                } else {
                    "  ".normal()
                };
                
                let line_content = if i == match_line {
                    // ハイライト表示
                    search_regex.replace_all(&lines[i], |caps: &regex::Captures| {
                        format!("{}", caps[0].on_yellow().black())
                    }).to_string()
                } else {
                    lines[i].clone()
                };
                
                println!("{} {:4}: {}", prefix, i + 1, line_content);
            }
            println!();
        }
        
        Ok(())
    }
    
    /// 統計生成
    async fn generate_statistics(&self, file_path: &str) -> Result<()> {
        println!("📊 詳細統計を生成中: {}", file_path.bright_cyan());
        
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        
        let entries: Vec<LogEntry> = reader
            .lines()
            .filter_map(|line| line.ok())
            .filter_map(|line| self.parse_log_line(&line))
            .collect();
        
        let stats = self.generate_log_statistics(&entries)?;
        self.print_statistics(&stats);
        
        // 追加の高度な統計
        println!("\n🔬 {} 高度な分析 {}", "=".repeat(20).bright_purple(), "=".repeat(20).bright_purple());
        
        self.analyze_error_patterns(&entries)?;
        self.analyze_performance_indicators(&entries)?;
        
        Ok(())
    }
    
    /// エラーパターンの分析
    fn analyze_error_patterns(&self, entries: &[LogEntry]) -> Result<()> {
        let error_entries: Vec<_> = entries
            .iter()
            .filter(|e| matches!(e.level, LogLevel::Error | LogLevel::Fatal))
            .collect();
        
        if error_entries.is_empty() {
            println!("✅ エラーは見つかりませんでした");
            return Ok(());
        }
        
        println!("\n🚨 エラー分析:");
        println!("  エラー総数: {}", error_entries.len().to_string().bright_red());
        
        // よくあるエラーパターンを検出
        let error_patterns = vec![
            ("Connection", r"(?i)connection|connect"),
            ("Timeout", r"(?i)timeout|timed out"),
            ("Permission", r"(?i)permission|access denied"),
            ("Not Found", r"(?i)not found|404"),
            ("Memory", r"(?i)memory|oom|out of memory"),
            ("Database", r"(?i)database|sql|db"),
        ];
        
        for (pattern_name, pattern_regex) in error_patterns {
            let regex = Regex::new(pattern_regex)?;
            let count = error_entries
                .iter()
                .filter(|e| regex.is_match(&e.message))
                .count();
            
            if count > 0 {
                println!("  {}: {} 件", pattern_name.bright_yellow(), count.to_string().bright_red());
            }
        }
        
        Ok(())
    }
    
    /// パフォーマンス指標の分析
    fn analyze_performance_indicators(&self, entries: &[LogEntry]) -> Result<()> {
        // レスポンス時間のパターンを検索
        let response_time_regex = Regex::new(r"(\d+(?:\.\d+)?)\s*(ms|sec|seconds?)")?;
        
        let mut response_times = Vec::new();
        
        for entry in entries {
            if let Some(captures) = response_time_regex.captures(&entry.message) {
                if let Ok(time) = captures[1].parse::<f64>() {
                    let time_ms = match &captures[2] {
                        "ms" => time,
                        "sec" | "second" | "seconds" => time * 1000.0,
                        _ => time,
                    };
                    response_times.push(time_ms);
                }
            }
        }
        
        if !response_times.is_empty() {
            response_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
            
            let len = response_times.len();
            let avg = response_times.iter().sum::<f64>() / len as f64;
            let median = response_times[len / 2];
            let p95 = response_times[(len as f64 * 0.95) as usize];
            let max = response_times[len - 1];
            
            println!("\n⚡ レスポンス時間分析 ({} サンプル):", len.to_string().bright_cyan());
            println!("  平均: {:.2} ms", avg.to_string().bright_white());
            println!("  中央値: {:.2} ms", median.to_string().bright_white());
            println!("  95パーセンタイル: {:.2} ms", p95.to_string().bright_yellow());
            println!("  最大: {:.2} ms", max.to_string().bright_red());
        }
        
        Ok(())
    }
}

/// ログ統計の構造体
#[derive(Debug, Serialize, Deserialize)]
struct LogStatistics {
    total_entries: usize,
    level_counts: HashMap<LogLevel, usize>,
    source_counts: HashMap<String, usize>,
    hourly_distribution: HashMap<String, usize>,
    start_time: DateTime<Utc>,
    end_time: DateTime<Utc>,
    duration_hours: f64,
}

impl Default for LogStatistics {
    fn default() -> Self {
        LogStatistics {
            total_entries: 0,
            level_counts: HashMap::new(),
            source_counts: HashMap::new(),
            hourly_distribution: HashMap::new(),
            start_time: Utc::now(),
            end_time: Utc::now(),
            duration_hours: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_log_parsing() -> Result<()> {
        let analyzer = LogAnalyzer::new()?;
        
        // テスト用のログ行
        let test_lines = vec![
            "2023-12-25 10:30:45 [INFO] Application started successfully",
            "2023-12-25T10:30:45Z DEBUG test_module Starting background task",
            "2023-12-25 10:30:46,123 [main] ERROR com.example.Service - Database connection failed",
        ];
        
        let mut parsed_count = 0;
        for line in test_lines {
            if let Some(entry) = analyzer.parse_log_line(line) {
                parsed_count += 1;
                assert!(!entry.message.is_empty());
            }
        }
        
        assert!(parsed_count > 0, "少なくとも1行はパースできるはず");
        Ok(())
    }

    #[tokio::test]
    async fn test_log_file_analysis() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        writeln!(temp_file, "2023-12-25 10:30:45 [INFO] Test message 1")?;
        writeln!(temp_file, "2023-12-25 10:30:46 [ERROR] Test error message")?;
        writeln!(temp_file, "2023-12-25 10:30:47 [INFO] Test message 2")?;
        temp_file.flush()?;

        let analyzer = LogAnalyzer::new()?;
        
        // ファイル解析をテスト
        let result = analyzer.analyze_log_file(
            temp_file.path().to_str().unwrap(),
            OutputFormat::Console
        ).await;
        
        assert!(result.is_ok());
        Ok(())
    }
}
```

### テスト用ログファイルの作成

```bash
# テスト用のログファイルを作成
cat << 'EOF' > sample.log
2023-12-25 10:30:45 [INFO] Application starting up
2023-12-25 10:30:46 [DEBUG] Loading configuration from config.yaml
2023-12-25 10:30:47 [INFO] Database connection established
2023-12-25 10:30:48 [WARN] Deprecated API endpoint accessed: /api/v1/users
2023-12-25 10:30:49 [ERROR] Failed to process request: Connection timeout after 30 seconds
2023-12-25 10:30:50 [INFO] Retrying failed operation
2023-12-25 10:30:51 [INFO] Request processed successfully in 150ms
2023-12-25 10:30:52 [FATAL] Critical system error: Out of memory
2023-12-25 10:30:53 [INFO] System recovery initiated
2023-12-25 10:30:54 [INFO] Application ready to serve requests
EOF
```

### 使用例と動作確認

```bash
# ログファイル全体を解析
cargo run analyze sample.log

# エラーレベルのみ監視
cargo run monitor sample.log --level error

# パターン検索
cargo run search sample.log "timeout|error" --context 2

# 詳細統計
cargo run stats sample.log

# JSON形式で出力
cargo run analyze sample.log --output-format json
```

## Rustの重要概念の解説

### 1. 正規表現の効果的な使用

```rust
let patterns = vec![
    // コンパイル時に正規表現をキャッシュ
    ("logback".to_string(), 
     Regex::new(r"^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}),\d+ \[([^\]]+)\] (\w+) +([^-]+) - (.+)$")?),
];

// キャプチャグループから値を抽出
if let Some(captures) = regex.captures(line) {
    let timestamp = captures.get(1)?.as_str();
    let level = captures.get(3)?.as_str();
    // ...
}
```

### 2. Rayon による並列処理

```rust
use rayon::prelude::*;

// 並列fold → reduce パターン
let level_counts = entries
    .par_iter()                    // 並列イテレータに変換
    .fold(                         // 各スレッドでローカル集計
        || HashMap::new(),
        |mut acc, entry| {
            *acc.entry(entry.level.clone()).or_insert(0) += 1;
            acc
        },
    )
    .reduce(                       // スレッド間で結果をマージ
        || HashMap::new(),
        |mut acc, map| {
            for (k, v) in map {
                *acc.entry(k).or_insert(0) += v;
            }
            acc
        },
    );
```

### 3. 関数型プログラミングのチェーン

```rust
let error_logs: Vec<LogEntry> = BufReader::new(file)
    .lines()                                    // Iterator<Item = io::Result<String>>
    .filter_map(|line| line.ok())              // エラー行を除外
    .filter_map(|line| parse_log_line(&line))  // パース失敗を除外  
    .filter(|entry| entry.level == LogLevel::Error)  // エラーのみフィルタ
    .collect();                                // Vec<LogEntry> に収集
```

### 4. エラーハンドリングの応用

```rust
use anyhow::{Context, Result};

let file = File::open(file_path)
    .with_context(|| format!("ファイルを開けません: {}", file_path))?;
    //  ^^^^^^^^^^^
    //  エラーに追加のコンテキスト情報を付与
```

## ステップ2: リアルタイム監視機能の追加

### 追加機能のコード（src/main.rs に追加）

```rust
use notify::{Watcher, RecursiveMode, watcher};
use std::sync::mpsc::channel;
use std::time::Duration as StdDuration;
use tokio::time::{sleep, Duration};

impl LogAnalyzer {
    /// リアルタイムログ監視（ファイル変更検知付き）
    async fn real_time_monitor(&self, file_path: &str, level_filter: Option<LogLevel>) -> Result<()> {
        println!("🔄 リアルタイム監視開始: {}", file_path.bright_cyan());
        
        // ファイル変更検知の設定
        let (tx, rx) = channel();
        let mut watcher = watcher(tx, StdDuration::from_secs(1))?;
        watcher.watch(file_path, RecursiveMode::NonRecursive)?;
        
        let mut last_position = 0usize;
        
        loop {
            // ファイル変更をチェック
            if let Ok(event) = rx.try_recv() {
                println!("📝 ファイル変更を検知: {:?}", event);
                
                // 新しい行を読み取り
                let new_lines = self.read_new_lines(file_path, &mut last_position)?;
                
                for line in new_lines {
                    if let Some(entry) = self.parse_log_line(&line) {
                        if let Some(filter_level) = &level_filter {
                            if entry.level != *filter_level {
                                continue;
                            }
                        }
                        
                        // リアルタイム表示
                        println!("{} {} [{}] {} - {}", 
                            "🔴".bright_red(),
                            entry.timestamp.format("%H:%M:%S").to_string().bright_black(),
                            entry.level,
                            entry.source.as_deref().unwrap_or("unknown").bright_blue(),
                            entry.message
                        );
                    }
                }
            }
            
            // 100ms 待機
            sleep(Duration::from_millis(100)).await;
        }
    }
    
    /// 新しい行のみ読み取り
    fn read_new_lines(&self, file_path: &str, last_position: &mut usize) -> Result<Vec<String>> {
        use std::io::{Seek, SeekFrom};
        
        let mut file = File::open(file_path)?;
        file.seek(SeekFrom::Start(*last_position as u64))?;
        
        let mut reader = BufReader::new(file);
        let mut new_lines = Vec::new();
        let mut current_position = *last_position;
        
        for line in reader.lines() {
            let line = line?;
            current_position += line.len() + 1; // +1 for newline
            new_lines.push(line);
        }
        
        *last_position = current_position;
        Ok(new_lines)
    }
    
    /// ログアラート機能
    async fn setup_alerts(&self, file_path: &str) -> Result<()> {
        println!("🚨 アラート監視開始: {}", file_path.bright_cyan());
        
        // アラート条件
        let alert_patterns = vec![
            ("Critical Error", Regex::new(r"(?i)fatal|critical|panic")?),
            ("High Response Time", Regex::new(r"(\d+)ms.*timeout|timeout.*(\d+)ms")?),
            ("Database Error", Regex::new(r"(?i)database.*error|connection.*failed")?),
            ("Memory Warning", Regex::new(r"(?i)memory|oom|out of memory")?),
        ];
        
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        
        for line in reader.lines() {
            let line = line?;
            
            if let Some(entry) = self.parse_log_line(&line) {
                for (alert_name, pattern) in &alert_patterns {
                    if pattern.is_match(&entry.message) {
                        self.send_alert(alert_name, &entry).await?;
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// アラート送信
    async fn send_alert(&self, alert_type: &str, entry: &LogEntry) -> Result<()> {
        println!("\n🚨 {} ALERT {} 🚨", "=".repeat(10).bright_red(), "=".repeat(10).bright_red());
        println!("種類: {}", alert_type.bright_red());
        println!("時刻: {}", entry.timestamp.format("%Y-%m-%d %H:%M:%S UTC"));
        println!("レベル: {}", entry.level);
        if let Some(source) = &entry.source {
            println!("ソース: {}", source.bright_blue());
        }
        println!("メッセージ: {}", entry.message);
        println!("{}", "=".repeat(50).bright_red());
        
        Ok(())
    }
}
```

### Cargo.toml に追加の依存関係

```toml
[dependencies]
# 既存の依存関係に加えて
notify = "6.0"
tempfile = "3.0"
```

## 演習問題

### 初級

1. **ログレベル統計**: 各ログレベルの時間別分布をグラフで可視化
2. **キーワード抽出**: ログメッセージから頻出キーワードを抽出

### 中級

1. **異常検知**: 統計的手法でログの異常パターンを検出
2. **ダッシュボード**: Web UIでリアルタイム監視ダッシュボードを作成

### 上級

1. **機械学習**: ログパターンから障害予兆を検知するML機能
2. **分散ログ処理**: 複数サーバーのログを集約して分析

### 演習問題のヒント

#### 時系列グラフ作成

```rust
// plotters クレートを使用
use plotters::prelude::*;

fn create_time_series_chart(hourly_data: &HashMap<String, usize>) -> Result<()> {
    let root = BitMapBackend::new("log_chart.png", (800, 600)).into_drawing_area();
    root.fill(&WHITE)?;
    
    let mut chart = ChartBuilder::on(&root)
        .caption("Log Activity Over Time", ("Arial", 50))
        .build_cartesian_2d(0..24, 0..100)?;
    
    // データをプロット
    // ...
    
    Ok(())
}
```

#### 異常検知アルゴリズム

```rust
fn detect_anomalies(values: &[f64]) -> Vec<bool> {
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let variance = values.iter()
        .map(|x| (x - mean).powi(2))
        .sum::<f64>() / values.len() as f64;
    let std_dev = variance.sqrt();
    
    values.iter()
        .map(|&value| (value - mean).abs() > 2.0 * std_dev) // 2σ を超える値を異常とする
        .collect()
}
```

## まとめ

この章では、ログ解析ツールを通じて、以下のRustの重要な概念を学習しました：

### 技術的な学習内容

- ✅ **正規表現**: 複雑なパターンマッチングの実装
- ✅ **関数型プログラミング**: map、filter、reduce の実践的活用
- ✅ **並列処理**: Rayonによる高速データ処理
- ✅ **イテレータチェーン**: 効率的なデータ変換パイプライン
- ✅ **ファイル操作**: 大きなファイルの効率的処理
- ✅ **エラーハンドリング**: contextによる詳細なエラー情報
- ✅ **時刻処理**: chrono クレートの実践的活用

### パフォーマンスの最適化

1. **並列処理**: Rayonによる自動並列化
2. **遅延評価**: イテレータの効率的な処理
3. **メモリ効率**: ストリーミング処理による省メモリ
4. **正規表現キャッシュ**: コンパイル済み正規表現の再利用

### 次のステップ

次の章では、マルチスレッドWebサーバーを実装します：
- 並行性とスレッド安全性
- ライフタイムの詳細な理解
- Arc と Mutex による安全な共有状態
- 実用的なWebサーバーの構築

---

**重要**: この章で学んだ技法は、大量データの処理や分析が必要なあらゆる場面で応用できます。正規表現と関数型プログラミングの組み合わせは、Rustの強力な特徴の一つです！