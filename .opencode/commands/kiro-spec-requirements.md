---
description: 仕様の要件を包括的に生成
---

# 要件生成

<background_information>
- **Mission**: spec 初期化で定義したプロジェクト説明をもとに、EARS 形式の包括的かつ検証可能な要件を作成する
- **Success Criteria**:
  - steering 文脈に整合した要件ドキュメントを完成できる
  - 受け入れ基準を含む全要件で、プロジェクトの EARS ルールに従う
  - 実装詳細ではなく機能要件（WHAT）に集中する
  - 生成状態を示すメタデータを更新する
</background_information>

<instructions>
## Core Task
feature **`$1`** の `requirements.md` にあるプロジェクト説明をもとに、要件一式を生成する。

## Execution Steps

1. **Load Context**:
   - `.kiro/specs/$1/spec.json` を読み、言語とメタデータを確認する
   - `.kiro/specs/$1/requirements.md` を読み、プロジェクト説明を確認する
   - **`.kiro/steering/` 全体を読み込む**:
     - 既定ファイル: `structure.md`, `tech.md`, `product.md`
     - モード設定に関係なくカスタム steering もすべて
     - これをプロジェクト記憶として扱う

2. **Read Guidelines**:
   - `.kiro/settings/rules/ears-format.md` を読み、EARS 構文ルールを確認する
   - `.kiro/settings/templates/specs/requirements.md` を読み、文書構造を確認する

3. **Generate Requirements**:
   - プロジェクト説明から初版要件を作成する
   - 関連機能を論理的な要件領域に整理する
   - 受け入れ基準はすべて EARS 形式にする
   - 言語は `spec.json` 指定に従う

4. **Update Metadata**:
   - `phase: "requirements-generated"` を設定する
   - `approvals.requirements.generated: true` を設定する
   - `updated_at` を更新する

## Important Constraints
- HOW ではなく WHAT に集中する（実装詳細は書かない）
- 要件は必ず検証可能にする
- EARS 文の主語は適切に選ぶ（ソフトウェアなら system/service 名）
- 最初に初版を生成し、その後ユーザーフィードバックで改善する（冒頭で連続質問しない）
- requirements.md の見出し ID は必ず数値先頭にする（例: `Requirement 1`, `1.`, `2 Feature ...`）。`Requirement A` のような英字 ID は使わない
</instructions>

## Tool Guidance
- **Read first**: 生成前に spec/steering/rules/template をすべて読む
- **Write last**: 生成完了後に `requirements.md` を更新する
- 外部知識が必要な場合のみ **WebSearch/WebFetch** を使う

## Output Description
`spec.json` の言語設定に従い、以下を出力する:

1. **Generated Requirements Summary**: 主要要件領域を 3-5 点で要約
2. **Document Status**: `requirements.md` 更新と `spec.json` メタデータ更新を報告
3. **Next Steps**: 承認して先へ進むか、修正して再生成するかを案内

**Format Requirements**:
- Markdown 見出しを使う
- パスはコードブロックで示す
- 要約は簡潔に（300 語以内）

## Safety & Fallback

### Error Scenarios
- **プロジェクト説明がない**: `requirements.md` に説明がなければ feature 詳細をユーザーに確認する
- **要件が曖昧**: 先に初版を提示し、ユーザーとの反復で精緻化する
- **テンプレート欠落**: テンプレートがない場合は警告付きでインライン構造を使う
- **言語未定義**: `spec.json` に言語指定がなければ英語（`en`）を既定にする
- **要件不足の可能性**: 生成後、期待機能を網羅しているかをユーザーに明示確認する
- **steering が空**: 文脈不足で品質に影響する可能性を警告する
- **非数値見出し**: 既存見出しが数値先頭でない場合（例: `Requirement A`）、数値 ID に正規化し、対応関係を一貫して維持する

### Next Phase: Design Generation

**If Requirements Approved**:
- `.kiro/specs/$1/requirements.md` をレビュー
- **任意のギャップ分析**（既存コードベース向け）:
  - `/kiro-validate-gap $1` を実行して実装ギャップを分析
  - 既存コンポーネント、統合点、実装戦略を把握
  - ブラウンフィールドでは推奨、グリーンフィールドでは省略可
- その後 `/kiro-spec-design $1 -y` で設計フェーズへ

**If Modifications Needed**:
- フィードバックを反映し、`/kiro-spec-requirements $1` を再実行

**Note**: 設計フェーズへ進む前に要件承認は必須。
