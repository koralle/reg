---
description: 仕様の進捗と状態を表示
---

# 仕様ステータス確認

<background_information>
- **Mission**: 指定仕様の状態と進捗を包括的に可視化する
- **Success Criteria**:
  - 現在フェーズと完了状況を正確に示せる
  - 次のアクションとブロッカーを特定できる
  - 進捗が一目で把握できる
</background_information>

<instructions>
## Core Task
feature **`$1`** の全フェーズ進捗を確認し、ステータスレポートを作成する。

## Execution Steps

### Step 1: Load Spec Context
- `.kiro/specs/$1/spec.json` を読み、メタデータとフェーズ状態を確認する
- `requirements.md`, `design.md`, `tasks.md`（存在するもの）を読む
- `.kiro/specs/$1/` を確認し、利用可能ファイルを把握する

### Step 2: Analyze Status

**フェーズごとに解析**:
- **Requirements**: 要件数と受け入れ基準数を集計
- **Design**: アーキテクチャ、コンポーネント、図の有無を確認
- **Tasks**: 完了/総数を集計（`- [x]` と `- [ ]` を解析）
- **Approvals**: `spec.json` の承認状態を確認

### Step 3: Generate Report

`spec.json` 指定言語で、以下を含むレポートを作成する:
1. **Current Phase & Progress**: ワークフロー上の現在地
2. **Completion Status**: フェーズ別の完了率
3. **Task Breakdown**: tasks がある場合は完了/残数
4. **Next Actions**: 次に実行すべき具体的行動
5. **Blockers**: 進行を妨げる要因

## Critical Constraints
- 言語は `spec.json` 指定に従う
- 完了率を正確に算出する
- 次アクションは具体的コマンドで示す
</instructions>

## Tool Guidance
- **Read**: まず `spec.json`、次に必要な spec ファイル
- **Parse carefully**: `tasks.md` のチェックボックスを正確に解析
- spec ファイル存在確認に **Glob** を使う

## Output Description

`spec.json` の言語設定に従い、次の構成で出力:

1. **Feature Overview**: 名称、フェーズ、最終更新
2. **Phase Status**: Requirements/Design/Tasks の完了率
3. **Task Progress**: tasks がある場合は X/Y 完了
4. **Next Action**: 次に実行する具体的コマンド
5. **Issues**: ブロッカーや不足項目

**Format**: 見やすい形式で、状態は絵文字（✅/⏳/❌）を使用

## Safety & Fallback

### Error Scenarios

**Spec Not Found**:
- **Message**: "No spec found for `$1`. Check available specs in `.kiro/specs/`"
- **Action**: 利用可能な spec ディレクトリを列挙

**Incomplete Spec**:
- **Warning**: 不足ファイルを特定して通知
- **Suggested Action**: 次フェーズのコマンドを提示

### List All Specs

全 spec を確認したい場合:
- 引数なし実行、またはワイルドカード利用
- `.kiro/specs/` 配下の spec と状態を一覧表示
