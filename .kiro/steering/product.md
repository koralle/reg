# Product Overview

`reg-cli-rust-rewrite` は、Web UI のビジュアルリグレッションを検出するための CLI ツールである。主な利用者はフロントエンド開発者、QA 担当者、CI 運用担当者で、画像比較から判定までを自動化する。

## Core Capabilities

- ディレクトリ単位の画像比較（actual / expected / diff）
- 閾値ベースの差分判定（matching-threshold, threshold-rate, threshold-pixel）
- 結果分類（passed / failed / new / deleted）
- JSON / HTML レポート出力と from-json レポート再生成
- CI 連携向けの終了コード制御（ignore-change, extended-errors）

## Target Use Cases

- PR やリリース前の UI 差分チェック
- Nightly などの定期的な視覚回帰テスト
- ベースライン更新を伴うレビュー運用
- CI パイプラインでの自動合否判定

## Value Proposition

- 差分判定と出力仕様を明確化し、運用時のブレを減らせる
- 機械可読レポートと人間可読レポートを同時に扱える
- 並列実行と再現可能な出力順により、大規模運用でも安定性を確保できる

---
_Focus on patterns and purpose, not exhaustive feature lists_
