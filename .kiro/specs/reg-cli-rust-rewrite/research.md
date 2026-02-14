# Research & Design Decisions

## Summary
- **Feature**: `reg-cli-rust-rewrite`
- **Discovery Scope**: New Feature
- **Key Findings**:
  - 画像差分エンジンは `blazediff 3.3.x` を採用し、性能と知覚差分の両立を図る。
  - CLI は `bpaf 0.9.x` を採用し、モード排他と値検証を境界で完結させる。
  - ターミナル表示の色付けには `colored 3.x` を採用し、結果の視認性を向上させる。
  - エラーハンドリングは `eyre 0.6.x` と `color-eyre 0.6.x` を採用し、文脈付きレポートを統一する。
  - 実行ログは `tracing` / `tracing-subscriber` による構造化ロギングを採用し、`--verbose` / `--quiet` でレベル制御する。
  - テストフレームワークは `rstest 0.25.x` を採用し、分岐網羅をパラメータ化テストで管理する。
  - スナップショットテストが有効な領域には `insta 1.46.x` を採用し、出力契約の回帰検証を効率化する。
  - 並列比較は `rayon 1.11.x` を使い、最終集約で順序正規化して再現性を担保する。

## Research Log

### 1) 画像比較基盤
- **Context**: Requirement 1, 2, 6
- **Sources Consulted**:
  - https://docs.rs/blazediff/latest/blazediff/
  - https://crates.io/crates/blazediff
- **Findings**:
  - `blazediff` は 2-pass block 最適化と SIMD 対応を備えた差分処理を提供する。
  - YIQ ベースの知覚差分と AA 検出オプションを提供し、判定品質の調整余地がある。
  - ドキュメントカバレッジが高くはないため、導入時はラッパー層で契約を固定する必要がある。
- **Implications**:
  - 差分計算は `blazediff` を採用し、`ImageComparator` はアダプタ経由で呼び出す。
  - 将来の差し替えに備えて、判定契約は `ImageComparatorService` に閉じ込める。

### 2) CLI 契約と入力検証
- **Context**: Requirement 1, 4, 5
- **Sources Consulted**:
  - https://docs.rs/bpaf/latest/bpaf/
  - https://github.com/reg-viz/reg-cli
- **Findings**:
  - `bpaf` の derive / combinator で、必須値、排他条件、値検証を明示できる。
  - 既存 reg-cli の主要オプション群（update/from json/ignoreChange/extendedErrors/閾値）を維持対象とする。
- **Implications**:
  - `CliCommand` と `ExecutionMode` を分離し、下流は正規化済み入力のみを扱う。

### 3) 並列実行と出力整合性
- **Context**: Requirement 3, 5, 6
- **Sources Consulted**:
  - https://docs.rs/rayon/latest/rayon/
  - https://docs.rs/serde_json/latest/serde_json/
  - https://docs.rs/walkdir/latest/walkdir/
- **Findings**:
  - `rayon::ThreadPoolBuilder` で `concurrency` 制御が可能。
  - 並列結果は順序が揺れるため、最終集約でのソートが必須。
  - `serde_json` により機械可読な出力契約を固定化しやすい。
- **Implications**:
  - 比較処理は並列化し、出力は `ResultAggregator` で単一点集約する。

### 4) エラーハンドリングの統一
- **Context**: Requirement 1.3, 3.4, 4.4, 5.4
- **Sources Consulted**:
  - https://github.com/eyre-rs/eyre
  - https://docs.rs/color-eyre/latest/color_eyre/
- **Findings**:
  - `eyre` はアプリケーション向けの `Report` 型と `WrapErr` による文脈付与を提供する。
  - `color-eyre` は panic / error レポートを整形し、`tracing` と併用した解析性を高める。
- **Implications**:
  - 公開戻り値は `eyre::Result` を基本とし、境界ごとの文脈を `WrapErr` で追加する。
  - エントリポイントで `color_eyre::install()` を初期化し、レポート表示を統一する。

### 5) テスト設計の標準化
- **Context**: Requirement 2.1-2.4, 5.1-5.4, 6.3
- **Sources Consulted**:
  - https://crates.io/crates/rstest
- **Findings**:
  - `rstest` はパラメータ化テストと fixture を組み合わせて、分岐テストの重複を抑えられる。
  - 閾値境界値、終了コード判定、モード分岐に対してケース列挙がしやすい。
- **Implications**:
  - Unit/Integration テストは `rstest` 前提で構成し、回帰ケースを追加しやすい形に揃える。

### 6) スナップショットテストの適用余地
- **Context**: Requirement 1.4, 3.2, 3.3, 6.4
- **Sources Consulted**:
  - https://docs.rs/insta/latest/insta/
  - https://crates.io/crates/insta
- **Findings**:
  - `insta` は JSON/Debug/文字列出力に対するスナップショット検証を提供する。
  - `cargo insta review` を使うことで、差分レビューの運用を標準化できる。
- **Implications**:
  - 出力契約（JSON、help、HTML 断片）の回帰テストには `insta` を優先適用する。

### 7) ターミナル表示の可読性
- **Context**: Requirement 1.4, 3.1, 6.4
- **Sources Consulted**:
  - https://crates.io/crates/colored
- **Findings**:
  - `colored` により、標準出力の結果分類を色で明確に区別できる。
  - ローカル実行時の可読性向上に有効で、ログ判読の速度を改善できる。
- **Implications**:
  - 出力層で色付けを適用し、CI 実行では色情報を無効化できる設計とする。

### 8) 構造化ロギングとレベル設計
- **Context**: Requirement 1.4, 5.4, 6.4
- **Sources Consulted**:
  - https://crates.io/crates/tracing
  - https://crates.io/crates/tracing-subscriber
- **Findings**:
  - `tracing` は span/event ベースで、処理単位の構造化ログを表現しやすい。
  - `tracing-subscriber` でレベルフィルタと出力フォーマットを実行時に制御できる。
  - CLI フラグ連動では `--verbose` / `--quiet` の排他制約を明示する必要がある。
- **Implications**:
  - 既定ログレベルは `info`、`--verbose` は `debug`、`--quiet` は `warn` とする。
  - CI では色情報を無効化し、安定したテキストログを出力する。

## Architecture Pattern Evaluation

| Option | Description | Strengths | Risks / Limitations | Notes |
|--------|-------------|-----------|---------------------|-------|
| Layered CLI Application | CLI / Application / Domain / Infra を分離 | 明確で実装分担しやすい | 層間 DTO が増える | 採用 |
| Hexagonal Architecture | Port/Adapter で境界抽象化 | テスト容易性が高い | 初期コストが高い | 将来拡張候補 |
| Monolithic Script Style | 単一モジュール集中 | 初速が速い | 要件増加で保守性低下 | 不採用 |

## Design Decisions

### Decision: 差分エンジンに blazediff を採用
- **Context**: 閾値要件を満たしつつ、比較性能と判定品質を確保するため。
- **Alternatives Considered**:
  1. `blazediff` を採用
  2. `image` ベースで内製
  3. 他の比較クレートを採用
- **Selected Approach**: `blazediff` を差分計算に採用し、`ImageComparator` から呼び出す。
- **Rationale**: 高速化機構と知覚差分指標が要件に適合し、初期実装の速度も確保できる。
- **Trade-offs**: 外部依存が増えるため、公開 API 変化への備えが必要になる。
- **Follow-up**: ゴールデン画像で既存運用との判定差を回帰確認する。

### Decision: 実行モードを列挙型に正規化
- **Context**: compare / update / from-json の分岐を安全化するため。
- **Alternatives Considered**:
  1. フラグ組み合わせを逐次判定
  2. 先に `ExecutionMode` を確定
- **Selected Approach**: CLI 直後に `ExecutionMode` へ正規化する。
- **Rationale**: 不正組み合わせを早期に排除できる。
- **Trade-offs**: 変換処理は増えるが、下流分岐は単純化される。
- **Follow-up**: モード組み合わせの統合テストを追加する。

### Decision: 集約を単一点に固定
- **Context**: 並列処理と再現性を両立するため。
- **Alternatives Considered**:
  1. 各ワーカーが直接出力
  2. 集約層で整列して出力
- **Selected Approach**: `ResultAggregator` を唯一の出力入口とする。
- **Rationale**: 競合回避と出力の決定性を同時に満たせる。
- **Trade-offs**: 集約時のメモリ使用は増える。
- **Follow-up**: 大規模入力でメモリ上限を検証する。

## Risks & Mitigations
- 形式差異によるデコード失敗の偏り — サポート形式を明示し、失敗をファイル単位で記録する。
- 過大な `concurrency` 指定による性能劣化 — 範囲検証と既定値を定義する。
- 既存 reg-cli との差異が運用ノイズ化 — ゴールデンデータで回帰確認を継続する。
- `.kiro/steering/` 未配置による設計規範不足 — 設計書に判断根拠を明記し、レビューで補完する。

## References
- [reg-cli README](https://github.com/reg-viz/reg-cli) — 既存利用モデルの確認
- [bpaf docs](https://docs.rs/bpaf/latest/bpaf/) — CLI 契約設計
- [blazediff docs](https://docs.rs/blazediff/latest/blazediff/) — 画像差分計算
- [rayon docs](https://docs.rs/rayon/latest/rayon/) — 並列実行
- [serde_json docs](https://docs.rs/serde_json/latest/serde_json/) — JSON 出力
- [walkdir docs](https://docs.rs/walkdir/latest/walkdir/) — ディレクトリ走査
- [askama docs](https://docs.rs/askama/latest/askama/) — HTML レポート
- [eyre repository](https://github.com/eyre-rs/eyre) — アプリケーション向けエラーハンドリング
- [color-eyre docs](https://docs.rs/color-eyre/latest/color_eyre/) — 高可読なエラーレポート
- [rstest crate](https://crates.io/crates/rstest) — テストフレームワーク
- [insta docs](https://docs.rs/insta/latest/insta/) — スナップショットテスト
- [colored crate](https://crates.io/crates/colored) — ターミナル文字装飾
- [tracing crate](https://crates.io/crates/tracing) — 構造化ロギング
- [tracing-subscriber crate](https://crates.io/crates/tracing-subscriber) — ログ購読とレベル制御
