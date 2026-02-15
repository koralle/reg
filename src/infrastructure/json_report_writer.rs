use crate::domain::{ReasonCode, RunSummary};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// JSON レポートモデル
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonReportModel {
  pub exit_code: i32,
  pub reason_code: ReasonCode,
  pub passed_items: Vec<String>,
  pub failed_items: Vec<String>,
  pub new_items: Vec<String>,
  pub deleted_items: Vec<String>,
}

impl JsonReportModel {
  pub fn from_summary(summary: &RunSummary, exit_code: i32, reason_code: ReasonCode) -> Self {
    Self {
      exit_code,
      reason_code,
      passed_items: summary
        .passed_items
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect(),
      failed_items: summary
        .failed_items
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect(),
      new_items: summary
        .new_items
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect(),
      deleted_items: summary
        .deleted_items
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect(),
    }
  }
}

/// レポート書き込みエラー
#[derive(Debug, thiserror::Error)]
pub enum ReportWriteError {
  #[error("IO error: {0}")]
  IoError(#[from] std::io::Error),

  #[error("Serialization error: {0}")]
  SerializationError(String),
}

/// JSON レポートライター
pub struct JsonReportWriter;

impl JsonReportWriter {
  /// JSON レポートを書き込む
  pub fn write(path: &Path, model: &JsonReportModel) -> Result<(), ReportWriteError> {
    let content = serde_json::to_string_pretty(model)
      .map_err(|e| ReportWriteError::SerializationError(e.to_string()))?;

    if let Some(parent) = path.parent() {
      std::fs::create_dir_all(parent)?;
    }

    std::fs::write(path, content)?;
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::path::PathBuf;
  use tempfile::tempdir;

  #[test]
  fn test_json_report_model_creation() {
    let summary = RunSummary {
      passed_items: vec![PathBuf::from("a.png")],
      failed_items: vec![],
      new_items: vec![],
      deleted_items: vec![],
      errors: vec![],
    };

    let model = JsonReportModel::from_summary(&summary, 0, ReasonCode::Ok);

    assert_eq!(model.exit_code, 0);
    assert_eq!(model.reason_code, ReasonCode::Ok);
    assert_eq!(model.passed_items, vec!["a.png"]);
  }

  #[test]
  fn test_json_report_write() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("report.json");

    let summary = RunSummary::default();
    let model = JsonReportModel::from_summary(&summary, 0, ReasonCode::Ok);

    JsonReportWriter::write(&path, &model).unwrap();
    assert!(path.exists());

    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("\"exit_code\": 0"));
  }
}
