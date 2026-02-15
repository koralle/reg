use crate::application::ReportOnlyPlan;
use crate::domain::RunSummary;
use crate::infrastructure::JsonReportReader;
use crate::infrastructure::json_report_reader::ReportReadError;
use std::path::PathBuf;

/// レポート専用モードの結果
#[derive(Debug, Clone)]
pub struct ReportArtifacts {
  pub summary: RunSummary,
}

/// レポート専用エラー
#[derive(Debug, thiserror::Error)]
pub enum ReportOnlyError {
  #[error("JSON parse error: {0}")]
  JsonParseError(String),

  #[error("Invalid JSON format: {0}")]
  InvalidFormat(String),

  #[error("IO error: {0}")]
  IoError(#[from] std::io::Error),

  #[error("Read error: {0}")]
  ReadError(#[from] ReportReadError),
}

/// レポート専用ユースケース
pub struct ReportOnlyUseCase;

impl ReportOnlyUseCase {
  pub fn new() -> Self {
    Self
  }

  /// レポートを再生成する
  pub fn run(&self, plan: ReportOnlyPlan) -> Result<ReportArtifacts, ReportOnlyError> {
    // JSON を読み込む
    let reader = JsonReportReader;
    let json_model = reader.read(&plan.json_input)?;

    // サマリを生成
    let summary = RunSummary {
      passed_items: json_model.passed_items.iter().map(PathBuf::from).collect(),
      failed_items: json_model.failed_items.iter().map(PathBuf::from).collect(),
      new_items: json_model.new_items.iter().map(PathBuf::from).collect(),
      deleted_items: json_model.deleted_items.iter().map(PathBuf::from).collect(),
      errors: vec![],
    };

    Ok(ReportArtifacts { summary })
  }
}

impl Default for ReportOnlyUseCase {
  fn default() -> Self {
    Self::new()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_report_only_use_case_creation() {
    let _use_case = ReportOnlyUseCase::new();
  }
}
