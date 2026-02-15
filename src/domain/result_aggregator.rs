use crate::domain::{ImageDiffResult, ThresholdPolicy};
use std::path::PathBuf;

/// カタログエントリ種別
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogEntryKind {
  Paired,
  NewOnly,
  DeletedOnly,
}

/// カタログエントリ
#[derive(Debug, Clone, PartialEq)]
pub struct CatalogEntry {
  pub relative_path: PathBuf,
  pub kind: CatalogEntryKind,
  pub actual_path: Option<PathBuf>,
  pub expected_path: Option<PathBuf>,
}

/// 分類されたアイテム
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassifiedItem {
  pub relative_path: PathBuf,
  pub classification: ItemClassification,
}

/// アイテム分類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemClassification {
  Passed,
  Failed,
  New,
  Deleted,
}

/// 実行サマリ
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunSummary {
  pub passed_items: Vec<PathBuf>,
  pub failed_items: Vec<PathBuf>,
  pub new_items: Vec<PathBuf>,
  pub deleted_items: Vec<PathBuf>,
  pub errors: Vec<ItemError>,
}

impl RunSummary {
  pub fn total_count(&self) -> usize {
    self.passed_items.len()
      + self.failed_items.len()
      + self.new_items.len()
      + self.deleted_items.len()
  }

  pub fn has_failures(&self) -> bool {
    !self.failed_items.is_empty() || !self.errors.is_empty()
  }

  pub fn has_new_or_deleted(&self) -> bool {
    !self.new_items.is_empty() || !self.deleted_items.is_empty()
  }
}

/// アイテムエラー
#[derive(Debug, Clone, PartialEq)]
pub struct ItemError {
  pub relative_path: PathBuf,
  pub message: String,
}

/// 結果集約サービス
pub struct ResultAggregator {
  #[allow(dead_code)]
  policy: ThresholdPolicy,
}

impl ResultAggregator {
  pub fn new(policy: ThresholdPolicy) -> Self {
    Self { policy }
  }

  /// カタログエントリと比較結果を集約して分類する
  pub fn aggregate(
    &self,
    catalog: &[CatalogEntry],
    diff_results: &[ImageDiffResult],
  ) -> RunSummary {
    let mut summary = RunSummary::default();

    for entry in catalog {
      let relative_path = entry.relative_path.clone();

      match entry.kind {
        CatalogEntryKind::Paired => {
          // 対応する比較結果を探す
          if let Some(result) = diff_results
            .iter()
            .find(|r| r.relative_path == relative_path)
          {
            if result.error.is_some() {
              summary.errors.push(ItemError {
                relative_path: relative_path.clone(),
                message: result.error.clone().unwrap(),
              });
            } else if result.passed {
              summary.passed_items.push(relative_path);
            } else {
              summary.failed_items.push(relative_path);
            }
          }
        }
        CatalogEntryKind::NewOnly => {
          summary.new_items.push(relative_path);
        }
        CatalogEntryKind::DeletedOnly => {
          summary.deleted_items.push(relative_path);
        }
      }
    }

    // 決定的な順序を保証するためにソート
    summary.passed_items.sort();
    summary.failed_items.sort();
    summary.new_items.sort();
    summary.deleted_items.sort();
    summary
      .errors
      .sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

    summary
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_run_summary_total_count() {
    let summary = RunSummary {
      passed_items: vec![PathBuf::from("a.png")],
      failed_items: vec![PathBuf::from("b.png")],
      new_items: vec![PathBuf::from("c.png")],
      deleted_items: vec![PathBuf::from("d.png")],
      errors: vec![],
    };
    assert_eq!(summary.total_count(), 4);
  }

  #[test]
  fn test_run_summary_has_failures() {
    let summary = RunSummary {
      passed_items: vec![PathBuf::from("a.png")],
      failed_items: vec![PathBuf::from("b.png")],
      new_items: vec![],
      deleted_items: vec![],
      errors: vec![],
    };
    assert!(summary.has_failures());

    let summary = RunSummary {
      passed_items: vec![PathBuf::from("a.png")],
      failed_items: vec![],
      new_items: vec![],
      deleted_items: vec![],
      errors: vec![],
    };
    assert!(!summary.has_failures());
  }

  #[test]
  fn test_result_aggregator_paired_passed() {
    let policy = ThresholdPolicy::default();
    let aggregator = ResultAggregator::new(policy);

    let catalog = vec![CatalogEntry {
      relative_path: PathBuf::from("test.png"),
      kind: CatalogEntryKind::Paired,
      actual_path: Some(PathBuf::from("actual/test.png")),
      expected_path: Some(PathBuf::from("expected/test.png")),
    }];

    let diff_results = vec![ImageDiffResult::passed(PathBuf::from("test.png"))];

    let summary = aggregator.aggregate(&catalog, &diff_results);
    assert_eq!(summary.passed_items.len(), 1);
    assert_eq!(summary.failed_items.len(), 0);
  }

  #[test]
  fn test_result_aggregator_paired_failed() {
    let policy = ThresholdPolicy::default();
    let aggregator = ResultAggregator::new(policy);

    let catalog = vec![CatalogEntry {
      relative_path: PathBuf::from("test.png"),
      kind: CatalogEntryKind::Paired,
      actual_path: Some(PathBuf::from("actual/test.png")),
      expected_path: Some(PathBuf::from("expected/test.png")),
    }];

    let diff_results = vec![ImageDiffResult::failed(
      PathBuf::from("test.png"),
      100,
      1000,
    )];

    let summary = aggregator.aggregate(&catalog, &diff_results);
    assert_eq!(summary.passed_items.len(), 0);
    assert_eq!(summary.failed_items.len(), 1);
  }

  #[test]
  fn test_result_aggregator_new_and_deleted() {
    let policy = ThresholdPolicy::default();
    let aggregator = ResultAggregator::new(policy);

    let catalog = vec![
      CatalogEntry {
        relative_path: PathBuf::from("new.png"),
        kind: CatalogEntryKind::NewOnly,
        actual_path: Some(PathBuf::from("actual/new.png")),
        expected_path: None,
      },
      CatalogEntry {
        relative_path: PathBuf::from("deleted.png"),
        kind: CatalogEntryKind::DeletedOnly,
        actual_path: None,
        expected_path: Some(PathBuf::from("expected/deleted.png")),
      },
    ];

    let summary = aggregator.aggregate(&catalog, &[]);
    assert_eq!(summary.new_items.len(), 1);
    assert_eq!(summary.deleted_items.len(), 1);
  }

  #[test]
  fn test_result_aggregator_sorted_output() {
    let policy = ThresholdPolicy::default();
    let aggregator = ResultAggregator::new(policy);

    let catalog = vec![
      CatalogEntry {
        relative_path: PathBuf::from("z.png"),
        kind: CatalogEntryKind::Paired,
        actual_path: Some(PathBuf::from("actual/z.png")),
        expected_path: Some(PathBuf::from("expected/z.png")),
      },
      CatalogEntry {
        relative_path: PathBuf::from("a.png"),
        kind: CatalogEntryKind::Paired,
        actual_path: Some(PathBuf::from("actual/a.png")),
        expected_path: Some(PathBuf::from("expected/a.png")),
      },
    ];

    let diff_results = vec![
      ImageDiffResult::passed(PathBuf::from("z.png")),
      ImageDiffResult::passed(PathBuf::from("a.png")),
    ];

    let summary = aggregator.aggregate(&catalog, &diff_results);
    assert_eq!(
      summary.passed_items,
      vec![PathBuf::from("a.png"), PathBuf::from("z.png")]
    );
  }
}
