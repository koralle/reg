use crate::application::UpdatePlan;
use crate::domain::{CatalogEntry, RunSummary};
use crate::infrastructure::InputCatalogService;
use crate::infrastructure::input_catalog_service::CatalogError;
use std::path::Path;

/// 更新エラー
#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
  #[error("Catalog generation failed: {0}")]
  CatalogError(#[from] CatalogError),

  #[error("Copy failed: {0}")]
  CopyFailed(String),

  #[error("IO error: {0}")]
  IoError(#[from] std::io::Error),
}

/// 更新ユースケース
pub struct UpdateUseCase {
  catalog_service: InputCatalogService,
}

impl UpdateUseCase {
  pub fn new() -> Self {
    Self {
      catalog_service: InputCatalogService,
    }
  }

  /// 更新を実行する
  pub fn run(&self, plan: UpdatePlan) -> Result<RunSummary, UpdateError> {
    // カタログ生成
    let catalog = self
      .catalog_service
      .collect(&plan.actual_dir, &plan.expected_dir)?;

    // actual を expected へコピー
    self.copy_all_actual_to_expected(&catalog, &plan.actual_dir, &plan.expected_dir)?;

    // サマリ生成
    let summary = self.build_summary(&catalog);
    Ok(summary)
  }

  fn copy_all_actual_to_expected(
    &self,
    catalog: &[CatalogEntry],
    _actual_dir: &Path,
    expected_dir: &Path,
  ) -> Result<(), UpdateError> {
    for entry in catalog {
      if entry.kind == crate::domain::CatalogEntryKind::DeletedOnly {
        // deleted アイテムは expected 側を削除
        if let Some(expected_path) = &entry.expected_path {
          std::fs::remove_file(expected_path).ok();
        }
      } else if let Some(actual_path) = &entry.actual_path {
        // actual を expected へコピー
        let expected_path = expected_dir.join(&entry.relative_path);
        if let Some(parent) = expected_path.parent() {
          std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(actual_path, &expected_path)?;
      }
    }
    Ok(())
  }

  fn build_summary(&self, catalog: &[CatalogEntry]) -> RunSummary {
    let mut summary = RunSummary::default();

    for entry in catalog {
      match entry.kind {
        crate::domain::CatalogEntryKind::Paired => {
          summary.passed_items.push(entry.relative_path.clone());
        }
        crate::domain::CatalogEntryKind::NewOnly => {
          summary.new_items.push(entry.relative_path.clone());
        }
        crate::domain::CatalogEntryKind::DeletedOnly => {
          // deleted は expected から削除されたので、何もしない
        }
      }
    }

    summary.passed_items.sort();
    summary.new_items.sort();

    summary
  }
}

impl Default for UpdateUseCase {
  fn default() -> Self {
    Self::new()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_update_use_case_creation() {
    let _use_case = UpdateUseCase::new();
  }
}
