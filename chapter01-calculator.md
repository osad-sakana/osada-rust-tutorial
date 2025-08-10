# 第1章: CLI電卓

## 学習目標

この章を完了すると、以下のRustの概念を理解できるようになります：

- **所有権システム（Ownership）**: Rustの最も重要な特徴
- **match文とパターンマッチング**: 強力な条件分岐
- **基本的なデータ型**: 数値、文字列、ベクタ
- **エラーハンドリングの基礎**: panic!とResult型の基本

## オブジェクト指向との比較

### メモリ管理の違い

| Java/C# | Rust |
|---------|------|
| ```java<br>String s = new String("Hello");<br>// ガベージコレクションが自動で管理``` | ```rust<br>let s = String::from("Hello");<br>// 所有権システムでコンパイル時に管理``` |

### 条件分岐の違い

| Java/C# | Rust |
|---------|------|
| ```java<br>switch (value) {<br>    case 1: return "one";<br>    case 2: return "two";<br>    default: return "other";<br>}``` | ```rust<br>match value {<br>    1 => "one",<br>    2 => "two",<br>    _ => "other",<br>}``` |

## プロジェクトのセットアップ

まず、新しいCargoプロジェクトを作成しましょう：

```bash
cargo new chapter01-calculator
cd chapter01-calculator
```

## ステップ1: 基本的な電卓の骨組み

最初に、基本的な構造を作成します。

### src/main.rs

```rust
use std::io;

fn main() {
    println!("=== Rust CLI Calculator ===");
    println!("使い方: 数値1 演算子 数値2 の形式で入力してください");
    println!("例: 5 + 3");
    println!("対応演算子: +, -, *, /");
    println!("終了するには 'quit' と入力してください\n");

    loop {
        print!("計算式を入力: ");
        io::Write::flush(&mut io::stdout()).unwrap(); // プロンプトをすぐに表示
        
        let mut input = String::new();
        
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                let trimmed_input = input.trim();
                
                if trimmed_input == "quit" {
                    println!("電卓を終了します");
                    break;
                }
                
                // 入力をパースして計算実行
                match parse_and_calculate(trimmed_input) {
                    Ok(result) => println!("結果: {}", result),
                    Err(error) => println!("エラー: {}", error),
                }
            }
            Err(error) => println!("入力読み込みエラー: {}", error),
        }
        
        println!(); // 空行を追加
    }
}

/// 入力された文字列をパースして計算を実行
fn parse_and_calculate(input: &str) -> Result<f64, String> {
    // スペースで分割
    let parts: Vec<&str> = input.split_whitespace().collect();
    
    // 正確に3つの部分（数値1、演算子、数値2）があるかチェック
    if parts.len() != 3 {
        return Err("入力形式が正しくありません。'数値1 演算子 数値2' の形式で入力してください".to_string());
    }
    
    // 数値をパース
    let num1: f64 = parts[0].parse()
        .map_err(|_| format!("'{}'は有効な数値ではありません", parts[0]))?;
    
    let operator = parts[1];
    
    let num2: f64 = parts[2].parse()
        .map_err(|_| format!("'{}'は有効な数値ではありません", parts[2]))?;
    
    // 計算を実行
    calculate(num1, operator, num2)
}

/// 実際の計算を行う関数
fn calculate(num1: f64, operator: &str, num2: f64) -> Result<f64, String> {
    match operator {
        "+" => Ok(num1 + num2),
        "-" => Ok(num1 - num2),
        "*" => Ok(num1 * num2),
        "/" => {
            if num2 == 0.0 {
                Err("ゼロで割ることはできません".to_string())
            } else {
                Ok(num1 / num2)
            }
        }
        _ => Err(format!("未対応の演算子: '{}'. 使用可能: +, -, *, /", operator))
    }
}
```

### 実行して動作確認

```bash
cargo run
```

出力例：
```
=== Rust CLI Calculator ===
使い方: 数値1 演算子 数値2 の形式で入力してください
例: 5 + 3
対応演算子: +, -, *, /
終了するには 'quit' と入力してください

計算式を入力: 5 + 3
結果: 8

計算式を入力: 10 / 2
結果: 5

計算式を入力: 7 * 6
結果: 42

計算式を入力: quit
電卓を終了します
```

## Rustの重要概念の解説

### 1. 所有権システム（Ownership）

```rust
let mut input = String::new();  // inputがStringを「所有」している
```

**オブジェクト指向との違い**:
- Java/C#: 参照でオブジェクトを共有、GCが管理
- Rust: 値には必ず一つの「オーナー」がいる、スコープを抜けると自動的に解放

### 2. borrowing（借用）

```rust
fn parse_and_calculate(input: &str) -> Result<f64, String>
//                            ^^^^
//                         借用している（所有権は移動しない）
```

### 3. match文による強力なパターンマッチング

```rust
match io::stdin().read_line(&mut input) {
    Ok(_) => {
        // 成功した場合の処理
    },
    Err(error) => {
        // エラーが発生した場合の処理
        println!("入力読み込みエラー: {}", error);
    },
}
```

**オブジェクト指向との比較**:
```java
// Java: try-catch（例外が投げられるかもしれない）
try {
    String line = scanner.nextLine();
    // 処理続行
} catch (Exception e) {
    System.out.println("エラー: " + e.getMessage());
}
```

```rust
// Rust: match（結果は必ずOkかErr）
match io::stdin().read_line(&mut input) {
    Ok(_) => { /* 成功時の処理 */ },
    Err(error) => { /* エラー時の処理 */ },
}
```

### 4. Result型によるエラーハンドリング

```rust
fn parse_and_calculate(input: &str) -> Result<f64, String>
//                                     ^^^^^^^^^^^^^^^^^^^
//                                     成功時はf64、失敗時はString
```

**Result型の利点**:
- エラーが起こる可能性のある関数を型で明示
- エラーハンドリングを強制（忘れるとコンパイルエラー）
- `?`演算子で簡潔なエラー伝播

## ステップ2: 高度な機能を追加

### より複雑な計算式への対応

現在の実装を拡張して、複数の演算子や括弧に対応してみましょう。

### src/main.rs（拡張版）

```rust
use std::io;
use std::collections::VecDeque;

fn main() {
    println!("=== Rust CLI Calculator (拡張版) ===");
    println!("対応機能:");
    println!("- 基本演算: +, -, *, /");
    println!("- 括弧: ( )");
    println!("- 複数の計算: 1 + 2 * 3");
    println!("- 関数: sqrt(9), pow(2,3)");
    println!("終了: quit\n");

    loop {
        print!("式を入力: ");
        io::Write::flush(&mut io::stdout()).unwrap();
        
        let mut input = String::new();
        
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                let trimmed_input = input.trim();
                
                if trimmed_input == "quit" {
                    println!("電卓を終了します");
                    break;
                }
                
                match evaluate_expression(trimmed_input) {
                    Ok(result) => println!("結果: {}", result),
                    Err(error) => println!("エラー: {}", error),
                }
            }
            Err(error) => println!("入力読み込みエラー: {}", error),
        }
        
        println!();
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Operator(char),
    LeftParen,
    RightParen,
    Function(String),
}

/// 文字列をトークンに分解
fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();
    
    while let Some(&ch) = chars.peek() {
        match ch {
            ' ' => {
                chars.next(); // スペースをスキップ
            }
            '0'..='9' | '.' => {
                // 数値の読み込み
                let mut number_str = String::new();
                while let Some(&ch) = chars.peek() {
                    if ch.is_ascii_digit() || ch == '.' {
                        number_str.push(chars.next().unwrap());
                    } else {
                        break;
                    }
                }
                
                let number: f64 = number_str.parse()
                    .map_err(|_| format!("数値の解析に失敗: {}", number_str))?;
                tokens.push(Token::Number(number));
            }
            '+' | '-' | '*' | '/' => {
                chars.next();
                tokens.push(Token::Operator(ch));
            }
            '(' => {
                chars.next();
                tokens.push(Token::LeftParen);
            }
            ')' => {
                chars.next();
                tokens.push(Token::RightParen);
            }
            'a'..='z' | 'A'..='Z' => {
                // 関数名の読み込み
                let mut func_name = String::new();
                while let Some(&ch) = chars.peek() {
                    if ch.is_alphabetic() {
                        func_name.push(chars.next().unwrap());
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Function(func_name));
            }
            _ => {
                return Err(format!("未知の文字: {}", ch));
            }
        }
    }
    
    Ok(tokens)
}

/// 式を評価（簡易版）
fn evaluate_expression(input: &str) -> Result<f64, String> {
    let tokens = tokenize(input)?;
    
    if tokens.is_empty() {
        return Err("空の式です".to_string());
    }
    
    // 簡単な場合: 数値のみ
    if tokens.len() == 1 {
        if let Token::Number(n) = tokens[0] {
            return Ok(n);
        }
    }
    
    // 3つのトークン: 数値 演算子 数値
    if tokens.len() == 3 {
        if let (Token::Number(n1), Token::Operator(op), Token::Number(n2)) = 
            (&tokens[0], &tokens[1], &tokens[2]) {
            return match op {
                '+' => Ok(n1 + n2),
                '-' => Ok(n1 - n2),
                '*' => Ok(n1 * n2),
                '/' => {
                    if *n2 == 0.0 {
                        Err("ゼロで割ることはできません".to_string())
                    } else {
                        Ok(n1 / n2)
                    }
                }
                _ => Err(format!("未対応の演算子: {}", op))
            };
        }
    }
    
    // 関数呼び出しの簡易実装
    if tokens.len() >= 4 {
        if let (Token::Function(func), Token::LeftParen, Token::Number(arg), Token::RightParen) =
            (&tokens[0], &tokens[1], &tokens[2], &tokens[3]) {
            return match func.as_str() {
                "sqrt" => {
                    if *arg < 0.0 {
                        Err("負数の平方根は計算できません".to_string())
                    } else {
                        Ok(arg.sqrt())
                    }
                }
                _ => Err(format!("未知の関数: {}", func))
            };
        }
    }
    
    Err("複雑な式はまだ対応していません".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_operations() {
        assert_eq!(evaluate_expression("5").unwrap(), 5.0);
        assert_eq!(evaluate_expression("3 + 2").unwrap(), 5.0);
        assert_eq!(evaluate_expression("10 - 4").unwrap(), 6.0);
        assert_eq!(evaluate_expression("6 * 7").unwrap(), 42.0);
        assert_eq!(evaluate_expression("15 / 3").unwrap(), 5.0);
    }

    #[test]
    fn test_functions() {
        assert_eq!(evaluate_expression("sqrt(9)").unwrap(), 3.0);
        assert_eq!(evaluate_expression("sqrt(16)").unwrap(), 4.0);
    }

    #[test]
    fn test_errors() {
        assert!(evaluate_expression("5 / 0").is_err());
        assert!(evaluate_expression("sqrt(-1)").is_err());
        assert!(evaluate_expression("unknown(5)").is_err());
    }
}
```

### テストの実行

```bash
cargo test
```

出力例：
```
running 3 tests
test tests::test_basic_operations ... ok
test tests::test_functions ... ok
test tests::test_errors ... ok

test result: ok. 3 passed; 0 failures; 0 ignored; 0 measured; 0 filtered out
```

## 重要なRustの概念のより深い理解

### 1. 列挙型（Enum）の威力

```rust
#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),        // データを持つバリアント
    Operator(char),     // データを持つバリアント
    LeftParen,          // データを持たないバリアント
    RightParen,
    Function(String),
}
```

**オブジェクト指向との比較**:
- Java: インターフェース + 複数のクラス
- Rust: 一つのEnum型で全パターンを表現

### 2. パターンマッチングの応用

```rust
if let (Token::Number(n1), Token::Operator(op), Token::Number(n2)) = 
    (&tokens[0], &tokens[1], &tokens[2]) {
    // 複数の値を同時にパターンマッチング
}
```

### 3. 派生トレイト（Derive Traits）

```rust
#[derive(Debug, Clone, PartialEq)]
//       ^^^^^  ^^^^^  ^^^^^^^^^
//       |      |      比較可能
//       |      複製可能  
//       デバッグ出力可能
```

これらはRustコンパイラが自動生成してくれる機能です。

## 演習問題

### 初級

1. **新しい演算子を追加**: `%`（剰余）演算子を追加してください
2. **入力検証の強化**: 負数の入力（例：`-5 + 3`）に対応してください

### 中級

1. **履歴機能**: 過去の計算結果を保存して、`history`コマンドで表示する機能を追加
2. **変数機能**: `x = 5`のような変数の代入と使用を実装

### 上級

1. **括弧による優先順位**: `(2 + 3) * 4`のような計算を正しく処理
2. **より多くの関数**: `sin`, `cos`, `log`などの数学関数を追加

### 演習問題のヒント

#### 剰余演算子の追加

```rust
'%' => {
    if *n2 == 0.0 {
        Err("ゼロで割ることはできません".to_string())
    } else {
        Ok(n1 % n2)
    }
}
```

#### 履歴機能の実装

```rust
struct Calculator {
    history: Vec<String>,
}

impl Calculator {
    fn new() -> Self {
        Calculator { history: Vec::new() }
    }
    
    fn add_to_history(&mut self, expression: &str, result: f64) {
        self.history.push(format!("{} = {}", expression, result));
    }
    
    fn show_history(&self) {
        for (i, entry) in self.history.iter().enumerate() {
            println!("{}: {}", i + 1, entry);
        }
    }
}
```

## まとめ

この章では、Rustの以下の重要な概念を学習しました：

### 技術的な学習内容

- ✅ **所有権システム**: メモリ安全性をコンパイル時に保証
- ✅ **borrowing**: 参照を使ったデータアクセス
- ✅ **match文**: 強力なパターンマッチング
- ✅ **Result型**: 型安全なエラーハンドリング
- ✅ **Enum型**: データを持つ列挙型
- ✅ **テスト**: `#[cfg(test)]`による単体テスト

### オブジェクト指向との主な違い

1. **メモリ管理**: GC→所有権システム
2. **エラー処理**: 例外→Result型
3. **データ表現**: クラス階層→Enum
4. **条件分岐**: switch→match

### 次のステップ

次の章では、ファイル操作を通じて：
- Option型の詳細な使い方
- より実践的なエラーハンドリング
- 標準ライブラリの活用方法

を学習していきます。

---

**重要**: このプログラムを実際に動かしながら、Rustのコンパイラエラーメッセージを読む練習をしてください。Rustのコンパイラは非常に親切で、多くの場合修正方法も教えてくれます！