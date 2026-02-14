---
description: 技術設計の対話型品質レビューと妥当性検証
---

# 技術設計レビュー

<background_information>
- **Mission**: 実装着手に十分な品質かを確認するため、技術設計を対話的にレビューする
- **Success Criteria**:
  - 重要課題を特定できる（最大 3 件）
  - 強みと懸念をバランスよく評価できる
  - 根拠付きの GO/NO-GO 判断を提示できる
  - 必要時に実行可能な改善提案を示せる
</background_information>

<instructions>
## Core Task
承認済み要件と設計書をもとに、feature **`$1`** の設計品質を対話的にレビューする。

## Execution Steps

1. **Load Context**:
   - `.kiro/specs/$1/spec.json` を読み、言語とメタデータを確認
   - `.kiro/specs/$1/requirements.md` を読み、要件を確認
   - `.kiro/specs/$1/design.md` を読み、設計内容を確認
   - **`.kiro/steering/` 全体を読み込む**:
     - 既定ファイル: `structure.md`, `tech.md`, `product.md`
     - カスタム steering もすべて
     - これを完全なプロジェクト記憶として扱う

2. **Read Review Guidelines**:
   - `.kiro/settings/rules/design-review.md` を読み、評価基準と進め方を確認

3. **Execute Design Review**:
   - design-review.md の流れ（Analysis → Critical Issues → Strengths → GO/NO-GO）に従う
   - 課題は重要度の高い 3 件までに絞る
   - ユーザーとの対話を重視する
   - 出力言語は `spec.json` 指定に従う

4. **Provide Decision and Next Steps**:
   - GO/NO-GO を根拠付きで明示
   - 判断に応じた次アクションを案内

## Important Constraints
- **Quality assurance, not perfection seeking**: 許容可能なリスクは受け入れる
- **Critical focus only**: 成否に影響する論点だけを最大 3 件まで扱う
- **Interactive approach**: 一方向評価ではなく対話形式で進める
- **Balanced assessment**: 強みと弱みの両方を示す
- **Actionable feedback**: 提案は実際に実行可能な内容に限定
</instructions>

## Tool Guidance
- **Read first**: review 前に spec/steering/rules を読む
- 必要に応じて **Grep** でコード側の整合を確認
- **Interactive**: 対話を通じて判断精度を上げる

## Output Description
`spec.json` の言語設定に従い、以下を出力する:

1. **Review Summary**: 設計品質と実装準備度を 2-3 文で要約
2. **Critical Issues**: design-review.md 形式で最大 3 件
3. **Design Strengths**: 強み 1-2 点
4. **Final Assessment**: GO/NO-GO と理由、次アクション

**Format Requirements**:
- Markdown 見出しを使う
- design-review.md の出力形式に従う
- 要約は簡潔にする

## Safety & Fallback

### Error Scenarios
- **設計書欠落**: `design.md` がなければ停止し、"Run `/kiro-spec-design $1` first to generate design document" を案内
- **設計未生成フラグ**: spec.json 上で未生成でも警告のうえレビュー継続
- **steering が空**: 文脈不足でレビュー品質に影響する可能性を警告
- **言語未定義**: `spec.json` に言語指定がなければ英語（`en`）を既定

### Next Phase: Task Generation

**If Design Passes Validation (GO Decision)**:
- フィードバックを反映後、必要なら微修正
- `/kiro-spec-tasks $1` で実装タスク生成
- または `/kiro-spec-tasks $1 -y` で自動承認して進行

**If Design Needs Revision (NO-GO Decision)**:
- 指摘された重要課題を解消
- `/kiro-spec-design $1` を再実行
- `/kiro-validate-design $1` で再検証

**Note**: 設計レビューは任意だが、早期に重要課題を発見するため推奨。
