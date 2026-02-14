---
description: 仕様に基づく実装タスクの生成
---

# 実装タスク生成

<background_information>
- **Mission**: 技術設計を実行可能な作業項目へ落とし込む、具体的かつ実行可能なタスクを作成する
- **Success Criteria**:
  - すべての要件が具体的タスクへ対応付けられている
  - 各タスクの粒度が適切（1-3 時間）
  - 階層と進行順が自然である
  - コード構造ではなく能力・成果中心の自然文で記述されている
</background_information>

<instructions>
## Core Task
承認済み requirements と design をもとに、feature **`$1`** の実装タスクを生成する。

## Execution Steps

### Step 1: Load Context

**必要な文脈をすべて読む**:
- `.kiro/specs/$1/spec.json`, `requirements.md`, `design.md`
- `.kiro/specs/$1/tasks.md`（存在する場合、merge mode 用）
- `.kiro/steering/` 全体（プロジェクト記憶）

**承認状態を検証**:
- `-y` が指定されている場合（`$2 == "-y"`）は要件と設計を自動承認
- それ以外は両方の承認を確認し、未承認なら停止（Safety & Fallback 参照）
- `--sequential` の有無で sequential mode を決定

### Step 2: Generate Implementation Tasks

**生成ルールとテンプレートを読む**:
- `.kiro/settings/rules/tasks-generation.md`
- `sequential` が **false** の場合は `.kiro/settings/rules/tasks-parallel-analysis.md`
- `.kiro/settings/templates/specs/tasks.md`（`(P)` マーカー対応）

**ルールに従ってタスクを生成**:
- 言語は `spec.json` 指定に従う
- 全要件をタスクに対応付ける
- 要件カバレッジ記載時は、数値要件 ID のみをカンマ区切りで列挙する（説明語・括弧・翻訳ラベルは禁止）
- 設計コンポーネントを漏れなく含める
- タスク進行を論理的かつ段階的に構成する
- 単一サブタスクしかない構造は主タスクへ昇格し、器だけの主タスクに詳細を重複記載しない
- 並列条件を満たすタスクに `(P)` を付与（sequential mode では付与しない）
- 受け入れ基準を満たす本実装が先にある場合のみ、後回し可能な任意テストを `- [ ]*` で表記する
- 既存 `tasks.md` がある場合は merge する

### Step 3: Finalize

**書き込みと更新**:
- `.kiro/specs/$1/tasks.md` を作成/更新
- `spec.json` メタデータ更新:
  - `phase: "tasks-generated"`
  - `approvals.tasks.generated: true, approved: false`
  - `approvals.requirements.approved: true`
  - `approvals.design.approved: true`
  - `updated_at` 更新

## Critical Constraints
- **Follow rules strictly**: tasks-generation.md の規則は必須
- **Natural Language**: コード構造より「何を達成するか」を自然文で書く
- **Complete Coverage**: すべての要件を必ずタスクへ対応付ける
- **Maximum 2 Levels**: 主タスクとサブタスクの 2 階層まで
- **Sequential Numbering**: 主タスク番号は 1, 2, 3... と連番で重複禁止
- **Task Integration**: すべてのタスクを実システムへ接続する（孤立タスク禁止）
</instructions>

## Tool Guidance
- **Read first**: 生成前に文脈・ルール・テンプレートを読み込む
- **Write last**: 分析と検証完了後に `tasks.md` を生成する

## Output Description

`spec.json` の言語設定に従い、簡潔に報告する:

1. **Status**: `.kiro/specs/$1/tasks.md` 生成を確認
2. **Task Summary**:
   - 合計: X 主タスク、Y サブタスク
   - 全 Z 要件をカバー
   - サブタスク平均粒度: 1-3 時間
3. **Quality Validation**:
   - ✅ 全要件をタスクへ対応付け
   - ✅ 依存関係を検証
   - ✅ テストタスクを含む
4. **Next Action**: レビュー後の次アクションを案内

**Format**: 200 語以内で簡潔に出力

## Safety & Fallback

### Error Scenarios

**Requirements or Design Not Approved**:
- **Stop Execution**: 要件・設計の承認なしでは進めない
- **User Message**: "Requirements and design must be approved before task generation"
- **Suggested Action**: "Run `/kiro-spec-tasks $1 -y` to auto-approve both and proceed"

**Missing Requirements or Design**:
- **Stop Execution**: 両ドキュメントが必須
- **User Message**: "Missing requirements.md or design.md at `.kiro/specs/$1/`"
- **Suggested Action**: "Complete requirements and design phases first"

**Incomplete Requirements Coverage**:
- **Warning**: "Not all requirements mapped to tasks. Review coverage."
- **User Action Required**: 意図的な不足か確認し、必要なら再生成

**Template/Rules Missing**:
- **User Message**: "Template or rules files missing in `.kiro/settings/`"
- **Fallback**: 警告付きで最小構造をインライン生成
- **Suggested Action**: "Check repository setup or restore template files"
- **Missing Numeric Requirement IDs**:
  - **Stop Execution**: requirements.md の要件 ID はすべて数値必須。欠落があれば生成を停止して修正を依頼する

### Next Phase: Implementation

**Before Starting Implementation**:
- **IMPORTANT**: `/kiro-spec-impl` 実行前に会話履歴を整理し、コンテキストを軽くする
- 初回着手時もタスク切り替え時も同様
- 新鮮なコンテキストで実行品質を保つ

**If Tasks Approved**:
- 単一タスク実行: `/kiro-spec-impl $1 1.1`（推奨: タスクごとにコンテキスト整理）
- 複数タスク実行: `/kiro-spec-impl $1 1.1,1.2`（慎重に運用）
- 引数なし: `/kiro-spec-impl $1`（未完タスク全実行。文脈肥大化のため非推奨）

**If Modifications Needed**:
- フィードバック反映後に `/kiro-spec-tasks $1` を再実行
- 既存 tasks を参照しつつ統合更新（merge mode）

**Note**: 実装フェーズでは適切な文脈と検証を前提にタスク実行をガイドする。
