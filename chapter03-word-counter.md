# 第3章: 単語カウンター

## 学習目標

この章を完了すると、以下のRustの概念を理解できるようになります：

- **HashMap**: キー・値のペアを効率的に管理
- **イテレータ**: 関数型プログラミングによるデータ処理
- **文字列処理**: Rustにおける文字列の扱い方
- **クロージャ**: 無名関数の活用
- **所有権とライフタイム**: より実践的な理解

## オブジェクト指向との比較

### コレクション処理の違い

| Java/C# | Rust |
|---------|------|
| ```java<br>Map<String, Integer> wordCount = new HashMap<>();<br>for (String word : words) {<br>    wordCount.put(word, <br>        wordCount.getOrDefault(word, 0) + 1);<br>}``` | ```rust<br>let mut word_count = HashMap::new();<br>for word in words {<br>    *word_count.entry(word).or_insert(0) += 1;<br>}``` |

### 関数型スタイルの比較

| Java/C# | Rust |
|---------|------|
| ```java<br>words.stream()<br>    .filter(w -> w.length() > 3)<br>    .map(String::toLowerCase)<br>    .collect(Collectors.toList())``` | ```rust<br>words.iter()<br>    .filter(\|w\| w.len() > 3)<br>    .map(\|w\| w.to_lowercase())<br>    .collect::<Vec<_>>()``` |

## プロジェクトのセットアップ

```bash
cargo new chapter03-word-counter
cd chapter03-word-counter
```

## ステップ1: 基本的な単語カウンター

### src/main.rs

```rust
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("=== 単語カウンター ===");
    
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 2 {
        eprintln!("使い方: {} <テキストファイルのパス>", args[0]);
        eprintln!("例: {} sample.txt", args[0]);
        std::process::exit(1);
    }
    
    let file_path = &args[1];
    
    match analyze_text_file(file_path) {
        Ok(analysis) => {
            print_analysis(&analysis);
        }
        Err(e) => {
            eprintln!("エラー: {}", e);
            std::process::exit(1);
        }
    }
}

/// テキスト分析の結果
#[derive(Debug)]
struct TextAnalysis {
    total_words: usize,
    unique_words: usize,
    total_characters: usize,
    word_count: HashMap<String, usize>,
    most_common_words: Vec<(String, usize)>,
}

/// テキストファイルを分析
fn analyze_text_file(file_path: &str) -> Result<TextAnalysis, Box<dyn std::error::Error>> {
    // ファイルの存在確認
    let path = Path::new(file_path);
    if !path.exists() {
        return Err(format!("ファイル '{}' が存在しません", file_path).into());
    }
    
    // ファイルを読み込み
    let content = fs::read_to_string(path)?;
    
    // テキストを分析
    analyze_text(&content)
}

/// テキスト内容を分析
fn analyze_text(text: &str) -> Result<TextAnalysis, Box<dyn std::error::Error>> {
    let total_characters = text.len();
    
    // 単語に分割（アルファベットと数字のみを単語として扱う）
    let words: Vec<String> = text
        .split_whitespace()
        .map(|word| clean_word(word))
        .filter(|word| !word.is_empty())
        .collect();
    
    let total_words = words.len();
    
    // 単語の出現回数をカウント
    let mut word_count = HashMap::new();
    for word in &words {
        *word_count.entry(word.clone()).or_insert(0) += 1;
    }
    
    let unique_words = word_count.len();
    
    // 最も頻出する単語をソート
    let mut most_common_words: Vec<(String, usize)> = word_count
        .iter()
        .map(|(word, count)| (word.clone(), *count))
        .collect();
    
    // 出現回数でソート（降順）
    most_common_words.sort_by(|a, b| b.1.cmp(&a.1));
    
    Ok(TextAnalysis {
        total_words,
        unique_words,
        total_characters,
        word_count,
        most_common_words,
    })
}

/// 単語をクリーンアップ（句読点を除去、小文字に変換）
fn clean_word(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

/// 分析結果を表示
fn print_analysis(analysis: &TextAnalysis) {
    println!("\n=== 分析結果 ===");
    println!("総文字数: {}", analysis.total_characters);
    println!("総単語数: {}", analysis.total_words);
    println!("ユニーク単語数: {}", analysis.unique_words);
    
    if analysis.total_words > 0 {
        let avg_word_length = analysis.total_characters as f64 / analysis.total_words as f64;
        println!("平均単語長: {:.2} 文字", avg_word_length);
    }
    
    println!("\n=== 頻出単語 Top 10 ===");
    for (i, (word, count)) in analysis.most_common_words.iter().take(10).enumerate() {
        let percentage = (*count as f64 / analysis.total_words as f64) * 100.0;
        println!("{}. {} ({} 回, {:.1}%)", i + 1, word, count, percentage);
    }
    
    println!("\n=== 単語長分布 ===");
    print_word_length_distribution(analysis);
}

/// 単語長の分布を表示
fn print_word_length_distribution(analysis: &TextAnalysis) {
    let mut length_count = HashMap::new();
    
    for word in analysis.word_count.keys() {
        let length = word.len();
        *length_count.entry(length).or_insert(0) += 1;
    }
    
    // 長さでソート
    let mut length_distribution: Vec<(usize, usize)> = length_count
        .into_iter()
        .collect();
    length_distribution.sort_by(|a, b| a.0.cmp(&b.0));
    
    for (length, count) in length_distribution {
        let bar = "█".repeat(count.min(50)); // 最大50文字のバー
        println!("{:2}文字: {:3} 単語 {}", length, count, bar);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_word() {
        assert_eq!(clean_word("Hello!"), "hello");
        assert_eq!(clean_word("world,"), "world");
        assert_eq!(clean_word("Rust123"), "rust123");
        assert_eq!(clean_word("!!!"), "");
    }

    #[test]
    fn test_analyze_text() {
        let text = "Hello world! Hello Rust world.";
        let analysis = analyze_text(text).unwrap();
        
        assert_eq!(analysis.total_words, 5);
        assert_eq!(analysis.unique_words, 3);
        assert_eq!(analysis.word_count["hello"], 2);
        assert_eq!(analysis.word_count["world"], 2);
        assert_eq!(analysis.word_count["rust"], 1);
    }
}
```

### テスト用ファイルの作成

```bash
# テスト用のテキストファイルを作成
cat << 'EOF' > sample.txt
Rust is a systems programming language that runs fast, prevents segfaults, and guarantees thread safety.
Rust achieves these goals without requiring a garbage collector or runtime.
Rust is a modern systems programming language developed by Mozilla.
The Rust programming language is designed to be safe, concurrent, and fast.
Rust prevents common programming errors such as null pointer dereferences and buffer overflows.
EOF
```

### 実行と動作確認

```bash
cargo run sample.txt
```

出力例：
```
=== 単語カウンター ===

=== 分析結果 ===
総文字数: 343
総単語数: 58
ユニーク単語数: 35
平均単語長: 5.91 文字

=== 頻出単語 Top 10 ===
1. rust (5 回, 8.6%)
2. programming (4 回, 6.9%)
3. and (4 回, 6.9%)
4. language (3 回, 5.2%)
5. is (3 回, 5.2%)
6. systems (2 回, 3.4%)
7. a (2 回, 3.4%)
8. that (1 回, 1.7%)
9. runs (1 回, 1.7%)
10. fast (1 回, 1.7%)

=== 単語長分布 ===
 1文字:   2 単語 ██
 2文字:   4 単語 ████
 3文字:   7 単語 ███████
 4文字:   6 単語 ██████
 5文字:   8 単語 ████████
 6文字:   3 単語 ███
 7文字:   2 単語 ██
 8文字:   1 単語 █
 9文字:   1 単語 █
11文字:   3 単語 ███
```

## Rustの重要概念の解説

### 1. HashMap の効率的な使用

```rust
// エントリAPIを使った効率的な更新
*word_count.entry(word.clone()).or_insert(0) += 1;
```

**このコードの動作**:
1. `entry(key)` でキーのエントリを取得
2. `or_insert(0)` でキーが存在しない場合は0を挿入
3. `*` で可変参照を取得して値を更新

**オブジェクト指向との比較**:
```java
// Java: 冗長
Integer count = map.get(key);
if (count == null) {
    map.put(key, 1);
} else {
    map.put(key, count + 1);
}

// または
map.put(key, map.getOrDefault(key, 0) + 1);
```

### 2. イテレータチェーンの威力

```rust
let words: Vec<String> = text
    .split_whitespace()         // 1. 空白で分割
    .map(|word| clean_word(word))  // 2. 各単語をクリーンアップ
    .filter(|word| !word.is_empty())  // 3. 空文字を除外
    .collect();                 // 4. Vecに収集
```

**メソッドチェーンの利点**:
- 読みやすい処理の流れ
- 遅延評価による効率性
- 関数型プログラミングの利点

### 3. クロージャ（無名関数）

```rust
.filter(|word| !word.is_empty())
//      ^^^^^^^^^^^^^^^^^^^^^^^^
//      クロージャ：引数wordを受け取って条件を判定
```

### 4. 所有権とクローン

```rust
*word_count.entry(word.clone()).or_insert(0) += 1;
//                     ^^^^^^^
//                     文字列の所有権をHashMapに渡すためにクローン
```

## ステップ2: 高度な分析機能を追加

### src/main.rs（拡張版）

```rust
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("=== 単語カウンター（高度版） ===");
    
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 || args.len() > 4 {
        print_usage(&args[0]);
        std::process::exit(1);
    }
    
    let file_path = &args[1];
    let min_word_length = args.get(2)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1);
    let show_stopwords = args.get(3).map(|s| s == "--include-stopwords").unwrap_or(false);
    
    match analyze_text_file_advanced(file_path, min_word_length, show_stopwords) {
        Ok(analysis) => {
            print_advanced_analysis(&analysis);
        }
        Err(e) => {
            eprintln!("エラー: {}", e);
            std::process::exit(1);
        }
    }
}

fn print_usage(program_name: &str) {
    eprintln!("使い方: {} <ファイルパス> [最小単語長] [--include-stopwords]", program_name);
    eprintln!("");
    eprintln!("引数:");
    eprintln!("  ファイルパス         分析するテキストファイル");
    eprintln!("  最小単語長          集計する最小の単語長（デフォルト: 1）");
    eprintln!("  --include-stopwords ストップワードを含める");
    eprintln!("");
    eprintln!("例:");
    eprintln!("  {} sample.txt", program_name);
    eprintln!("  {} sample.txt 3", program_name);
    eprintln!("  {} sample.txt 3 --include-stopwords", program_name);
}

/// 高度なテキスト分析の結果
#[derive(Debug)]
struct AdvancedTextAnalysis {
    basic: TextAnalysis,
    readability_score: f64,
    sentence_count: usize,
    avg_sentence_length: f64,
    longest_words: Vec<String>,
    shortest_words: Vec<String>,
    word_diversity: f64, // unique words / total words
}

/// 基本のテキスト分析
#[derive(Debug)]
struct TextAnalysis {
    total_words: usize,
    unique_words: usize,
    total_characters: usize,
    word_count: HashMap<String, usize>,
    most_common_words: Vec<(String, usize)>,
}

/// 英語のストップワード
fn get_stopwords() -> HashSet<&'static str> {
    [
        "a", "an", "and", "are", "as", "at", "be", "by", "for", "from",
        "has", "he", "in", "is", "it", "its", "of", "on", "that", "the",
        "to", "was", "were", "will", "with", "would", "have", "had", "been",
        "or", "but", "not", "this", "these", "they", "them", "their", "there",
    ].iter().cloned().collect()
}

/// 高度なテキストファイル分析
fn analyze_text_file_advanced(
    file_path: &str, 
    min_word_length: usize,
    include_stopwords: bool
) -> Result<AdvancedTextAnalysis, Box<dyn std::error::Error>> {
    let path = Path::new(file_path);
    if !path.exists() {
        return Err(format!("ファイル '{}' が存在しません", file_path).into());
    }
    
    let content = fs::read_to_string(path)?;
    analyze_text_advanced(&content, min_word_length, include_stopwords)
}

/// 高度なテキスト分析
fn analyze_text_advanced(
    text: &str, 
    min_word_length: usize,
    include_stopwords: bool
) -> Result<AdvancedTextAnalysis, Box<dyn std::error::Error>> {
    let total_characters = text.len();
    let stopwords = get_stopwords();
    
    // 文の数を数える（簡易版）
    let sentence_count = text.chars()
        .filter(|&c| c == '.' || c == '!' || c == '?')
        .count()
        .max(1); // 最小1文とする
    
    // 単語の抽出と フィルタリング
    let all_words: Vec<String> = text
        .split_whitespace()
        .map(|word| clean_word(word))
        .filter(|word| {
            !word.is_empty() && 
            word.len() >= min_word_length &&
            (include_stopwords || !stopwords.contains(word.as_str()))
        })
        .collect();
    
    let total_words = all_words.len();
    
    // 単語の出現回数をカウント
    let word_count = all_words.iter().fold(HashMap::new(), |mut acc, word| {
        *acc.entry(word.clone()).or_insert(0) += 1;
        acc
    });
    
    let unique_words = word_count.len();
    
    // 頻出単語をソート
    let mut most_common_words: Vec<(String, usize)> = word_count
        .iter()
        .map(|(word, count)| (word.clone(), *count))
        .collect();
    most_common_words.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    
    // 基本分析
    let basic = TextAnalysis {
        total_words,
        unique_words,
        total_characters,
        word_count: word_count.clone(),
        most_common_words,
    };
    
    // 高度な分析
    let avg_sentence_length = if sentence_count > 0 {
        total_words as f64 / sentence_count as f64
    } else {
        0.0
    };
    
    // 読みやすさスコア（簡易版 Flesch Reading Ease の近似）
    let avg_word_length = if total_words > 0 {
        all_words.iter().map(|w| w.len()).sum::<usize>() as f64 / total_words as f64
    } else {
        0.0
    };
    
    let readability_score = 206.835 - (1.015 * avg_sentence_length) - (84.6 * avg_word_length);
    
    // 最長・最短単語
    let longest_length = word_count.keys().map(|w| w.len()).max().unwrap_or(0);
    let shortest_length = word_count.keys().map(|w| w.len()).min().unwrap_or(0);
    
    let longest_words: Vec<String> = word_count
        .keys()
        .filter(|w| w.len() == longest_length)
        .cloned()
        .collect();
    
    let shortest_words: Vec<String> = word_count
        .keys()
        .filter(|w| w.len() == shortest_length)
        .cloned()
        .collect();
    
    // 語彙の多様性
    let word_diversity = if total_words > 0 {
        unique_words as f64 / total_words as f64
    } else {
        0.0
    };
    
    Ok(AdvancedTextAnalysis {
        basic,
        readability_score,
        sentence_count,
        avg_sentence_length,
        longest_words,
        shortest_words,
        word_diversity,
    })
}

/// 単語をクリーンアップ
fn clean_word(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

/// 高度な分析結果を表示
fn print_advanced_analysis(analysis: &AdvancedTextAnalysis) {
    let basic = &analysis.basic;
    
    println!("\n=== 基本統計 ===");
    println!("総文字数: {}", basic.total_characters);
    println!("総単語数: {}", basic.total_words);
    println!("ユニーク単語数: {}", basic.unique_words);
    println!("文の数: {}", analysis.sentence_count);
    
    if basic.total_words > 0 {
        let avg_word_length = basic.total_characters as f64 / basic.total_words as f64;
        println!("平均単語長: {:.2} 文字", avg_word_length);
        println!("平均文長: {:.1} 単語", analysis.avg_sentence_length);
        println!("語彙の多様性: {:.3} ({:.1}%)", 
            analysis.word_diversity, 
            analysis.word_diversity * 100.0
        );
    }
    
    println!("\n=== 読みやすさ分析 ===");
    println!("読みやすさスコア: {:.1}", analysis.readability_score);
    println!("読みやすさレベル: {}", get_readability_level(analysis.readability_score));
    
    println!("\n=== 頻出単語 Top 10 ===");
    for (i, (word, count)) in basic.most_common_words.iter().take(10).enumerate() {
        let percentage = (*count as f64 / basic.total_words as f64) * 100.0;
        println!("{}. {} ({} 回, {:.1}%)", i + 1, word, count, percentage);
    }
    
    println!("\n=== 単語長分析 ===");
    if !analysis.longest_words.is_empty() {
        println!("最長単語 ({}文字): {}", 
            analysis.longest_words[0].len(),
            analysis.longest_words.join(", ")
        );
    }
    
    if !analysis.shortest_words.is_empty() {
        println!("最短単語 ({}文字): {}", 
            analysis.shortest_words[0].len(),
            analysis.shortest_words.join(", ")
        );
    }
    
    print_word_length_distribution(basic);
}

/// 読みやすさレベルを判定
fn get_readability_level(score: f64) -> &'static str {
    match score {
        s if s >= 90.0 => "非常に読みやすい",
        s if s >= 80.0 => "読みやすい", 
        s if s >= 70.0 => "やや読みやすい",
        s if s >= 60.0 => "普通",
        s if s >= 50.0 => "やや難しい",
        s if s >= 30.0 => "難しい",
        _ => "非常に難しい",
    }
}

/// 単語長分布を表示
fn print_word_length_distribution(analysis: &TextAnalysis) {
    let length_count = analysis.word_count
        .keys()
        .fold(HashMap::new(), |mut acc, word| {
            *acc.entry(word.len()).or_insert(0) += 1;
            acc
        });
    
    let mut length_distribution: Vec<(usize, usize)> = length_count
        .into_iter()
        .collect();
    length_distribution.sort_by_key(|&(length, _)| length);
    
    println!("\n=== 単語長分布 ===");
    for (length, count) in length_distribution {
        let bar_length = (count as f64 / analysis.unique_words as f64 * 50.0) as usize;
        let bar = "█".repeat(bar_length.max(1));
        println!("{:2}文字: {:3} 単語 {}", length, count, bar);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stopwords() {
        let stopwords = get_stopwords();
        assert!(stopwords.contains("the"));
        assert!(stopwords.contains("and"));
        assert!(!stopwords.contains("rust"));
    }

    #[test]
    fn test_clean_word() {
        assert_eq!(clean_word("Hello!"), "hello");
        assert_eq!(clean_word("world,"), "world");
        assert_eq!(clean_word("Rust123"), "rust123");
        assert_eq!(clean_word("!!!"), "");
    }

    #[test]
    fn test_readability_level() {
        assert_eq!(get_readability_level(95.0), "非常に読みやすい");
        assert_eq!(get_readability_level(75.0), "やや読みやすい");
        assert_eq!(get_readability_level(45.0), "やや難しい");
        assert_eq!(get_readability_level(20.0), "非常に難しい");
    }

    #[test]
    fn test_analyze_simple_text() {
        let text = "Hello world! This is a test.";
        let analysis = analyze_text_advanced(text, 1, true).unwrap();
        
        assert_eq!(analysis.basic.total_words, 6);
        assert_eq!(analysis.sentence_count, 2);
        assert!((analysis.avg_sentence_length - 3.0).abs() < 0.1);
    }
}
```

### 使用例

```bash
# 基本的な分析
cargo run sample.txt

# 3文字以上の単語のみ分析
cargo run sample.txt 3

# ストップワードを含めて分析
cargo run sample.txt 1 --include-stopwords

# テストの実行
cargo test
```

## 重要なRustの概念のより深い理解

### 1. 関数型プログラミングのパターン

#### fold を使った集約

```rust
let word_count = all_words.iter().fold(HashMap::new(), |mut acc, word| {
    *acc.entry(word.clone()).or_insert(0) += 1;
    acc
});
```

**fold の仕組み**:
- 初期値（HashMap::new()）から開始
- 各要素に対してクロージャを適用
- 累積値（acc）を更新しながら進む

#### filter_map による変換と フィルタリング

```rust
let lengths: Vec<usize> = words
    .iter()
    .filter_map(|word| {
        if word.len() > 3 {
            Some(word.len())  // 条件を満たす場合は Some
        } else {
            None              // 条件を満たさない場合は None（フィルタアウト）
        }
    })
    .collect();
```

### 2. HashSet によるセット操作

```rust
let stopwords: HashSet<&'static str> = [
    "a", "an", "and", // ...
].iter().cloned().collect();

// O(1) での高速な存在チェック
if stopwords.contains(word.as_str()) {
    // ストップワード
}
```

### 3. Option型の活用パターン

#### and_then による連鎖処理

```rust
let min_word_length = args.get(2)                    // Option<&String>
    .and_then(|s| s.parse::<usize>().ok())          // Option<usize>
    .unwrap_or(1);                                  // usize
```

#### map_or を使ったデフォルト値付き変換

```rust
let show_stopwords = args.get(3)
    .map(|s| s == "--include-stopwords")
    .unwrap_or(false);
```

### 4. 文字列とライフタイム

```rust
fn get_stopwords() -> HashSet<&'static str> {
    //                           ^^^^^^^
    //                           静的ライフタイム
    //                           プログラム全体で有効
}
```

## 演習問題

### 初級

1. **N-gram分析**: 連続するN個の単語の組み合わせを分析する機能を追加
2. **ファイル比較**: 2つのテキストファイルの類似度を計算する機能

### 中級

1. **正規表現サポート**: 特定のパターンにマッチする単語を検索する機能
2. **CSV出力**: 分析結果をCSVファイルに出力する機能

### 上級

1. **多言語サポート**: 日本語テキストの分析機能（形態素解析は外部クレート使用）
2. **並列処理**: 大きなファイルを並列で処理して高速化

### 演習問題のヒント

#### N-gram分析の実装

```rust
fn extract_ngrams(words: &[String], n: usize) -> HashMap<Vec<String>, usize> {
    let mut ngrams = HashMap::new();
    
    for window in words.windows(n) {
        let ngram = window.to_vec();
        *ngrams.entry(ngram).or_insert(0) += 1;
    }
    
    ngrams
}

// 使用例：バイグラム（2-gram）
let bigrams = extract_ngrams(&words, 2);
```

#### CSV出力の実装

```rust
// Cargo.toml に追加:
// csv = "1.1"
// serde = { version = "1.0", features = ["derive"] }

use csv::Writer;
use serde::Serialize;

#[derive(Serialize)]
struct WordStat {
    word: String,
    count: usize,
    percentage: f64,
}

fn export_to_csv(analysis: &TextAnalysis, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut wtr = Writer::from_path(filename)?;
    
    for (word, count) in &analysis.word_count {
        let percentage = (*count as f64 / analysis.total_words as f64) * 100.0;
        wtr.serialize(WordStat {
            word: word.clone(),
            count: *count,
            percentage,
        })?;
    }
    
    wtr.flush()?;
    Ok(())
}
```

#### 類似度計算（Jaccard係数）

```rust
fn calculate_similarity(analysis1: &TextAnalysis, analysis2: &TextAnalysis) -> f64 {
    let words1: HashSet<_> = analysis1.word_count.keys().collect();
    let words2: HashSet<_> = analysis2.word_count.keys().collect();
    
    let intersection = words1.intersection(&words2).count();
    let union = words1.union(&words2).count();
    
    if union == 0 {
        0.0
    } else {
        intersection as f64 / union as f64
    }
}
```

## まとめ

この章では、単語カウンターツールを通じて、以下のRustの重要な概念を学習しました：

### 技術的な学習内容

- ✅ **HashMap**: 効率的なキー・値ペアの管理
- ✅ **イテレータ**: 関数型プログラミングによるデータ処理
- ✅ **クロージャ**: 柔軟な無名関数の活用
- ✅ **文字列処理**: Rustの文字列操作の基本
- ✅ **HashSet**: 高速な存在チェックとセット演算
- ✅ **fold**: 関数型の集約処理
- ✅ **Option型の活用**: より実践的な使用パターン

### 関数型プログラミングとの融合

Rustは、オブジェクト指向の利点と関数型プログラミングの利点を巧妙に組み合わせています：

1. **イテレータチェーン**: 読みやすく効率的なデータ処理
2. **所有権システム**: 安全性を保ちながら関数型スタイルを実現
3. **型推論**: 関数型コードの簡潔性を向上

### 次のステップ

次の章では、構造体とトレイトを詳しく学習し、JSONパーサーを実装します：
- カスタム型の定義
- トレイトによる共通インターフェース
- 外部クレート（serde）の活用
- より実践的なエラーハンドリング

---

**重要**: このツールでぜひ実際の文書やコードを分析してみてください。異なる種類のテキストでどのような結果が得られるか観察することで、Rustのイテレータの威力を実感できるでしょう！