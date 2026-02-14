# Technology Stack

## Architecture

Layered CLI Architecture（CLI / Application / Domain / Infrastructure）を採用する。外部依存は境界層で吸収し、ドメイン層は判定ルールと集約ロジックに集中させる。

## Core Technologies

- **Language**: Rust (stable)
- **Framework**: なし（Rust CLI アプリケーション）
- **Runtime**: ネイティブバイナリ（Cargo 実行）

## Key Libraries

- `bpaf`: CLI 引数解析と入力検証
- `blazediff`: 画像差分計算
- `eyre`, `color-eyre`: エラーレポートと文脈付与
- `tracing`, `tracing-subscriber`: 構造化ロギング
- `colored`: 端末表示の色分け
- `rayon`: 並列実行制御
- `serde`, `serde_json`: JSON 入出力
- `askama`: HTML レポート生成
- `walkdir`: ディレクトリ走査
- `rstest`, `insta`: パラメータ化テスト、スナップショットテスト

## Development Standards

### Type Safety
公開インターフェースは明示的な型で定義し、境界で入力検証を完了させる。外部クレートの型は可能な限り内部モデルへ正規化して扱う。

### Code Quality
`cargo fmt` と `cargo clippy` を継続的に実行し、警告は原則として解消する。責務の混在を避け、層境界を越える依存を明示する。

### Testing
ユニット/統合テストは `rstest` を基本とし、出力契約（JSON、help、HTML 断片）は `insta` で回帰確認する。

## Development Environment

### Required Tools
- Rust toolchain（stable, rustup 管理）
- Cargo
- `cargo-insta`（スナップショット運用時）

### Common Commands
```bash
# Dev: cargo run -- --help
# Build: cargo build
# Test: cargo test
# Lint: cargo clippy --all-targets --all-features
# Format: cargo fmt --all
```

## Key Technical Decisions

- 差分エンジンは `blazediff` を採用し、比較契約は `ImageComparatorService` に閉じ込める
- アプリ境界のエラーは `eyre::Result` で統一し、`WrapErr` で文脈を付与する
- エントリポイントで `color_eyre::install()` を実行し、障害解析性を高める
- ログは `tracing` ベースで実装し、`--verbose` / `--quiet` でレベルを制御する
- 並列結果は最終集約でソートし、再実行時の決定性を担保する

---
_Document standards and patterns, not every dependency_
