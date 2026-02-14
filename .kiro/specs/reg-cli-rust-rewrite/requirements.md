# Requirements Document

## Introduction

この仕様は、既存ツールとの互換性を前提にしながら、現在の開発運用に必要な機能を再定義した Rust 製ビジュアルリグレッション CLI を定義する。主眼は「検知精度」「運用のしやすさ」「CI における判定の一貫性」である。

## Project Description (Input)

以下の reg-cli という CLI ツールを Rust で書き直したい。

https://github.com/reg-viz/reg-cli

## Requirements

### Requirement 1: 比較実行の基本機能

**Objective:** As a 開発者, I want ディレクトリ単位で画像比較を実行したい, so that UI 変更による意図しない差分を迅速に検知できる

#### Acceptance Criteria

1. When ユーザーが actual/expected/diff の入力を指定して実行したとき, the reg-cli-rust shall 各画像ペアの比較処理を実行する。
2. When 同名画像の比較が完了したとき, the reg-cli-rust shall 画像ごとに passed または failed を判定する。
3. If actual または expected の入力ディレクトリが存在しない場合, the reg-cli-rust shall 原因を示すエラーを返して非0終了コードで終了する。
4. The reg-cli-rust shall 比較対象画像数、成功件数、失敗件数を実行結果として出力する。

### Requirement 2: 判定ルールの設定可能性

**Objective:** As a QA 担当者, I want 差分判定の感度を調整したい, so that プロジェクト特性に合わせて誤検知を抑制できる

#### Acceptance Criteria

1. When ユーザーが matching-threshold を指定した場合, the reg-cli-rust shall 指定値を差分ピクセル判定に適用する。
2. When ユーザーが threshold-rate または threshold-pixel を指定した場合, the reg-cli-rust shall 指定した基準で画像単位の失敗判定を行う。
3. Where threshold-pixel が指定されている, the reg-cli-rust shall threshold-rate よりも threshold-pixel を優先して適用する。
4. If 許容範囲外の閾値が指定された場合, the reg-cli-rust shall 無効な入力値としてエラーを返す。

### Requirement 3: 結果分類と成果物出力

**Objective:** As a チームメンバー, I want 差分結果を分類して保存したい, so that レビューと追跡を効率的に行える

#### Acceptance Criteria

1. When 比較実行が完了したとき, the reg-cli-rust shall 結果を passed/failed/new/deleted の分類で識別する。
2. When JSON 出力先が指定されたとき, the reg-cli-rust shall 分類済み結果を JSON 形式で出力する。
3. When HTML 出力先が指定されたとき, the reg-cli-rust shall 画像をレビューできる HTML レポートを出力する。
4. If 出力先が書き込み不可である場合, the reg-cli-rust shall 出力失敗の理由を通知し、非0終了コードで終了する。

### Requirement 4: 実行モードと更新フロー

**Objective:** As a リリース担当者, I want 用途に応じて実行モードを切り替えたい, so that 比較とベースライン更新を安全に運用できる

#### Acceptance Criteria

1. When update モードが有効で実行されたとき, the reg-cli-rust shall actual 画像を expected 側に反映する。
2. While update モードが無効, the reg-cli-rust shall expected 画像を変更しない。
3. When from-json モードが指定されたとき, the reg-cli-rust shall 画像比較を実行せず JSON 入力からレポートのみ生成する。
4. If from-json モードで入力 JSON が不正な場合, the reg-cli-rust shall フォーマット不正エラーを返す。

### Requirement 5: CI 判定の一貫性

**Objective:** As a CI 利用者, I want 終了コードによる判定を自動化したい, so that パイプラインを安定して運用できる

#### Acceptance Criteria

1. When 差分が検出され ignore-change が無効の場合, the reg-cli-rust shall 非0終了コードで終了する。
2. Where ignore-change が有効, the reg-cli-rust shall 差分があっても成功終了コードで終了する。
3. Where extended-errors が有効, the reg-cli-rust shall new または deleted の発生を失敗として扱う。
4. The reg-cli-rust shall 失敗要因ごとに機械判定可能な結果情報を出力する。

### Requirement 6: 運用時の信頼性と操作性

**Objective:** As a 開発チーム, I want 大量実行時でも安定して操作しやすい CLI を利用したい, so that 継続的なビジュアルテストを維持できる

#### Acceptance Criteria

1. When ユーザーが concurrency を指定したとき, the reg-cli-rust shall 指定並列度で比較処理を実行する。
2. While 複数画像の比較が進行中, the reg-cli-rust shall 対象ごとの処理結果を欠落なく保持する。
3. When 同一入力と同一設定で再実行したとき, the reg-cli-rust shall 同一の分類結果を返す。
4. The reg-cli-rust shall ヘルプ出力に主要オプションと利用例を提示する。
