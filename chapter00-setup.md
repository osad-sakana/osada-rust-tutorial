# 第0章: 開発環境構築

## 学習目標

この章を完了すると、以下ができるようになります：

- Windows、macOS、LinuxでRust開発環境をセットアップする
- Visual Studio CodeにRust開発用の拡張機能を導入する
- Cargoを使ってプロジェクトの作成・ビルド・実行ができる
- 基本的な開発ツール（rustfmt、clippy）を使える

## なぜRustなのか？

オブジェクト指向プログラマーの皆さんにとって、Rustは最初少し戸惑うかもしれません。しかし、Rustは以下の点で非常に優れた言語です：

### オブジェクト指向との違い

| 特徴 | オブジェクト指向（Java/C#） | Rust |
|------|---------------------------|------|
| メモリ管理 | ガベージコレクション | 所有権システム |
| 継承 | クラス継承 | トレイトによる合成 |
| null参照 | NullPointerException | Option型で安全 |
| エラー処理 | 例外処理 | Result型による明示的処理 |
| 並行性 | スレッドセーフティの責任はプログラマー | コンパイル時に並行性バグを検出 |

### Rustの利点

- **メモリ安全性**: バッファオーバーフローや使用後解放バグが起きない
- **ゼロコスト抽象化**: 高レベルなコードでも実行時コストが少ない
- **並行性**: データ競合をコンパイル時に防ぐ
- **パフォーマンス**: C/C++に匹敵する実行速度

## Rustのインストール

### Windows

#### 方法1: rustupを使う（推奨）

1. [rustup.rs](https://rustup.rs/) にアクセス
2. 「rustup-init.exe」をダウンロードして実行
3. インストーラーの指示に従ってインストール
4. コマンドプロンプトまたはPowerShellを**再起動**
5. 以下のコマンドで確認：

```bash
rustc --version
cargo --version
```

#### 方法2: WSL2を使う（Linux環境が欲しい場合）

WSL2（Windows Subsystem for Linux 2）をインストール済みの場合：

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### macOS

#### Homebrewを使う場合

```bash
brew install rustup-init
rustup-init
```

#### rustupを直接使う場合

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### Linux（Ubuntu/Debian系）

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

#### 必要に応じて追加パッケージをインストール

```bash
sudo apt update
sudo apt install build-essential
```

## 開発エディタの設定

### Visual Studio Code（推奨）

Visual Studio Codeは現在最も人気のあるRust開発エディタです。

#### 1. VS Codeのインストール

[Visual Studio Code公式サイト](https://code.visualstudio.com/)からダウンロードしてインストール

#### 2. 必須拡張機能のインストール

以下の拡張機能をインストールします：

1. **rust-analyzer**（必須）
   - 拡張機能マーケットプレイスで「rust-analyzer」を検索
   - 「rust-analyzer」（by rust-analyzer）をインストール

2. **CodeLLDB**（デバッグ用、推奨）
   - 「CodeLLDB」を検索してインストール

#### 3. VS Codeの設定

`Ctrl+Shift+P`（macOSでは`Cmd+Shift+P`）でコマンドパレットを開き、「Preferences: Open Settings (JSON)」を選択して、以下の設定を追加：

```json
{
    "rust-analyzer.check.command": "clippy",
    "rust-analyzer.imports.granularity.group": "module",
    "rust-analyzer.completion.addCallArgumentSnippets": true,
    "editor.formatOnSave": true,
    "editor.inlayHints.enabled": "on",
    "[rust]": {
        "editor.defaultFormatter": "rust-lang.rust-analyzer",
        "editor.formatOnSave": true
    }
}
```

### 他のエディタオプション

- **IntelliJ IDEA**: IntelliJ Rust プラグイン
- **Vim/Neovim**: rust.vim + coc-rls または native LSP
- **Emacs**: rust-mode + lsp-mode

## Cargoの基本的な使い方

Cargo は Rust のパッケージマネージャー兼ビルドツールです。npm（Node.js）や pip（Python）のような役割を果たします。

### 新しいプロジェクトの作成

```bash
# 新しいバイナリ（実行ファイル）プロジェクトを作成
cargo new hello_world
cd hello_world

# 新しいライブラリプロジェクトを作成
cargo new --lib my_library
```

### プロジェクト構造

```
hello_world/
├── Cargo.toml    # プロジェクト設定ファイル（package.jsonみたいなもの）
├── src/
│   └── main.rs   # メインのソースファイル
└── target/       # ビルド出力（.gitignoreに含める）
```

### 基本的なCargoコマンド

```bash
# プロジェクトをビルド
cargo build

# リリース用にビルド（最適化有効）
cargo build --release

# ビルドして実行
cargo run

# テストを実行
cargo test

# ドキュメントを生成
cargo doc --open

# 構文チェック（ビルドより高速）
cargo check
```

## 最初のRustプログラム

### Hello Worldプログラムの作成

```bash
cargo new hello_rust
cd hello_rust
```

`src/main.rs`を以下のように編集：

```rust
fn main() {
    println!("Hello, Rust world!");
    println!("Rustへようこそ！");
}
```

### 実行

```bash
cargo run
```

出力:
```
Hello, Rust world!
Rustへようこそ！
```

## 開発ツールの紹介

### rustfmt（コードフォーマッター）

コードを統一された形式でフォーマットします：

```bash
# ファイルをフォーマット
cargo fmt

# フォーマットが必要かチェック
cargo fmt -- --check
```

### clippy（リンター）

コードの問題点や改善提案を教えてくれます：

```bash
# clippy でコードを分析
cargo clippy

# より厳しい警告も表示
cargo clippy -- -W clippy::all
```

### cargo-edit（依存関係管理）

外部クレート（ライブラリ）を簡単に追加できます：

```bash
# cargo-editをインストール
cargo install cargo-edit

# 依存関係を追加
cargo add serde
cargo add tokio --features full

# 依存関係を削除
cargo remove serde
```

## よくある問題とトラブルシューティング

### 問題1: "rustc: command not found"

**解決方法**:
- ターミナル/コマンドプロンプトを再起動
- PATHが正しく設定されているか確認：`echo $PATH` (Unix) / `echo %PATH%` (Windows)
- rustup でインストールし直し

### 問題2: "linker `cc` not found" (Linux)

**解決方法**:
```bash
sudo apt install build-essential
```

### 問題3: VS Codeでrust-analyzerが動かない

**解決方法**:
- rust-analyzer拡張機能を再インストール
- VS Codeを再起動
- `Ctrl+Shift+P` → "Developer: Reload Window"

### 問題4: Cargoが遅い

**解決方法**:
- 中国の方: RUSTUP_DIST_SERVER と RUSTUP_UPDATE_ROOT を設定
- プロキシ環境: cargo の HTTP プロキシ設定

## 推奨ディレクトリ構造

学習用にワークスペースを作成することをお勧めします：

```bash
mkdir rust-learning
cd rust-learning

# 各章用のディレクトリを作成
mkdir chapter01-calculator
mkdir chapter02-file-organizer
mkdir chapter03-word-counter
# ... 以下同様
```

## markdownlint-cli2の設定（教科書作成時に使用）

この教科書自体のMarkdownファイルは以下のツールでフォーマットされています：

```bash
# Node.jsがインストール済みの場合
npm install -g markdownlint-cli2

# markdownファイルをチェック
markdownlint-cli2 "**/*.md"

# 自動修正
markdownlint-cli2 --fix "**/*.md"
```

## まとめ

この章では、Rust開発に必要な環境を構築しました：

- ✅ Rustツールチェーン（rustc、cargo、rustfmt、clippy）
- ✅ エディタ（VS Code + rust-analyzer）
- ✅ 基本的なCargoコマンド
- ✅ 最初のHello Worldプログラム

次の章からは、実際にRustのコードを書きながら、所有権システムやmatch文などRustの特徴を学んでいきます。

## 次のステップ

- [第1章: CLI電卓](chapter01-calculator.md) でRustの基本概念を学ぶ
- 公式ドキュメント [The Rust Programming Language](https://doc.rust-lang.org/book/) も参考にする

---

**重要**: 環境構築で分からないことがあれば、遠慮なく調べたり、コミュニティに質問したりしてください。最初の環境構築は重要なステップです！