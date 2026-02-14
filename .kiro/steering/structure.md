# Project Structure

## Organization Philosophy

レイヤード構成を採用し、責務を「入力境界」「ユースケース」「判定ロジック」「外部I/O」に分離する。依存方向は常に外側から内側へ向ける。

## Directory Patterns

### CLI Layer

**Location**: `src/cli/`  
**Purpose**: 引数解析、help 表示、実行モード正規化前の入力検証  
**Example**: `src/cli/args.rs`, `src/cli/parser.rs`

### Application Layer

**Location**: `src/application/`  
**Purpose**: 実行計画、ユースケースオーケストレーション、モード分岐  
**Example**: `src/application/execution_planner.rs`, `src/application/compare_use_case.rs`

### Domain Layer

**Location**: `src/domain/`  
**Purpose**: 差分判定ルール、集約、終了コードポリシー  
**Example**: `src/domain/image_comparator.rs`, `src/domain/exit_code_policy.rs`

### Infrastructure Layer

**Location**: `src/infrastructure/`  
**Purpose**: ファイルシステム、JSON/HTML 出力、外部クレートアダプタ  
**Example**: `src/infrastructure/blazediff_adapter.rs`, `src/infrastructure/json_report_writer.rs`

### Entrypoint

**Location**: `src/main.rs`  
**Purpose**: 初期化（logging/error handler）と実行フロー起動を担当する  
**Example**: `src/main.rs`

### Library Root

**Location**: `src/lib.rs`  
**Purpose**: 使用するモジュールを定義・公開し、`reg::` 経由の参照を提供する  
**Example**: `pub mod application; pub mod cli; pub mod domain; pub mod infrastructure;`

## Naming Conventions

- **Files**: `snake_case.rs`
- **Modules**: `snake_case`
- **Types**: `PascalCase`
- **Functions**: `snake_case`

## Import Organization

```rust
// src/lib.rs
pub mod application;
pub mod cli;
pub mod domain;
pub mod infrastructure;

// src/main.rs (binary)
use reg::application::execution_planner::ExecutionPlanService;

// モジュール内部
use crate::domain::exit_code_policy::ExitCodePolicy;
use super::shared::ResultItem;
```

**Path Aliases**:
- `reg::`: `main.rs` などバイナリ側から参照する優先パス
- `crate::`: ライブラリ内部でクレートルート起点に参照するパス
- `super::`: ライブラリ内部で親モジュール起点に参照する相対パス

## Code Organization Principles

- Domain 層は外部クレートへ直接依存しない（必要な場合はアダプタ経由）
- 外部型は境界で内部モデルに変換する
- エラーはドメインで分類し、アプリ境界で `eyre` に集約する
- ログはユースケース単位で span を作成し、イベントは構造化して記録する
- `lib.rs` はモジュール公開境界として維持し、`main.rs` からは `reg::` 参照を優先する
- 新規ファイル追加時は既存パターンに従い、層の責務を横断しない

---
_Document patterns, not file trees. New files following patterns shouldn't require updates_
