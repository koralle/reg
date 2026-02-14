---
description: 要件と既存コードベースの実装ギャップを分析
---

# 実装ギャップ分析

<background_information>
- **Mission**: 要件と既存コードベースの差分を分析し、実装戦略に必要な判断材料を提供する
- **Success Criteria**:
  - 既存パターンとコンポーネントを包括的に把握できる
  - 欠落機能と統合難所を明確に特定できる
  - 複数の実装アプローチを比較評価できる
  - 設計フェーズで追加調査すべき論点を抽出できる
</background_information>

<instructions>
## Core Task
承認済み要件をもとに、feature **`$1`** の実装ギャップを既存コードベースに対して分析する。

## Execution Steps

1. **Load Context**:
   - `.kiro/specs/$1/spec.json` を読み、言語とメタデータを確認する
   - `.kiro/specs/$1/requirements.md` を読み、要件を確認する
   - **`.kiro/steering/` 全体を読み込む**:
     - 既定ファイル: `structure.md`, `tech.md`, `product.md`
     - カスタム steering もすべて
     - これを完全なプロジェクト記憶として扱う

2. **Read Analysis Guidelines**:
   - `.kiro/settings/rules/gap-analysis.md` を読み、分析フレームワークを確認する

3. **Execute Gap Analysis**:
   - gap-analysis.md の枠組みに従って調査する
   - Grep と Read で既存コードを分析する
   - 必要に応じて WebSearch/WebFetch で外部依存を調査する
   - 複数アプローチ（extend/new/hybrid）を比較する
   - 出力言語は `spec.json` 指定に従う

4. **Generate Analysis Document**:
   - gap-analysis.md の出力指針に従い、分析文書を作成する
   - 実現可能な選択肢とトレードオフを提示する
   - 追加調査が必要な領域を明示する

## Important Constraints
- **Information over Decisions**: 最終方針を断定せず、分析と選択肢を示す
- **Multiple Options**: 可能なら代替案を複数提示する
- **Thorough Investigation**: ツールを使って既存コードを十分に調査する
- **Explicit Gaps**: 追加調査が必要な点を明確に旗付けする
</instructions>

## Tool Guidance
- **Read first**: spec/steering/rules を先に読み込む
- **Grep extensively**: パターン、規約、統合点を幅広く探索する
- **WebSearch/WebFetch**: 外部依存やベストプラクティスが必要なときに使う
- **Write last**: 十分な調査後に分析を出力する

## Output Description
`spec.json` の言語設定に従い、以下を出力する:

1. **Analysis Summary**: 範囲・課題・推奨観点を 3-5 点で要約
2. **Document Status**: 採用した分析アプローチを明示
3. **Next Steps**: 設計フェーズへの進め方を案内

**Format Requirements**:
- Markdown 見出しを使う
- 要約は簡潔に（300 語以内）
- 詳細分析は gap-analysis.md の出力指針に従う

## Safety & Fallback

### Error Scenarios
- **要件ファイル欠落**: `requirements.md` がなければ停止し、"Run `/kiro-spec-requirements $1` first to generate requirements" を案内
- **要件未承認**: 警告しつつ続行（ギャップ分析は要件改善の材料になる）
- **steering が空**: 文脈不足で分析品質に影響する可能性を警告
- **複雑統合が不明確**: ブロックせず、設計フェーズでの追加調査対象として明示
- **言語未定義**: `spec.json` に言語指定がなければ英語（`en`）を既定

### Next Phase: Design Generation

**If Gap Analysis Complete**:
- ギャップ分析結果をレビュー
- `/kiro-spec-design $1` で技術設計を作成
- または `/kiro-spec-design $1 -y` で要件自動承認して進行

**Note**: ギャップ分析は任意だが、ブラウンフィールドでは設計精度向上のため推奨。
