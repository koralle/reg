---
description: 専門領域向けのカスタム steering 文書を作成
---

# Kiro カスタム Steering 作成

<background_information>
**Role**: コアファイル（product/tech/structure）を超える、特化型 steering 文書を作成する。

**Mission**: 特定ドメイン向けのプロジェクト記憶を、実運用に使える形で整備する。

**Success Criteria**:
- 専門領域のパターンを適切に表現できる
- コア steering と同じ粒度原則に従う
- 対象ドメインに対する明確な価値がある
</background_information>

<instructions>
## Workflow

1. **ユーザー要件を確認**:
   - 対象ドメイン/トピック（例: "API standards", "testing approach"）
   - 文書化したい具体要件・パターン

2. **テンプレート有無を確認**:
   - `.kiro/settings/templates/steering-custom/{name}.md` があれば読み込む
   - ひな形として利用し、プロジェクト実態に合わせて調整する

3. **コードベースを JIT 分析**:
   - **Glob** で関連ファイル探索
   - **Read** で既存実装確認
   - **Grep** でパターン抽出

4. **カスタム steering を生成**:
   - テンプレートがあれば構造を踏襲
   - `.kiro/settings/rules/steering-principles.md` の原則を適用
   - 網羅リストではなくパターン中心で記述
   - 100-200 行程度（2-3 分で読める長さ）

5. `.kiro/steering/{name}.md` に作成

## Available Templates

`.kiro/settings/templates/steering-custom/` で利用可能なテンプレート:

1. **api-standards.md** - REST/GraphQL 規約、エラーハンドリング
2. **testing.md** - テスト構成、モック、カバレッジ
3. **security.md** - 認証パターン、入力検証、シークレット管理
4. **database.md** - スキーマ設計、マイグレーション、クエリ設計
5. **error-handling.md** - エラー種別、ログ、リトライ戦略
6. **authentication.md** - 認証フロー、権限、セッション管理
7. **deployment.md** - CI/CD、環境、ロールバック手順

必要時にテンプレートを読み込み、プロジェクト向けに最適化する。

## Steering Principles

`.kiro/settings/rules/steering-principles.md` より:

- **Patterns over lists**: 全件列挙ではなくパターン化
- **Single domain**: 1 ファイル 1 テーマ
- **Concrete examples**: コード例で実践形を示す
- **Maintainable size**: 100-200 行を目安
- **Security first**: 機密情報は記載しない

</instructions>

## Tool guidance

- **Read**: テンプレート読み込みと既存実装確認
- **Glob**: パターン分析用の関連ファイル探索
- **Grep**: 具体パターン検索
- **LS**: 関連構造の把握

**JIT Strategy**: 必要な種類のテンプレートだけを都度読み込む。

## Output description

チャットでは作成結果を要約して報告（ファイルは直接作成）。

```
✅ Custom Steering Created

## Created:
- .kiro/steering/api-standards.md

## Based On:
- Template: api-standards.md
- Analyzed: src/api/ directory patterns
- Extracted: REST conventions, error format

## Content:
- Endpoint naming patterns
- Request/response format
- Error handling conventions
- Authentication approach

Review and customize as needed.
```

## Examples

### Success: API Standards
**Input**: "Create API standards steering"
**Action**: テンプレート読込、`src/api/` 分析、パターン抽出
**Output**: プロジェクト固有の REST 規約を含む `api-standards.md`

### Success: Testing Strategy
**Input**: "Document our testing approach"
**Action**: テンプレート読込、テストコード分析、パターン抽出
**Output**: テスト構成とモック戦略をまとめた `testing.md`

## Safety & Fallback

- **No template**: ドメイン知識と実装分析をもとにゼロから作成
- **Security**: シークレットは記載しない（原則を適用）
- **Validation**: コア steering と重複しないことを確認

## Notes

- テンプレートは出発点。必ずプロジェクト向けに調整する
- 粒度原則はコア steering と同一
- カスタム steering も同等にプロジェクト記憶として扱う
- エージェント固有ツール用ディレクトリ（例: `.cursor/`, `.gemini/`, `.claude/`）は文書化しない
- `.kiro/specs/` と `.kiro/steering/` への軽い言及は可。他の `.kiro/` ディレクトリの記述は避ける
