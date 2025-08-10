# 第2章: ファイル整理ツール

## 学習目標

この章を完了すると、以下のRustの概念を理解できるようになります：

- **Option型**: null安全性を提供するRustの仕組み
- **Result型の実践的な使用**: 複数のエラータイプの処理
- **ファイルシステム操作**: std::fsモジュールの使用
- **パスの操作**: std::pathモジュールの活用
- **エラーチェーンとエラープロパゲーション**: `?`演算子の活用

## オブジェクト指向との比較

### Null安全性の違い

| Java/C# | Rust |
|---------|------|
| ```java<br>String getName() {<br>    return name; // nullかもしれない<br>}<br><br>if (getName() != null) {<br>    // null チェックが必要<br>}``` | ```rust<br>fn get_name() -> Option<String> {<br>    Some(name) // or None<br>}<br><br>match get_name() {<br>    Some(name) => { /* 安全に使用 */ }<br>    None => { /* None の場合の処理 */ }<br>}``` |

### ファイル操作のエラー処理

| Java/C# | Rust |
|---------|------|
| ```java<br>try {<br>    Files.move(source, target);<br>} catch (IOException e) {<br>    // 例外処理<br>}``` | ```rust<br>match std::fs::rename(source, target) {<br>    Ok(()) => { /* 成功 */ }<br>    Err(e) => { /* エラー処理 */ }<br>}``` |

## プロジェクトのセットアップ

```bash
cargo new chapter02-file-organizer
cd chapter02-file-organizer
```

## ステップ1: 基本的なファイル整理ツール

### src/main.rs

```rust
use std::collections::HashMap;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    println!("=== ファイル整理ツール ===");
    
    // コマンドライン引数を取得
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 2 {
        eprintln!("使い方: {} <整理したいディレクトリのパス>", args[0]);
        eprintln!("例: {} ./Downloads");
        std::process::exit(1);
    }
    
    let target_dir = &args[1];
    
    // ディレクトリの存在確認
    let dir_path = Path::new(target_dir);
    if !dir_path.exists() {
        eprintln!("エラー: ディレクトリ '{}' が存在しません", target_dir);
        std::process::exit(1);
    }
    
    if !dir_path.is_dir() {
        eprintln!("エラー: '{}' はディレクトリではありません", target_dir);
        std::process::exit(1);
    }
    
    println!("ディレクトリ '{}' を整理しています...", target_dir);
    
    // ファイル整理を実行
    match organize_files(dir_path) {
        Ok(stats) => {
            println!("\n=== 整理完了 ===");
            print_organization_stats(&stats);
        }
        Err(e) => {
            eprintln!("整理中にエラーが発生しました: {}", e);
            std::process::exit(1);
        }
    }
}

/// ファイル整理の統計情報
#[derive(Debug, Default)]
struct OrganizationStats {
    files_moved: u32,
    directories_created: u32,
    files_skipped: u32,
    errors: u32,
}

/// ファイルの拡張子に基づいてカテゴリを決定
fn categorize_by_extension(extension: &str) -> &'static str {
    match extension.to_lowercase().as_str() {
        // 画像ファイル
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "svg" | "webp" => "画像",
        
        // ドキュメント
        "pdf" | "doc" | "docx" | "txt" | "rtf" | "odt" => "ドキュメント",
        
        // スプレッドシート
        "xls" | "xlsx" | "csv" | "ods" => "スプレッドシート",
        
        // プレゼンテーション
        "ppt" | "pptx" | "odp" => "プレゼンテーション",
        
        // 音声ファイル
        "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" => "音声",
        
        // 動画ファイル
        "mp4" | "avi" | "mkv" | "mov" | "wmv" | "flv" | "webm" => "動画",
        
        // アーカイブ
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" => "アーカイブ",
        
        // プログラムファイル
        "exe" | "msi" | "dmg" | "pkg" | "deb" | "rpm" => "プログラム",
        
        // その他
        _ => "その他",
    }
}

/// ファイル整理のメイン処理
fn organize_files(dir_path: &Path) -> Result<OrganizationStats, Box<dyn std::error::Error>> {
    let mut stats = OrganizationStats::default();
    
    // ディレクトリ内のエントリを読み取り
    let entries = fs::read_dir(dir_path)?;
    
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        
        // ディレクトリはスキップ（再帰処理は後の課題で実装）
        if path.is_dir() {
            continue;
        }
        
        // ファイル名と拡張子を取得
        let file_name = match path.file_name() {
            Some(name) => name,
            None => {
                stats.files_skipped += 1;
                continue;
            }
        };
        
        let extension = match path.extension() {
            Some(ext) => ext,
            None => {
                // 拡張子がないファイルは "その他" として扱う
                OsStr::new("unknown")
            }
        };
        
        let extension_str = extension.to_string_lossy();
        let category = categorize_by_extension(&extension_str);
        
        // カテゴリディレクトリを作成
        let category_dir = dir_path.join(category);
        if !category_dir.exists() {
            match fs::create_dir(&category_dir) {
                Ok(()) => {
                    println!("ディレクトリ '{}' を作成しました", category);
                    stats.directories_created += 1;
                }
                Err(e) => {
                    eprintln!("ディレクトリ '{}' の作成に失敗: {}", category, e);
                    stats.errors += 1;
                    continue;
                }
            }
        }
        
        // ファイルを移動
        let destination = category_dir.join(file_name);
        
        // 既に同名ファイルが存在する場合の処理
        let final_destination = if destination.exists() {
            generate_unique_filename(&destination)?
        } else {
            destination
        };
        
        match fs::rename(&path, &final_destination) {
            Ok(()) => {
                println!("'{}' を '{}' に移動しました", 
                    file_name.to_string_lossy(), 
                    final_destination.to_string_lossy()
                );
                stats.files_moved += 1;
            }
            Err(e) => {
                eprintln!("ファイル '{}' の移動に失敗: {}", file_name.to_string_lossy(), e);
                stats.errors += 1;
            }
        }
    }
    
    Ok(stats)
}

/// 重複ファイル名の場合、ユニークなファイル名を生成
fn generate_unique_filename(original_path: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let parent = original_path.parent()
        .ok_or("親ディレクトリが取得できません")?;
    
    let file_stem = original_path.file_stem()
        .ok_or("ファイル名が取得できません")?
        .to_string_lossy();
    
    let extension = original_path.extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()))
        .unwrap_or_default();
    
    // 連番を付けてユニークなファイル名を生成
    for i in 1..1000 {
        let new_filename = format!("{}_{}{}", file_stem, i, extension);
        let new_path = parent.join(new_filename);
        
        if !new_path.exists() {
            return Ok(new_path);
        }
    }
    
    Err("ユニークなファイル名を生成できませんでした".into())
}

/// 整理統計を表示
fn print_organization_stats(stats: &OrganizationStats) {
    println!("移動したファイル数: {}", stats.files_moved);
    println!("作成したディレクトリ数: {}", stats.directories_created);
    println!("スキップしたファイル数: {}", stats.files_skipped);
    
    if stats.errors > 0 {
        println!("エラー発生数: {}", stats.errors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_categorize_by_extension() {
        assert_eq!(categorize_by_extension("jpg"), "画像");
        assert_eq!(categorize_by_extension("PDF"), "ドキュメント"); // 大文字小文字を無視
        assert_eq!(categorize_by_extension("mp3"), "音声");
        assert_eq!(categorize_by_extension("unknown"), "その他");
    }

    #[test]
    fn test_stats_default() {
        let stats = OrganizationStats::default();
        assert_eq!(stats.files_moved, 0);
        assert_eq!(stats.directories_created, 0);
        assert_eq!(stats.files_skipped, 0);
        assert_eq!(stats.errors, 0);
    }
}
```

### 使用方法とテスト

#### テスト用ファイルの準備

```bash
# テスト用ディレクトリとファイルを作成
mkdir test_files
cd test_files

# 様々な種類のテストファイルを作成
touch photo1.jpg
touch photo2.PNG
touch document.pdf
touch spreadsheet.xlsx
touch music.mp3
touch video.mp4
touch archive.zip
touch readme.txt
touch no_extension

cd ..
```

#### プログラムの実行

```bash
# ファイル整理を実行
cargo run test_files
```

出力例：
```
=== ファイル整理ツール ===
ディレクトリ 'test_files' を整理しています...
ディレクトリ '画像' を作成しました
'photo1.jpg' を 'test_files/画像/photo1.jpg' に移動しました
'photo2.PNG' を 'test_files/画像/photo2.PNG' に移動しました
ディレクトリ 'ドキュメント' を作成しました
'document.pdf' を 'test_files/ドキュメント/document.pdf' に移動しました
'readme.txt' を 'test_files/ドキュメント/readme.txt' に移動しました
ディレクトリ 'スプレッドシート' を作成しました
'spreadsheet.xlsx' を 'test_files/スプレッドシート/spreadsheet.xlsx' に移動しました
...

=== 整理完了 ===
移動したファイル数: 9
作成したディレクトリ数: 6
スキップしたファイル数: 0
エラー発生数: 0
```

## Rustの重要概念の解説

### 1. Option型による安全なnull処理

```rust
let extension = match path.extension() {
    Some(ext) => ext,        // 拡張子がある場合
    None => {                // 拡張子がない場合（nullの代わり）
        OsStr::new("unknown")
    }
};
```

**オブジェクト指向との比較**:
```java
// Java: NullPointerExceptionのリスク
String extension = path.getExtension(); // null かもしれない
if (extension != null) {
    // 使用前にnullチェックが必要
}
```

```rust
// Rust: コンパイル時にnullアクセスを防ぐ
match path.extension() {
    Some(ext) => { /* extは確実に値がある */ },
    None => { /* null相当の処理 */ },
}
```

### 2. エラープロパゲーション（`?`演算子）

```rust
fn generate_unique_filename(original_path: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let parent = original_path.parent()
        .ok_or("親ディレクトリが取得できません")?; // ?演算子でエラーを伝播
                                                    //  ^
                                                    //  Noneの場合、即座にErrを返す
    // 処理続行...
}
```

### 3. トレイトオブジェクト（`Box<dyn std::error::Error>`）

```rust
// 異なる種類のエラーを統一的に扱う
fn organize_files(dir_path: &Path) -> Result<OrganizationStats, Box<dyn std::error::Error>>
//                                                               ^^^^^^^^^^^^^^^^^^^^^^^^^^
//                                                               任意のErrorトレイトを実装した型
```

### 4. 構造体とDefault トレイト

```rust
#[derive(Debug, Default)]  // Default::default() を自動実装
struct OrganizationStats {
    files_moved: u32,      // Default: 0
    directories_created: u32,
    files_skipped: u32,
    errors: u32,
}

let stats = OrganizationStats::default(); // 全フィールドが0で初期化
```

## ステップ2: 高度な機能を追加

### 再帰的なディレクトリ処理と設定可能な分類

### src/main.rs（拡張版）

```rust
use std::collections::HashMap;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::io::{self, Write};

fn main() {
    println!("=== ファイル整理ツール（高度版） ===");
    
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 || args.len() > 3 {
        print_usage(&args[0]);
        std::process::exit(1);
    }
    
    let target_dir = &args[1];
    let recursive = args.len() == 3 && args[2] == "--recursive";
    
    let dir_path = Path::new(target_dir);
    validate_directory(dir_path)?;
    
    println!("ディレクトリ '{}' を整理しています...", target_dir);
    if recursive {
        println!("再帰的にサブディレクトリも処理します。");
    }
    
    // ユーザー確認
    if !confirm_operation()? {
        println!("操作がキャンセルされました。");
        return Ok(());
    }
    
    let config = OrganizationConfig::default();
    
    match organize_files_advanced(dir_path, &config, recursive) {
        Ok(stats) => {
            println!("\n=== 整理完了 ===");
            print_detailed_stats(&stats);
        }
        Err(e) => {
            eprintln!("整理中にエラーが発生しました: {}", e);
            std::process::exit(1);
        }
    }
}

fn print_usage(program_name: &str) {
    eprintln!("使い方: {} <ディレクトリパス> [--recursive]", program_name);
    eprintln!("");
    eprintln!("オプション:");
    eprintln!("  --recursive    サブディレクトリも再帰的に処理");
    eprintln!("");
    eprintln!("例:");
    eprintln!("  {} ./Downloads", program_name);
    eprintln!("  {} ./Documents --recursive", program_name);
}

fn validate_directory(dir_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if !dir_path.exists() {
        return Err(format!("ディレクトリ '{}' が存在しません", dir_path.display()).into());
    }
    
    if !dir_path.is_dir() {
        return Err(format!("'{}' はディレクトリではありません", dir_path.display()).into());
    }
    
    Ok(())
}

fn confirm_operation() -> Result<bool, io::Error> {
    print!("ファイルを整理しますか？ (y/n): ");
    io::stdout().flush()?;
    
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    
    let response = input.trim().to_lowercase();
    Ok(response == "y" || response == "yes" || response == "はい")
}

/// 拡張された統計情報
#[derive(Debug, Default)]
struct DetailedStats {
    files_moved: u32,
    directories_created: u32,
    files_skipped: u32,
    errors: u32,
    categories: HashMap<String, u32>,
    directories_processed: u32,
}

/// 組織化の設定
#[derive(Debug)]
struct OrganizationConfig {
    categories: HashMap<String, Vec<String>>,
    create_date_folders: bool,
    dry_run: bool,
}

impl Default for OrganizationConfig {
    fn default() -> Self {
        let mut categories = HashMap::new();
        
        categories.insert("画像".to_string(), vec![
            "jpg".to_string(), "jpeg".to_string(), "png".to_string(), 
            "gif".to_string(), "bmp".to_string(), "svg".to_string(), "webp".to_string()
        ]);
        
        categories.insert("ドキュメント".to_string(), vec![
            "pdf".to_string(), "doc".to_string(), "docx".to_string(), 
            "txt".to_string(), "rtf".to_string(), "odt".to_string()
        ]);
        
        categories.insert("音声".to_string(), vec![
            "mp3".to_string(), "wav".to_string(), "flac".to_string(), 
            "aac".to_string(), "ogg".to_string(), "m4a".to_string()
        ]);
        
        categories.insert("動画".to_string(), vec![
            "mp4".to_string(), "avi".to_string(), "mkv".to_string(), 
            "mov".to_string(), "wmv".to_string(), "flv".to_string(), "webm".to_string()
        ]);
        
        categories.insert("アーカイブ".to_string(), vec![
            "zip".to_string(), "rar".to_string(), "7z".to_string(), 
            "tar".to_string(), "gz".to_string(), "bz2".to_string()
        ]);
        
        OrganizationConfig {
            categories,
            create_date_folders: false,
            dry_run: false,
        }
    }
}

impl OrganizationConfig {
    fn categorize(&self, extension: &str) -> String {
        let extension_lower = extension.to_lowercase();
        
        for (category, extensions) in &self.categories {
            if extensions.contains(&extension_lower) {
                return category.clone();
            }
        }
        
        "その他".to_string()
    }
}

/// 高度なファイル整理処理
fn organize_files_advanced(
    dir_path: &Path, 
    config: &OrganizationConfig, 
    recursive: bool
) -> Result<DetailedStats, Box<dyn std::error::Error>> {
    let mut stats = DetailedStats::default();
    
    organize_directory(dir_path, config, recursive, &mut stats)?;
    
    Ok(stats)
}

/// 単一ディレクトリの整理処理
fn organize_directory(
    dir_path: &Path,
    config: &OrganizationConfig,
    recursive: bool,
    stats: &mut DetailedStats,
) -> Result<(), Box<dyn std::error::Error>> {
    stats.directories_processed += 1;
    
    let entries = fs::read_dir(dir_path)?;
    let mut files_to_process = Vec::new();
    let mut subdirectories = Vec::new();
    
    // エントリを分類
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_dir() {
            if recursive {
                subdirectories.push(path);
            }
        } else {
            files_to_process.push(path);
        }
    }
    
    // ファイルを処理
    for file_path in files_to_process {
        process_single_file(&file_path, dir_path, config, stats)?;
    }
    
    // サブディレクトリを再帰的に処理
    for subdir in subdirectories {
        if let Some(dir_name) = subdir.file_name() {
            // 作成されたカテゴリディレクトリは除外
            let dir_name_str = dir_name.to_string_lossy();
            if !config.categories.contains_key(&dir_name_str.to_string()) && dir_name_str != "その他" {
                organize_directory(&subdir, config, recursive, stats)?;
            }
        }
    }
    
    Ok(())
}

/// 単一ファイルの処理
fn process_single_file(
    file_path: &Path,
    base_dir: &Path,
    config: &OrganizationConfig,
    stats: &mut DetailedStats,
) -> Result<(), Box<dyn std::error::Error>> {
    let file_name = match file_path.file_name() {
        Some(name) => name,
        None => {
            stats.files_skipped += 1;
            return Ok(());
        }
    };
    
    let extension = file_path.extension()
        .map(|ext| ext.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    
    let category = config.categorize(&extension);
    
    // カテゴリディレクトリを作成
    let category_dir = base_dir.join(&category);
    if !category_dir.exists() {
        fs::create_dir(&category_dir)?;
        println!("ディレクトリ '{}' を作成しました", category);
        stats.directories_created += 1;
    }
    
    // 移動先のパスを決定
    let destination = category_dir.join(file_name);
    let final_destination = if destination.exists() {
        generate_unique_filename(&destination)?
    } else {
        destination
    };
    
    // ファイルを移動
    fs::rename(file_path, &final_destination)?;
    
    println!("'{}' を '{}' に移動しました", 
        file_name.to_string_lossy(), 
        final_destination.strip_prefix(base_dir)?.display()
    );
    
    stats.files_moved += 1;
    *stats.categories.entry(category).or_insert(0) += 1;
    
    Ok(())
}

/// ユニークファイル名の生成（前の実装と同じ）
fn generate_unique_filename(original_path: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let parent = original_path.parent()
        .ok_or("親ディレクトリが取得できません")?;
    
    let file_stem = original_path.file_stem()
        .ok_or("ファイル名が取得できません")?
        .to_string_lossy();
    
    let extension = original_path.extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()))
        .unwrap_or_default();
    
    for i in 1..1000 {
        let new_filename = format!("{}_{}{}", file_stem, i, extension);
        let new_path = parent.join(new_filename);
        
        if !new_path.exists() {
            return Ok(new_path);
        }
    }
    
    Err("ユニークなファイル名を生成できませんでした".into())
}

/// 詳細な統計を表示
fn print_detailed_stats(stats: &DetailedStats) {
    println!("処理したディレクトリ数: {}", stats.directories_processed);
    println!("移動したファイル数: {}", stats.files_moved);
    println!("作成したディレクトリ数: {}", stats.directories_created);
    println!("スキップしたファイル数: {}", stats.files_skipped);
    
    if !stats.categories.is_empty() {
        println!("\n=== カテゴリ別統計 ===");
        for (category, count) in &stats.categories {
            println!("{}: {} ファイル", category, count);
        }
    }
    
    if stats.errors > 0 {
        println!("\nエラー発生数: {}", stats.errors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_categorize() {
        let config = OrganizationConfig::default();
        assert_eq!(config.categorize("jpg"), "画像");
        assert_eq!(config.categorize("PDF"), "ドキュメント");
        assert_eq!(config.categorize("unknown"), "その他");
    }
    
    #[test]
    fn test_detailed_stats_default() {
        let stats = DetailedStats::default();
        assert_eq!(stats.files_moved, 0);
        assert!(stats.categories.is_empty());
    }
}
```

### 使用例

```bash
# 基本使用
cargo run test_files

# 再帰的な整理
cargo run test_files --recursive

# ヘルプの表示
cargo run
```

## 重要なRustの概念のより深い理解

### 1. エラー型の統合（`Box<dyn Error>`）

```rust
// 様々なエラー型を一つの型で扱う
fn validate_directory(dir_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // io::Error, custom error strings など、異なるエラー型を返せる
}
```

**利点**:
- 異なる種類のエラーを統一的に処理
- エラーチェーンの構築が可能
- 柔軟なエラーハンドリング

### 2. HashMap を使った動的なカテゴリ管理

```rust
let mut categories = HashMap::new();
categories.insert("画像".to_string(), vec![
    "jpg".to_string(), "jpeg".to_string(), "png".to_string()
]);

// 設定可能な分類システム
impl OrganizationConfig {
    fn categorize(&self, extension: &str) -> String {
        // ハッシュマップを使った効率的な検索
    }
}
```

### 3. 再帰的な処理とmutable 参照

```rust
fn organize_directory(
    dir_path: &Path,
    config: &OrganizationConfig,
    recursive: bool,
    stats: &mut DetailedStats,  // mutable借用
) -> Result<(), Box<dyn std::error::Error>> {
    // statsを変更しながら再帰呼び出し
    organize_directory(&subdir, config, recursive, stats)?;
}
```

### 4. Option型の活用パターン

```rust
// map_or_else を使った変換
let extension = file_path.extension()
    .map(|ext| ext.to_string_lossy().to_string())  // Some の場合の変換
    .unwrap_or_else(|| "unknown".to_string());     // None の場合のデフォルト値
```

## 演習問題

### 初級

1. **新しいカテゴリ追加**: プログラムコード用のカテゴリ（.rs, .py, .js など）を追加
2. **ドライラン機能**: 実際にファイルを移動せず、何が起こるかだけを表示する機能

### 中級

1. **日付別フォルダ**: ファイルの作成日時に基づいて年月でフォルダを作成
2. **元に戻す機能**: 整理操作を記録し、undo できる機能を実装

### 上級

1. **設定ファイル**: JSON設定ファイルでカテゴリをカスタマイズ可能にする
2. **並列処理**: 大量ファイルの処理を高速化するため、並列処理を実装

### 演習問題のヒント

#### 日付別フォルダの実装

```rust
use std::time::SystemTime;

fn get_file_date_folder(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let metadata = fs::metadata(path)?;
    let created_time = metadata.created()?;
    let datetime: chrono::DateTime<chrono::Local> = created_time.into();
    Ok(format!("{}/{:02}", datetime.year(), datetime.month()))
}
```

#### 設定ファイルの読み込み

```rust
// Cargo.toml に追加:
// serde = { version = "1.0", features = ["derive"] }
// serde_json = "1.0"

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Config {
    categories: HashMap<String, Vec<String>>,
}

fn load_config() -> Result<Config, Box<dyn std::error::Error>> {
    let config_str = fs::read_to_string("config.json")?;
    let config: Config = serde_json::from_str(&config_str)?;
    Ok(config)
}
```

## まとめ

この章では、実用的なファイル整理ツールを通じて、以下のRustの重要な概念を学習しました：

### 技術的な学習内容

- ✅ **Option型**: null安全な値の表現
- ✅ **Result型の実践**: 複数のエラータイプの統合処理
- ✅ **ファイルシステム操作**: `std::fs`と`std::path`の活用
- ✅ **エラープロパゲーション**: `?`演算子による簡潔なエラー処理
- ✅ **HashMap**: 動的なカテゴリ管理
- ✅ **再帰処理**: ディレクトリトラバーサル
- ✅ **トレイトオブジェクト**: 異なるエラー型の統合

### オブジェクト指向との主な違い

1. **null安全性**: null→Option型
2. **エラー処理**: 例外→Result型
3. **メモリ管理**: GC→所有権システム
4. **型安全性**: 実行時エラー→コンパイル時エラー

### 次のステップ

次の章では、テキスト処理を通じて：
- イテレータの詳細な使い方
- 関数型プログラミングの要素
- 文字列処理のベストプラクティス

を学習していきます。

---

**重要**: このツールを実際に使う前に、大切なファイルのバックアップを取ることをお勧めします。また、`--dry-run`機能の実装は良い練習になるでしょう！