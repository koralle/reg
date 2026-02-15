use crate::infrastructure::JsonReportModel;
use std::path::Path;

/// レポート読み込みエラー
#[derive(Debug, thiserror::Error)]
pub enum ReportReadError {
  #[error("IO error: {0}")]
  IoError(#[from] std::io::Error),

  #[error("JSON parse error: {0}")]
  ParseError(String),
}

/// JSON レポートリーダー
pub struct JsonReportReader;

impl JsonReportReader {
  /// JSON レポートを読み込む
  pub fn read(&self, path: &Path) -> Result<JsonReportModel, ReportReadError> {
    let content = std::fs::read_to_string(path)?;
    let model: JsonReportModel =
      serde_json::from_str(&content).map_err(|e| ReportReadError::ParseError(e.to_string()))?;
    Ok(model)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::domain::ReasonCode;
  use tempfile::tempdir;

  #[test]
  fn test_json_report_reader() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("report.json");

    let model = JsonReportModel {
      exit_code: 0,
      reason_code: ReasonCode::Ok,
      passed_items: vec!["a.png".to_string()],
      failed_items: vec![],
      new_items: vec![],
      deleted_items: vec![],
    };

    let content = serde_json::to_string_pretty(&model).unwrap();
    std::fs::write(&path, content).unwrap();

    let reader = JsonReportReader;
    let read_model = reader.read(&path).unwrap();

    assert_eq!(read_model.exit_code, 0);
    assert_eq!(read_model.passed_items, vec!["a.png"]);
  }
}
