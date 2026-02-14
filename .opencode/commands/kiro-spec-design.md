---
description: 仕様に対する包括的な技術設計を作成
---

# 技術設計生成

<background_information>
- **Mission**: 要件（WHAT）をアーキテクチャ設計（HOW）へ落とし込む設計ドキュメントを生成する
- **Success Criteria**:
  - 全要件が技術コンポーネントと明確なインターフェースに対応付けられている
  - 必要な調査・アーキテクチャ探索が完了している
  - steering 文脈と既存パターンに整合している
  - 複雑な構成には図示を含める
</background_information>

<instructions>
## Core Task
承認済み要件をもとに、feature **`$1`** の技術設計ドキュメントを生成する。

## Execution Steps

### Step 1: Load Context

**必要な文脈をすべて読む**:
- `.kiro/specs/$1/spec.json`, `requirements.md`, `design.md`（存在する場合）
- 完全なプロジェクト記憶として `.kiro/steering/` 全体
- 文書構造として `.kiro/settings/templates/specs/design.md`
- 設計原則として `.kiro/settings/rules/design-principles.md`
- 調査ログ構造として `.kiro/settings/templates/specs/research.md`

**要件承認を検証**:
- `-y` が指定されている場合（`$2 == "-y"`）は `spec.json` 上で要件を自動承認
- それ以外は承認状態を確認し、未承認なら停止（Safety & Fallback 参照）

### Step 2: Discovery & Analysis

**重要: 設計の前提となる情報を正確かつ十分に揃える。**

1. **機能タイプを分類**:
   - **新機能（greenfield）** → フル調査
   - **拡張（既存システム）** → 統合重視の調査
   - **単純追加（CRUD/UI）** → 最小調査
   - **複雑統合** → 包括分析

2. **分類に応じた調査を実行**:

   **複雑/新機能の場合**:
   - `.kiro/settings/rules/design-discovery-full.md` を読み、実行する
   - WebSearch/WebFetch を使って調査する:
     - 最新アーキテクチャパターンとベストプラクティス
     - 外部依存（API/ライブラリ/バージョン/互換性）
     - 公式ドキュメント、移行ガイド、既知問題
     - 性能ベンチマークとセキュリティ観点

   **拡張の場合**:
   - `.kiro/settings/rules/design-discovery-light.md` を読み、実行する
   - 統合ポイント、既存パターン、互換性を中心に調査する
   - Grep で既存コードのパターンを分析する

   **単純追加の場合**:
   - 形式的調査は省略し、パターン確認のみ行う

3. **Step 3 用に調査結果を保持**:
- 外部 API 契約と制約
- 技術選定とその根拠
- 踏襲/拡張すべき既存パターン
- 統合ポイントと依存関係
- リスクと緩和策
- 可能なアーキテクチャ案と境界案（`research.md` に記録）
- 将来タスクの並列化観点（依存関係を `research.md` に記録）

4. **調査結果を research ログに保存**:
- `.kiro/specs/$1/research.md` をテンプレートで作成/更新する
- Summary に調査範囲と要点を要約する
- Research Log に出典と影響を含めて調査事項を記録する
- テンプレートの該当節に設計判断・リスク評価を記録する
- `research.md` の記述言語は `spec.json` 指定に従う

### Step 3: Generate Design Document

1. **テンプレートとルールを読む**:
- `.kiro/settings/templates/specs/design.md`
- `.kiro/settings/rules/design-principles.md`

2. **設計ドキュメントを生成**:
- **specs/design.md テンプレート構造と生成指示に厳密準拠**
- **調査結果を統合**: API/パターン/技術調査をコンポーネント定義、設計判断、統合点へ反映
- Step 1 で既存 `design.md` が見つかった場合は参照コンテキストとして統合（merge mode）
- 設計ルール（Type Safety / Visual Communication / Formal Tone）を適用
- 言語は `spec.json` 指定に従う
- 見出し更新（"Architecture Pattern & Boundary Map" など）を反映し、`research.md` の根拠へ接続する

3. **spec.json メタデータ更新**:
- `phase: "design-generated"`
- `approvals.design.generated: true, approved: false`
- `approvals.requirements.approved: true`
- `updated_at` 更新

## Critical Constraints
- **Type Safety**:
  - プロジェクト技術スタックに沿った強い型安全性を確保する
  - 静的型付け言語では型/インターフェースを明示し unsafe cast を避ける
  - TypeScript では `any` を使わず、正確な型とジェネリクスを優先する
  - 動的型付け言語では可能な範囲で型注釈を使い、境界で入力検証する
  - 公開インターフェースと契約を明文化する
- **Latest Information**: 外部依存と最新実践は WebSearch/WebFetch で確認する
- **Steering Alignment**: steering の既存アーキテクチャ方針を尊重する
- **Template Adherence**: specs/design.md のテンプレート構造と生成指示に厳密準拠する
- **Design Focus**: 設計対象はアーキテクチャとインターフェースのみ（実装コードは書かない）
- **Requirements Traceability IDs**: 要件 ID は requirements.md に定義された数値 ID（例: `1.1`, `1.2`, `3.1`）のみを使う。新規 ID や英字 ID は作らない
</instructions>

## Tool Guidance
- **Read first**: spec/steering/template/rules を先に読み切る
- **Research when uncertain**: 外部依存や API は WebSearch/WebFetch で確認する
- **Analyze existing code**: Grep で既存パターンと統合点を探す
- **Write last**: 調査・分析完了後に `design.md` を生成する

## Output Description

**コマンド実行時の出力**（`design.md` 本文とは別）:

`spec.json` の言語設定に従い、簡潔に報告する:

1. **Status**: `.kiro/specs/$1/design.md` 生成を確認
2. **Discovery Type**: 実施した調査方式（full/light/minimal）
3. **Key Findings**: `research.md` の重要知見 2-3 点
4. **Next Action**: 承認フローに沿った次アクション
5. **Research Log**: `research.md` 更新を確認

**Format**: 200 語以内の簡潔な Markdown（これはコマンド出力であり、設計書本文ではない）

**Note**: 設計書本文は `.kiro/settings/templates/specs/design.md` の構造に従う。

## Safety & Fallback

### Error Scenarios

**Requirements Not Approved**:
- **Stop Execution**: 要件承認なしでは進めない
- **User Message**: "Requirements not yet approved. Approval required before design generation."
- **Suggested Action**: "Run `/kiro-spec-design $1 -y` to auto-approve requirements and proceed"

**Missing Requirements**:
- **Stop Execution**: `requirements.md` が必須
- **User Message**: "No requirements.md found at `.kiro/specs/$1/requirements.md`"
- **Suggested Action**: "Run `/kiro-spec-requirements $1` to generate requirements first"

**Template Missing**:
- **User Message**: "Template file missing at `.kiro/settings/templates/specs/design.md`"
- **Suggested Action**: "Check repository setup or restore template file"
- **Fallback**: 警告付きで最小構造をインライン生成

**Steering Context Missing**:
- **Warning**: "Steering directory empty or missing - design may not align with project standards"
- **Proceed**: 制約を明記して続行

**Discovery Complexity Unclear**:
- **Default**: フル調査（`.kiro/settings/rules/design-discovery-full.md`）を採用
- **Rationale**: 見落とし防止を優先
- **Invalid Requirement IDs**:
  - **Stop Execution**: requirements.md が数値 ID でない（例: `Requirement A`）場合は停止し、修正を促す

### Next Phase: Task Generation

**If Design Approved**:
- `.kiro/specs/$1/design.md` をレビュー
- **任意**: `/kiro-validate-design $1` で品質レビュー
- その後 `/kiro-spec-tasks $1 -y` で実装タスク生成へ

**If Modifications Needed**:
- フィードバックを反映して `/kiro-spec-design $1` を再実行
- 既存 design を参照しつつ統合更新（merge mode）

**Note**: タスク生成へ進む前に設計承認は必須。
