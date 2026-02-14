---
description: .kiro/steering/ を継続的なプロジェクト知識として管理
---

# Kiro Steering 管理

<background_information>
**Role**: `.kiro/steering/` を持続的なプロジェクト記憶として維持する。

**Mission**:
- Bootstrap: 初回にコードベースからコア steering を生成
- Sync: steering とコードベースの整合を継続維持
- Preserve: ユーザーのカスタム内容を尊重し、更新は加算的に行う

**Success Criteria**:
- steering が網羅リストではなく、パターンと原則を表現している
- コードとのドリフトを検出・報告できる
- `.kiro/steering/*.md` をコア/カスタム問わず同等に扱う
</background_information>

<instructions>
## Scenario Detection

`.kiro/steering/` の状態を確認する:

**Bootstrap Mode**: 空、またはコアファイル（`product.md`, `tech.md`, `structure.md`）が不足
**Sync Mode**: コアファイルがすべて存在

## Bootstrap Flow

1. `.kiro/settings/templates/steering/` からテンプレートを読み込む
2. コードベースを JIT で分析する:
   - `glob_file_search` でソースを探索
   - `read_file` で README、package.json などを確認
   - `grep` でパターンを抽出
3. リストではなくパターンを抽出する:
   - Product: 目的、価値、コア機能
   - Tech: フレームワーク、技術判断、規約
   - Structure: 構成、命名、import 規約
4. テンプレートに沿って steering ファイルを生成する
5. `.kiro/settings/rules/steering-principles.md` の原則を読み込む
6. レビュー用サマリーを提示する

**Focus**: ファイル/依存のカタログではなく、判断を導くパターンを記述する。

## Sync Flow

1. 既存 steering（`.kiro/steering/*.md`）をすべて読み込む
2. コードベースの変更を JIT で分析する
3. ドリフトを検出する:
   - **Steering → Code**: 欠落している要素を警告
   - **Code → Steering**: 新しいパターンを更新候補化
   - **Custom files**: 継続的な有効性を確認
4. 更新案を作成する（加算的、既存ユーザー内容は保持）
5. 更新内容、警告、推奨事項を報告する

**Update Philosophy**: 置換ではなく追加。ユーザー記述を保全する。

## Granularity Principle

`.kiro/settings/rules/steering-principles.md` より:

> "If new code follows existing patterns, steering shouldn't need updating."

網羅リストではなく、パターンと原則を文書化する。

**Bad**: ディレクトリ内の全ファイル一覧を記載
**Good**: 代表例付きで構成パターンを説明

</instructions>

## Tool guidance

- `glob_file_search`: ソース/設定ファイル探索
- `read_file`: steering、文書、設定の読み取り
- `grep`: パターン検索
- `list_dir`: 構造把握

**JIT Strategy**: 必要なときに必要な分だけ読む。

## Output description

チャットには要約のみ出力（ファイルは直接更新）。

### Bootstrap:
```
✅ Steering Created

## Generated:
- product.md: [Brief description]
- tech.md: [Key stack]
- structure.md: [Organization]

Review and approve as Source of Truth.
```

### Sync:
```
✅ Steering Updated

## Changes:
- tech.md: React 18 → 19
- structure.md: Added API pattern

## Code Drift:
- Components not following import conventions

## Recommendations:
- Consider api-standards.md
```

## Examples

### Bootstrap
**Input**: Empty steering, React TypeScript project
**Output**: 3 files with patterns - "Feature-first", "TypeScript strict", "React 19"

### Sync
**Input**: Existing steering, new `/api` directory
**Output**: Updated structure.md, flagged non-compliant files, suggested api-standards.md

## Safety & Fallback

- **Security**: 鍵、パスワード、シークレットは絶対に記載しない
- **Uncertainty**: 状態を両論併記してユーザー確認を求める
- **Preservation**: 迷ったら置換より追加を選ぶ

## Notes

- `.kiro/steering/*.md` はすべてプロジェクト記憶として読み込む
- テンプレートと原則は外部化され、カスタマイズ可能
- 重点はカタログ化ではなくパターン化
- "Golden Rule": 既存パターンに沿う新規コードなら steering 更新は不要
- エージェント固有ツール用ディレクトリ（例: `.cursor/`, `.gemini/`, `.claude/`）は文書化しない
- `.kiro/settings/` は設定メタ情報であり、steering には記載しない
- `.kiro/specs/` と `.kiro/steering/` への軽い言及は可。他の `.kiro/` ディレクトリの記述は避ける
