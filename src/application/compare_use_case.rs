use crate::application::ComparePlan;
use crate::domain::{CatalogEntry, ImageDiffResult, ImagePair, RunSummary, ThresholdPolicy};
use crate::infrastructure::{BlazediffAdapter, InputCatalogService};
use crate::infrastructure::input_catalog_service::CatalogError;
use rayon::prelude::*;

/// 比較実行結果
#[derive(Debug, Clone)]
pub struct ComparisonBatchResult {
  pub summary: RunSummary,
  pub diff_results: Vec<ImageDiffResult>,
}

/// 比較エラー
#[derive(Debug, thiserror::Error)]
pub enum CompareError {
  #[error("Catalog generation failed: {0}")]
  CatalogError(#[from] CatalogError),

  #[error("Comparison failed: {0}")]
  ComparisonFailed(String),

  #[error("IO error: {0}")]
  IoError(#[from] std::io::Error),
}

/// 比較ユースケース
pub struct CompareUseCase {
  catalog_service: InputCatalogService,
  comparator: BlazediffAdapter,
}

impl CompareUseCase {
  pub fn new() -> Self {
    Self {
      catalog_service: InputCatalogService,
      comparator: BlazediffAdapter,
    }
  }

  /// 比較を実行する
  pub fn run(&self, plan: ComparePlan) -> Result<ComparisonBatchResult, CompareError> {
    // カタログ生成
    let catalog = self
      .catalog_service
      .collect(&plan.actual_dir, &plan.expected_dir)?;

    // 並列比較実行
    let diff_results = self.compare_all(&catalog, &plan.threshold_policy, &plan.diff_dir);

    // 結果集約
    let aggregator = crate::domain::ResultAggregator::new(plan.threshold_policy);
    let summary = aggregator.aggregate(&catalog, &diff_results);

    Ok(ComparisonBatchResult {
      summary,
      diff_results,
    })
  }

  fn compare_all(
    &self,
    catalog: &[CatalogEntry],
    policy: &ThresholdPolicy,
    diff_dir: &Option<std::path::PathBuf>,
  ) -> Vec<ImageDiffResult> {
    let paired_entries: Vec<_> = catalog
      .iter()
      .filter(|e| e.kind == crate::domain::CatalogEntryKind::Paired)
      .collect();

    paired_entries
      .par_iter()
      .map(|entry| {
        let pair = ImagePair {
          relative_path: entry.relative_path.clone(),
          actual_path: entry.actual_path.clone().unwrap(),
          expected_path: entry.expected_path.clone().unwrap(),
        };
        self.comparator.compare(&pair, policy, diff_dir.as_deref())
      })
      .collect()
  }
}

impl Default for CompareUseCase {
  fn default() -> Self {
    Self::new()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_compare_use_case_creation() {
    let _use_case = CompareUseCase::new();
  }
}
