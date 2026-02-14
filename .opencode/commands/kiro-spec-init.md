---
description: 新しい仕様の初期化と構造作成
---

# 仕様初期化

<background_information>
- **Mission**: スペック駆動開発の初期フェーズとして、新規仕様のディレクトリ構造とメタデータを作成する
- **Success Criteria**:
  - プロジェクト説明から適切な feature 名を生成できる
  - 競合しない一意な spec 構造を作成できる
  - 次フェーズ（requirements 生成）への導線を明確に示せる
</background_information>

<instructions>
## Core Task
プロジェクト説明（`$ARGUMENTS`）から一意な feature 名を生成し、仕様の初期構造を作成する。

## Execution Steps
1. **一意性確認**: `.kiro/specs/` を確認し、命名衝突があれば連番サフィックスを付与する
2. **ディレクトリ作成**: `.kiro/specs/[feature-name]/`
3. **テンプレートで初期ファイル作成**:
   - `.kiro/settings/templates/specs/init.json` を読む
   - `.kiro/settings/templates/specs/requirements-init.md` を読む
   - プレースホルダーを置換する:
     - `{{FEATURE_NAME}}` → 生成した feature 名
     - `{{TIMESTAMP}}` → 現在の ISO 8601 タイムスタンプ
     - `{{PROJECT_DESCRIPTION}}` → `$ARGUMENTS`
   - spec ディレクトリに `spec.json` と `requirements.md` を書き込む

## Important Constraints
- この段階で requirements/design/tasks は生成しない
- フェーズ分離の原則を守る
- 段階的な進行を厳守する
- このフェーズでは初期化のみを実施する
</instructions>

## Tool Guidance
- 名前重複確認は **Glob** を使う
- テンプレート取得は **Read** を使う（`init.json`, `requirements-init.md`）
- 置換後の `spec.json` と `requirements.md` 作成はファイル書き込みで行う
- 書き込み前に必ず検証する

## Output Description
`spec.json` の言語設定に従い、次の構成で出力する:

1. **Generated Feature Name**: `feature-name` 形式と 1-2 文の理由
2. **Project Summary**: 1 文の要約
3. **Created Files**: フルパスの箇条書き
4. **Next Step**: `/kiro-spec-requirements <feature-name>` のコマンドブロック
5. **Notes**: 初期化のみを実施した理由（フェーズ分離）を 2-3 文で説明

**Format Requirements**:
- Markdown 見出し（`##`, `###`）を使う
- コマンドはコードブロックで示す
- 出力は簡潔に（250 語以内）
- `spec.json.language` に沿った明瞭で実務的な文体にする

## Safety & Fallback
- **Feature 名が曖昧**: 2-3 案を提示してユーザーに選択してもらう
- **テンプレート欠落**: `.kiro/settings/templates/specs/` の不足ファイルを明示してエラー報告し、セットアップ確認を促す
- **ディレクトリ競合**: 連番サフィックス（例: `feature-name-2`）を付与して続行し、自動解決したことを通知する
- **書き込み失敗**: 失敗パスを明示し、権限またはディスク容量を確認するよう案内する
