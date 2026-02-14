# Design Document

## Overview

本機能は、ビジュアルリグレッション比較を行う Rust 製 CLI を提供する。目的は、差分検出、結果分類、レポート生成、CI での判定を一貫した契約で実現することである。

対象ユーザーは、フロントエンド開発者、QA 担当者、CI 運用担当者である。主な利用形態は、ローカル比較、ベースライン更新、JSON からのレポート再生成である。

現状のリポジトリは初期実装段階であり、既存アーキテクチャ上の制約は限定的である。`.kiro/steering/` が未配置のため、本設計では要件と調査結果を基準に責務境界を定義する。

### Goals

- 1.1-1.4 を満たす CLI 入力契約と実行結果サマリを提供する。
- 2.1-2.4 を満たす閾値ベースの差分判定を型安全に提供する。
- 3.1-3.4, 4.1-4.4, 5.1-5.4 を満たす出力モードと終了コード制御を提供する。
- 6.1-6.4 を満たす並列実行と再現可能な出力順を提供する。

### Non-Goals

- GUI アプリケーションの提供。
- クラウドストレージ連携やリモート実行。
- 差分検知アルゴリズムの機械学習化。

## Architecture

### Existing Architecture Analysis

- 既存コードは `src/main.rs` の最小構成のみで、継承すべき内部境界は存在しない。
- 新規機能として層分離を導入し、CLI 境界とドメイン境界を明確化する。

### Architecture Pattern & Boundary Map

```mermaid
graph TB
    User --> CliParser
    CliParser --> ExecutionPlanner
    ExecutionPlanner --> InputCatalogService
    ExecutionPlanner --> ComparisonOrchestrator
    ExecutionPlanner --> BaselineUpdater
    ExecutionPlanner --> ReportOnlyGenerator
    ComparisonOrchestrator --> ImageComparator
    ComparisonOrchestrator --> ResultAggregator
    ResultAggregator --> JsonReportWriter
    ResultAggregator --> HtmlReportWriter
    ResultAggregator --> ExitCodePolicy
    InputCatalogService --> FileSystemGateway
    JsonReportWriter --> FileSystemGateway
    HtmlReportWriter --> FileSystemGateway
```

**Architecture Integration**:
- Selected pattern: Layered CLI Application。CLI 層、Application 層、Domain 層、Infrastructure 層に責務を分離し、単一責任を維持する。
- Domain boundaries: 入力正規化、比較判定、集約出力、終了コード判定を分離する。
- Existing patterns preserved: 既存パターンは未定義のため、Rust で一般的な型駆動設計を採用する。
- New components rationale: 実行モードの分岐と並列比較を分離し、実装時の競合を防ぐ。
- Steering compliance: `.kiro/steering/` が未配置のため、`research.md` の判断根拠を本書にも明示する。

### Technology Stack & Alignment


| Layer | Choice / Version | Role in Feature | Notes |
|-------|------------------|-----------------|-------|
| Frontend / CLI | Rust + `bpaf 0.9.x`, `colored 3.x` | CLI 契約、引数検証、help 出力、ターミナル文字装飾 | 可読性を高める表示スタイルを統一 |
| Backend / Services | Rust domain services | 比較実行、モード制御、集約 | 差分計算は `blazediff` アダプタ経由 |
| Data / Storage | `serde 1.x` + `serde_json 1.0.x` | JSON レポートの直列化 | 型付きスキーマで互換性管理 |
| Quality / Testing | `rstest 0.25.x`, `insta 1.46.x` | パラメータ化テスト、フィクスチャ管理、スナップショット検証 | 出力契約の回帰確認を効率化 |
| Observability | `tracing 0.1.x`, `tracing-subscriber 0.3.x` | 構造化ログ、ログレベル制御、出力整形 | `--verbose` / `--quiet` と連動 |
| Messaging / Events | N/A | 非同期メッセージングなし | 適用外 |
| Infrastructure / Runtime | `blazediff 3.3.x`, `rayon 1.11.x`, `walkdir 2.5.x`, `askama 0.15.x`, `eyre 0.6.x`, `color-eyre 0.6.x` | 画像差分計算、並列実行、ディレクトリ走査、HTML 出力、エラーレポート | 差分ライブラリはアダプタ越しに利用 |


## System Flows

```mermaid
sequenceDiagram
    participant U as User
    participant C as CliParser
    participant P as ExecutionPlanner
    participant O as ComparisonOrchestrator
    participant A as ResultAggregator
    participant R as ReportWriters
    participant E as ExitCodePolicy

    U->>C: execute command
    C->>P: validated options
    P->>O: compare mode request
    O->>A: item results
    A->>R: normalized report model
    A->>E: summary and flags
    E-->>U: process exit code
```

比較フローでは、`ResultAggregator` を単一の集約点にすることで、並列実行時でも同一入力に対して同一の出力順を保証する。

```mermaid
flowchart TB
    Start --> Parse
    Parse --> ModeCheck
    ModeCheck -->|compare| CompareFlow
    ModeCheck -->|update| UpdateFlow
    ModeCheck -->|from json| ReportFlow
    CompareFlow --> ExitEval
    UpdateFlow --> ExitEval
    ReportFlow --> ExitEval
    ExitEval --> End
```

### State Machine

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> ParseArgs: CLI 実行
    ParseArgs --> ValidateInput: 引数解析成功
    ParseArgs --> ExitError: 引数解析失敗

    ValidateInput --> SelectMode: 入力検証成功
    ValidateInput --> ExitError: 入力検証失敗

    SelectMode --> CompareMode: mode=compare
    SelectMode --> UpdateMode: mode=update
    SelectMode --> ReportOnlyMode: mode=from-json

    CompareMode --> AggregateResults: 比較完了
    UpdateMode --> AggregateResults: 更新完了
    ReportOnlyMode --> AggregateResults: 生成完了

    AggregateResults --> WriteArtifacts: 集約完了
    WriteArtifacts --> EvaluateExitCode: 出力成功
    WriteArtifacts --> ExitError: 出力失敗

    EvaluateExitCode --> ExitSuccess: 成功条件
    EvaluateExitCode --> ExitFailure: 失敗条件

    ExitSuccess --> [*]
    ExitFailure --> [*]
    ExitError --> [*]
```

## Requirements Traceability

| Requirement | Summary | Components | Interfaces | Flows |
|-------------|---------|------------|------------|-------|
| 1.1 | 比較入力で実行開始 | CliParser, ExecutionPlanner, ComparisonOrchestrator | CliCommandService, CompareUseCase | Sequence |
| 1.2 | 画像ごとの pass fail 判定 | ImageComparator, ResultAggregator | ImageComparatorService | Sequence |
| 1.3 | 入力ディレクトリエラー終了 | CliParser, InputCatalogService | CliCommandService | Process |
| 1.4 | 件数サマリ出力 | ResultAggregator | ResultSummaryView | Sequence |
| 2.1 | matching threshold 適用 | ExecutionPlanner, ImageComparator | ThresholdPolicy | Sequence |
| 2.2 | rate pixel 閾値判定 | ImageComparator | ThresholdPolicy | Sequence |
| 2.3 | pixel 優先規則 | ThresholdPolicy | ThresholdPolicy | Sequence |
| 2.4 | 閾値範囲検証 | CliParser, ExecutionPlanner | CliCommandService | Process |
| 3.1 | 結果分類生成 | ResultAggregator | ResultClassificationService | Sequence |
| 3.2 | JSON 出力 | JsonReportWriter | JsonReportContract | Sequence |
| 3.3 | HTML 出力 | HtmlReportWriter | HtmlReportContract | Sequence |
| 3.4 | 出力失敗エラー | JsonReportWriter, HtmlReportWriter, ExitCodePolicy | ReportWriterService | Process |
| 4.1 | update で expected 更新 | BaselineUpdater | UpdateUseCase | Process |
| 4.2 | 非 update で expected 不変 | ExecutionPlanner, BaselineUpdater | UpdateUseCase | Process |
| 4.3 | from json レポート生成 | ReportOnlyGenerator | ReportOnlyUseCase | Process |
| 4.4 | 不正 json エラー | ReportOnlyGenerator, ExitCodePolicy | ReportOnlyUseCase | Process |
| 5.1 | 差分時の非0終了 | ExitCodePolicy | ExitCodeService | Sequence |
| 5.2 | ignore change 時の成功終了 | ExitCodePolicy | ExitCodeService | Sequence |
| 5.3 | extended errors 判定 | ExitCodePolicy, ResultAggregator | ExitCodeService | Sequence |
| 5.4 | 機械判定可能な失敗要因 | ResultAggregator, JsonReportWriter | JsonReportContract | Sequence |
| 6.1 | concurrency 適用 | ComparisonOrchestrator | CompareUseCase | Sequence |
| 6.2 | 並列中の欠落防止 | ComparisonOrchestrator, ResultAggregator | CompareUseCase | Sequence |
| 6.3 | 再実行時の同一分類 | ResultAggregator, ExitCodePolicy | ResultClassificationService | Sequence |
| 6.4 | help と利用例提示 | CliParser | CliCommandService | Process |

## Components & Interface Contracts

| Component | Domain/Layer | Intent | Req Coverage | Key Dependencies (P0/P1) | Contracts |
|-----------|--------------|--------|--------------|--------------------------|-----------|
| CliParser | CLI | 入力を型付きコマンドに正規化 | 1.1, 1.3, 2.4, 6.4 | bpaf P0 | Service |
| ExecutionPlanner | Application | 実行モード選択と前提条件の検証 | 1.1, 4.2, 4.3 | CliParser P0 | Service State |
| InputCatalogService | Infra | ディレクトリ走査と比較カタログ生成 | 1.1, 1.3, 3.1, 5.3 | walkdir P0 | Service |
| ComparisonOrchestrator | Application | 並列比較の制御 | 1.2, 6.1, 6.2 | rayon P0, ImageComparator P0 | Service |
| ImageComparator | Domain | 閾値適用と差分判定 | 2.1, 2.2, 2.3 | blazediff P0 | Service |
| ResultAggregator | Domain | 分類集約と順序正規化 | 1.4, 3.1, 5.4, 6.3 | ComparisonOrchestrator P0 | Service State |
| JsonReportWriter | Infra | JSON レポート出力 | 3.2, 3.4 | serde_json P0 | Service API |
| HtmlReportWriter | Infra | HTML レポート出力 | 3.3, 3.4 | askama P1 | Service |
| BaselineUpdater | Application | update モード更新 | 4.1, 4.2 | FileSystemGateway P0 | Service Batch |
| ReportOnlyGenerator | Application | JSON からレポート再生成 | 4.3, 4.4 | JsonReportReader P0 | Service |
| ExitCodePolicy | Domain | 終了コード決定 | 5.1, 5.2, 5.3 | ResultAggregator P0 | Service |

### CLI Layer

#### CliParser

| Field | Detail |
|-------|--------|
| Intent | コマンド引数を `CliCommand` に変換し、不正入力を遮断する |
| Requirements | 1.1, 1.3, 2.4, 6.4 |

**Responsibilities & Constraints**
- 必須引数、モードの排他条件、閾値の範囲を検証する。
- 検証済み以外は下流に渡さない。

**Dependencies**
- External: `bpaf` — パースと help 出力 (P0)
- External: `colored` — 重要メッセージと結果分類の色分け表示 (P1)

**Contracts**: Service [x] / API [ ] / Event [ ] / Batch [ ] / State [ ]

##### Service Interface
```rust
pub trait CliCommandService {
    fn parse(args: Vec<String>) -> Result<CliCommand, CliInputError>;
    fn render_help() -> String;
}
```
- Preconditions: `args` は UTF-8 の文字列列である。
- Postconditions: 成功時は検証済みの `CliCommand` を返す。
- Invariants: 閾値は定義済みの範囲内に収まる。

### Application Layer

#### ExecutionPlanner

| Field | Detail |
|-------|--------|
| Intent | `ExecutionMode` を決定し、対応するユースケースへ委譲する |
| Requirements | 1.1, 4.2, 4.3 |

**Dependencies**
- Inbound: CliParser — 検証済みの入力 (P0)
- Outbound: ComparisonOrchestrator, BaselineUpdater, ReportOnlyGenerator — 実行処理の委譲 (P0)

**Contracts**: Service [x] / API [ ] / Event [ ] / Batch [ ] / State [x]

##### Service Interface
```rust
pub trait ExecutionPlanService {
    fn build(command: CliCommand) -> Result<ExecutionPlan, PlanError>;
}
```

#### ComparisonOrchestrator

| Field | Detail |
|-------|--------|
| Intent | `concurrency` を適用して比較ジョブを実行する |
| Requirements | 1.2, 6.1, 6.2 |

**Dependencies**
- Inbound: ExecutionPlanner (P0)
- Outbound: InputCatalogService, ImageComparator, ResultAggregator (P0)
- External: `rayon` (P0)

**Contracts**: Service [x] / API [ ] / Event [ ] / Batch [ ] / State [ ]

##### Service Interface
```rust
pub trait CompareUseCase {
    fn run(plan: ComparePlan) -> Result<ComparisonBatchResult, CompareError>;
}
```

#### BaselineUpdater

| Field | Detail |
|-------|--------|
| Intent | update モード時に expected を更新する |
| Requirements | 4.1, 4.2 |

**Contracts**: Service [x] / API [ ] / Event [ ] / Batch [x] / State [ ]

##### Batch / Job Contract
- Trigger: `ExecutionMode::Update`
- Input / validation: actual と expected のパス整合性を検証
- Output / destination: expected への更新結果
- Idempotency & recovery: 同一入力で再実行しても最終状態が変わらない

#### ReportOnlyGenerator

| Field | Detail |
|-------|--------|
| Intent | JSON 入力からレポートのみ再生成する |
| Requirements | 4.3, 4.4 |

**Contracts**: Service [x] / API [ ] / Event [ ] / Batch [ ] / State [ ]

##### Service Interface
```rust
pub trait ReportOnlyUseCase {
    fn run(input: ReportInput) -> Result<ReportArtifacts, ReportOnlyError>;
}
```

### Catalog Contract

#### InputCatalogService

| Field | Detail |
|-------|--------|
| Intent | 比較対象を `Paired` / `NewOnly` / `DeletedOnly` に分類したカタログを生成する |
| Requirements | 1.1, 1.3, 3.1, 5.3 |

**Dependencies**
- External: `walkdir` — 入力ディレクトリの走査 (P0)

**Contracts**: Service [x] / API [ ] / Event [ ] / Batch [ ] / State [ ]

##### Service Interface
```rust
pub enum CatalogEntryKind {
    Paired,
    NewOnly,
    DeletedOnly,
}

pub struct CatalogEntry {
    pub relative_path: std::path::PathBuf,
    pub kind: CatalogEntryKind,
    pub actual_path: Option<std::path::PathBuf>,
    pub expected_path: Option<std::path::PathBuf>,
}

pub trait InputCatalogService {
    fn collect(input: CompareInput) -> Result<Vec<CatalogEntry>, CatalogError>;
}
```
- Invariants: `Paired` は `actual_path` と `expected_path` の両方を持つ。
- Invariants: `NewOnly` は `actual_path` のみ、`DeletedOnly` は `expected_path` のみを持つ。

### Domain Layer

#### ImageComparator

| Field | Detail |
|-------|--------|
| Intent | 画像ペアに閾値を適用し、分類前の判定結果を返す |
| Requirements | 2.1, 2.2, 2.3 |

**Dependencies**
- External: `blazediff` — 差分計算と差分画像生成 (P0)

**Integration Notes**
- `ImageComparator` は `blazediff` の API を直接公開せず、`ImageDiffResult` に正規化して返す。
- `blazediff` 固有オプションは `ThresholdPolicy` へ変換して適用する。

**Contracts**: Service [x] / API [ ] / Event [ ] / Batch [ ] / State [ ]

##### Service Interface
```rust
pub trait ImageComparatorService {
    fn compare(pair: ImagePair, policy: ThresholdPolicy) -> Result<ImageDiffResult, CompareError>;
}
```

#### ResultAggregator

| Field | Detail |
|-------|--------|
| Intent | 各アイテムの結果を分類集約し、順序を正規化する |
| Requirements | 1.4, 3.1, 5.4, 6.3 |

**Contracts**: Service [x] / API [ ] / Event [ ] / Batch [ ] / State [x]

##### State Management
- State model: `RunSummary { passed failed new deleted errors }`
- Persistence & consistency: 実行単位でメモリ集約し、出力前に結果を確定する
- Concurrency strategy: 書き込みは集約フェーズの単一箇所に限定する

#### ExitCodePolicy

| Field | Detail |
|-------|--------|
| Intent | フラグ設定と集約結果から終了コードを決定する |
| Requirements | 5.1, 5.2, 5.3 |

**Contracts**: Service [x] / API [ ] / Event [ ] / Batch [ ] / State [ ]

##### Service Interface
```rust
pub trait ExitCodeService {
    fn evaluate(summary: RunSummary, policy: ExitPolicy) -> ProcessExit;
}
```

##### Exit Code Mapping
| Condition | exit_code | reason_code | Traceability |
|-----------|-----------|-------------|--------------|
| 正常完了 | 0 | `OK` | 5.1, 5.2 |
| 差分検出かつ `ignore-change=false` | 10 | `DIFF_DETECTED` | 5.1 |
| `extended-errors=true` かつ `new/deleted` 検出 | 11 | `EXTENDED_DIFF_DETECTED` | 5.3 |
| CLI 入力不正 | 20 | `INVALID_INPUT` | 1.3, 2.4 |
| レポート出力失敗 | 30 | `REPORT_WRITE_FAILED` | 3.4 |
| 実行時システムエラー | 40 | `RUNTIME_ERROR` | 5.4 |

`ProcessExit` は `exit_code` と `reason_code` を必ず同時に返し、標準出力サマリと JSON の両方で同一値を使用する。

### Infrastructure Layer

#### JsonReportWriter

| Field | Detail |
|-------|--------|
| Intent | 集約結果を JSON スキーマへ直列化して保存する |
| Requirements | 3.2, 3.4, 5.4 |

**Dependencies**
- External: `serde`, `serde_json` (P0)

**Contracts**: Service [x] / API [x] / Event [ ] / Batch [ ] / State [ ]

##### API Contract
| Method | Endpoint | Request | Response | Errors |
|--------|----------|---------|----------|--------|
| write | file path | JsonReportModel | unit | io, serialization |

#### HtmlReportWriter

| Field | Detail |
|-------|--------|
| Intent | 集約結果を HTML として可視化して出力する |
| Requirements | 3.3, 3.4 |

**Dependencies**
- External: `askama` (P1)

**Contracts**: Service [x] / API [ ] / Event [ ] / Batch [ ] / State [ ]

##### Service Interface
```rust
pub trait HtmlReportContract {
    fn render(model: HtmlReportModel) -> Result<String, ReportRenderError>;
    fn write(path: &std::path::Path, html: &str) -> Result<(), ReportWriteError>;
}
```

## Data Models

### Domain Model
- Aggregate: `RunResultAggregate`
- Entities: `ImagePair`, `ImageDiffResult`, `RunSummary`
- Value Objects: `ThresholdPolicy`, `ExitPolicy`, `ExecutionMode`
- Invariants:
  - `threshold_pixel` が指定された場合は `threshold_rate` より優先する。
  - 集約後の分類件数の合計は入力件数と一致する。

### Logical Data Model
- `RunResultEnvelope`
  - `exit_code: i32`
  - `reason_code: ReasonCode`
  - `summary: RunSummary`
- `RunSummary`
  - `passed_items: Vec<PathBuf>`
  - `failed_items: Vec<PathBuf>`
  - `new_items: Vec<PathBuf>`
  - `deleted_items: Vec<PathBuf>`
  - `errors: Vec<ItemError>`
- `CatalogEntry`
  - `relative_path: PathBuf`
  - `kind: CatalogEntryKind` (`Paired` / `NewOnly` / `DeletedOnly`)
  - `actual_path: Option<PathBuf>`
  - `expected_path: Option<PathBuf>`
- `ThresholdPolicy`
  - `matching_threshold: f32`
  - `threshold_rate: Option<f32>`
  - `threshold_pixel: Option<u64>`

### Data Contracts & Integration
- JSON 出力は型付き `JsonReportModel` で生成し、項目名を固定化する。
- from json モードは同一 `JsonReportModel` を入力契約として利用する。
- `CatalogEntryKind` と結果分類の対応は固定する（`Paired`→`passed/failed`, `NewOnly`→`new`, `DeletedOnly`→`deleted`）。
- `JsonReportModel` は `exit_code` と `reason_code` を必須項目として持つ。

## Error Handling

### Error Strategy
- Fail Fast: CLI 入力、パスの存在、閾値範囲を実行前に検証する。
- Deterministic Output: エラーが発生しても、分類済み情報を可能な範囲で保持する。
- Domain Error Types: `CliInputError`, `CompareError`, `ReportError`, `PlanError` を境界別に維持する。
- Error Boundary Rule: ドメイン層とアプリケーション層は型付きエラーを維持し、`main.rs` の境界でのみ `eyre::Report` に変換する。
- Report Policy: アプリケーション境界では `eyre::Result` を採用し、`WrapErr` で文脈情報を付与する。
- Handler Policy: エントリポイントで `color_eyre::install()` を初期化し、開発時の可読性と障害解析性を高める。

### Error Categories and Responses
- User Errors: 引数不足、閾値不正、ファイル未存在は説明付きで非0終了とする。
- System Errors: 画像読込失敗、書き込み失敗は対象パス付きで非0終了とする。
- Business Logic Errors: from json の不正形式は構造エラーとして扱う。

### Monitoring
- 実行単位で `RunSummary` を必ず標準出力へ出力する。
- JSON レポートに失敗理由コードを含め、CI で機械判定できるようにする。
- 対話利用時の標準出力は `colored` による色分けを適用し、CI ログでは色情報の無効化を可能にする。

### Logging Strategy
- 構造化ロギングは `tracing` と `tracing-subscriber` を採用する。
- ログレベルは `--verbose` / `--quiet` によって制御する。
- 既定レベルは `info` とし、`--verbose` は `debug`、`--quiet` は `warn` を適用する。
- `--verbose` と `--quiet` を同時指定した場合は入力エラーとして扱う。
- CI 実行時は色付きログを無効化し、機械解析しやすいフォーマットを優先する。

## Testing Strategy

### Test Framework Policy
- テストフレームワークは `rstest` を採用する。
- 閾値、終了コード、モード分岐は `#[rstest]` のパラメータ化テストで網羅する。
- 入出力を伴う検証は fixture を共通化し、再利用可能なテストデータセットで運用する。
- スナップショットテストが有効な領域（JSON レポート、help 出力、HTML 断片）には `insta` を採用する。
- スナップショット更新は `cargo insta review` でレビューし、CI では差分のみ検出する運用とする。

### Unit Tests
- CLI 入力正規化と閾値バリデーション。
- `ThresholdPolicy` の優先規則。
- `ExitCodePolicy` の分岐網羅。
- `ResultAggregator` の並列結果正規化。
- シリアライズ結果の安定性確認（`insta::assert_json_snapshot!`）。

### Integration Tests
- compare モードでの E2E 比較。
- update モードで expected 更新。
- from json モードで比較が実行されないことの確認。
- JSON と HTML の同時出力整合性。
- CLI help と代表的レポート出力の回帰確認（`insta` スナップショット）。

### Performance/Load
- `concurrency` を変えたスループット比較。
- 大量画像でのメモリ上限と時間計測。

## Security Considerations
- パスは実在確認と正規化を行い、意図しない上位ディレクトリ操作を防ぐ。
- HTML レポートはテンプレート自動エスケープを使用する。

## Performance & Scalability
- 既定並列度は CPU コア数基準とし、ユーザー指定を優先する。
- 出力の決定性を優先し、最終集約時にソートを実施する。
