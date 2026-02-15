use crate::domain::RunSummary;
use askama::Template;
use std::path::Path;

/// HTML レポートモデル
#[derive(Debug, Clone, Template)]
#[template(path = "report.html")]
pub struct HtmlReportModel {
  pub passed_items: Vec<String>,
  pub failed_items: Vec<String>,
  pub new_items: Vec<String>,
  pub deleted_items: Vec<String>,
}

impl HtmlReportModel {
  pub fn from_summary(summary: &RunSummary) -> Self {
    Self {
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

/// レポートレンダーエラー
#[derive(Debug, thiserror::Error)]
pub enum ReportRenderError {
  #[error("Template error: {0}")]
  TemplateError(String),

  #[error("IO error: {0}")]
  IoError(#[from] std::io::Error),
}

/// HTML レポートライター
pub struct HtmlReportWriter;

impl HtmlReportWriter {
  /// HTML レポートをレンダリングする
  pub fn render(model: &HtmlReportModel) -> Result<String, ReportRenderError> {
    model
      .render()
      .map_err(|e| ReportRenderError::TemplateError(e.to_string()))
  }

  /// HTML レポートを書き込む
  pub fn write(path: &Path, html: &str) -> Result<(), ReportRenderError> {
    if let Some(parent) = path.parent() {
      std::fs::create_dir_all(parent)?;
    }

    std::fs::write(path, html)?;
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::path::PathBuf;

  #[test]
  fn test_html_report_model_creation() {
    let summary = RunSummary {
      passed_items: vec![PathBuf::from("a.png")],
      failed_items: vec![],
      new_items: vec![],
      deleted_items: vec![],
      errors: vec![],
    };

    let model = HtmlReportModel::from_summary(&summary);
    assert_eq!(model.passed_items, vec!["a.png"]);
  }
}
