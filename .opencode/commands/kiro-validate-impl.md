---
description: 実装が要件・設計・タスクに整合しているか検証
---

# 実装検証

<background_information>
- **Mission**: 実装が承認済み requirements/design/tasks に整合しているかを検証する
- **Success Criteria**:
  - 対象タスクが完了として記録されている
  - 実装機能に対するテストが存在し、通過している
  - 要件トレーサビリティ（EARS 要件）を確認できる
  - 設計構造が実装に反映されている
  - 既存機能に回帰がない
</background_information>

<instructions>
## Core Task
承認済み仕様をもとに、feature と task の実装妥当性を検証する。

## Execution Steps

### 1. Detect Validation Target

**引数なし**（`$1` が空）:
- 会話履歴から `/kiro-spec-impl <feature> [tasks]` を抽出
- feature 名とタスク番号を集約
- feature ごとに実装済みタスクをまとめて報告（例: `user-auth: 1.1, 1.2, 1.3`）
- 履歴がなければ `.kiro/specs/` を走査し、`[x]` の完了タスクがある feature を検出

**feature のみ指定**（`$1` あり、`$2` なし）:
- 指定 feature を対象にする
- `.kiro/specs/$1/tasks.md` の `[x]` タスクをすべて検証

**feature と tasks 指定**（`$1`, `$2` あり）:
- 指定 feature・指定タスクのみを検証（例: `user-auth 1.1,1.2`）

### 2. Load Context

検出した各 feature について:
- `.kiro/specs/<feature>/spec.json`（メタデータ）
- `.kiro/specs/<feature>/requirements.md`（要件）
- `.kiro/specs/<feature>/design.md`（設計構造）
- `.kiro/specs/<feature>/tasks.md`（タスク一覧）
- **`.kiro/steering/` 全体**（既定 + カスタム）

### 3. Execute Validation

各タスクで以下を確認する:

#### Task Completion Check
- `tasks.md` でチェックボックスが `[x]` か
- 未完了なら "Task not marked complete" として報告

#### Test Coverage Check
- タスク関連機能のテストが存在するか
- テストが通過するか（失敗/エラーなし）
- Bash でテストコマンドを実行（例: `npm test`, `pytest`）
- 不足や失敗があれば "Test coverage issue" として報告

#### Requirements Traceability
- タスクに紐づく EARS 要件を特定
- Grep で実装上の根拠を探索
- トレース不能なら "Requirement not implemented" として報告

#### Design Alignment
- `design.md` の構造が実装へ反映されているか
- 主要インターフェース/コンポーネント/モジュールの存在確認
- Grep/LS で設計とファイル構造の一致を確認
- 不整合は "Design deviation" として報告

#### Regression Check
- 可能なら全体テストスイートを実行
- 既存テストの破壊がないか確認
- 回帰検出時は "Regression detected" として報告

### 4. Generate Report

`spec.json` の言語設定に従い、以下を出力する:
- feature ごとの検証サマリー
- カバレッジ報告（tasks / requirements / design）
- 問題と逸脱（Critical / Warning）
- GO/NO-GO 判断

## Important Constraints
- **Conversation-aware**: 自動検出は会話履歴を優先
- **Non-blocking warnings**: 設計逸脱は重大でない限り警告扱い
- **Test-first focus**: GO 判定にはテストカバレッジを必須とする
- **Traceability required**: すべての要件は実装へ追跡可能であること
</instructions>

## Tool Guidance
- 会話履歴から `/kiro-spec-impl` パターンを抽出
- 検証前に spec と steering を読み込む
- テスト結果確認は **Bash** で実行
- 要件根拠探索は **Grep** を使う
- 構造整合確認は **LS/Glob** を使う

## Output Description

`spec.json` の言語設定に従い、以下を出力:

1. **Detected Target**: 検証対象 feature/task（自動検出時）
2. **Validation Summary**: feature ごとの pass/fail 概要
3. **Issues**: 失敗内容、重大度、位置
4. **Coverage Report**: requirements/design/tasks のカバレッジ率
5. **Decision**: GO（次へ進める）/ NO-GO（修正が必要）

**Format Requirements**:
- Markdown 見出しと表を使用
- 重大課題は ⚠️ または 🔴 で明示
- 要約は簡潔に（400 語以内）

## Safety & Fallback

### Error Scenarios
- **No Implementation Found**: 履歴にも `[x]` タスクにも該当がない場合は "No implementations detected"
- **Test Command Unknown**: テスト手段が不明な場合は警告してテスト検証をスキップ（手動確認を案内）
- **Missing Spec Files**: `spec.json` / `requirements.md` / `design.md` 欠落時は停止
- **Language Undefined**: `spec.json` に言語指定がなければ英語（`en`）を既定

### Next Steps Guidance

**If GO Decision**:
- 実装検証完了
- デプロイ、または次 feature へ進行

**If NO-GO Decision**:
- 列挙した重要課題を修正
- `/kiro-spec-impl <feature> [tasks]` で再実装
- `/kiro-validate-impl [feature] [tasks]` で再検証

**Note**: 実装後の検証は、仕様整合と品質担保のため推奨。
