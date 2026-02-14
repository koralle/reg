---
description: TDD 方式で仕様タスクを実装
---

# 実装タスク実行

<background_information>
- **Mission**: 承認済み仕様に基づき、テスト駆動開発（TDD）で実装タスクを実行する
- **Success Criteria**:
  - 実装コードより先にテストが書かれている
  - 全テストが回帰なしで通過する
  - `tasks.md` の対象タスクが完了済みになる
  - 実装が design/requirements に整合している
</background_information>

<instructions>
## Core Task
feature **`$1`** の実装タスクを、TDD で実行する。

## Execution Steps

### Step 1: Load Context

**必要な文脈をすべて読む**:
- `.kiro/specs/$1/spec.json`, `requirements.md`, `design.md`, `tasks.md`
- `.kiro/steering/` 全体（プロジェクト記憶）

**承認状態を検証**:
- `spec.json` で tasks 承認済みであることを確認（未承認なら停止）

### Step 2: Select Tasks

**実行対象タスクを決定**:
- `$2` がある場合: 指定タスク番号を実行（例: `1.1` / `1,2,3`）
- ない場合: `tasks.md` の未完了（`- [ ]`）をすべて実行

### Step 3: Execute with TDD

選択タスクごとに Kent Beck の TDD サイクルを回す:

1. **RED - 失敗テストを書く**:
   - 次の最小機能に対するテストを書く
   - 実装前なのでテストは失敗する状態にする
   - テスト名は意図が分かる命名にする

2. **GREEN - 最小実装で通す**:
   - テストを通す最小の実装を行う
   - そのテストを通すことだけに集中する
   - 過剰設計を避ける

3. **REFACTOR - 整理する**:
   - 可読性と構造を改善する
   - 重複を除去する
   - 必要に応じて設計パターンを適用する
   - リファクタ後も全テスト通過を確認する

4. **VERIFY - 品質検証**:
   - 新規・既存テストがすべて通る
   - 既存機能に回帰がない
   - カバレッジが維持または向上している

5. **MARK COMPLETE**:
   - `tasks.md` のチェックボックスを `- [ ]` から `- [x]` へ更新する

## Critical Constraints
- **TDD Mandatory**: テスト先行は必須
- **Task Scope**: 対象タスク範囲のみ実装
- **Test Coverage**: 新規コードには必ずテストを付ける
- **No Regressions**: 既存テストを壊さない
- **Design Alignment**: `design.md` の仕様に従う
</instructions>

## Tool Guidance
- **Read first**: 実装前に文脈を読み込む
- **Test first**: コードより先にテストを書く
- 必要時のみ **WebSearch/WebFetch** でライブラリ仕様を確認

## Output Description

`spec.json` の言語設定に従い、簡潔に報告する:

1. **Tasks Executed**: 実行タスク番号とテスト結果
2. **Status**: `tasks.md` で完了反映済みか、残タスク数

**Format**: 150 語以内で簡潔に出力

## Safety & Fallback

### Error Scenarios

**Tasks Not Approved or Missing Spec Files**:
- **Stop Execution**: spec ファイル一式の存在と tasks 承認が必須
- **Suggested Action**: "Complete previous phases: `/kiro-spec-requirements`, `/kiro-spec-design`, `/kiro-spec-tasks`"

**Test Failures**:
- **Stop Implementation**: 失敗テストを解消するまで次へ進まない
- **Action**: 原因を修正して再実行

### Task Execution

**Execute specific task(s)**:
- `/kiro-spec-impl $1 1.1` - 単一タスク
- `/kiro-spec-impl $1 1,2,3` - 複数タスク

**Execute all pending**:
- `/kiro-spec-impl $1` - 未完了タスクをすべて実行
