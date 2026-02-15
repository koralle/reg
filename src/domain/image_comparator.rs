use crate::domain::ThresholdPolicy;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 画像ペア
#[derive(Debug, Clone, PartialEq)]
pub struct ImagePair {
  pub relative_path: PathBuf,
  pub actual_path: PathBuf,
  pub expected_path: PathBuf,
}

/// 画像差分結果
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImageDiffResult {
  pub relative_path: PathBuf,
  pub passed: bool,
  pub diff_pixel_count: u64,
  pub total_pixel_count: u64,
  pub diff_path: Option<PathBuf>,
  pub error: Option<String>,
}

impl ImageDiffResult {
  pub fn passed(relative_path: PathBuf) -> Self {
    Self {
      relative_path,
      passed: true,
      diff_pixel_count: 0,
      total_pixel_count: 0,
      diff_path: None,
      error: None,
    }
  }

  pub fn failed(relative_path: PathBuf, diff_pixel_count: u64, total_pixel_count: u64) -> Self {
    Self {
      relative_path,
      passed: false,
      diff_pixel_count,
      total_pixel_count,
      diff_path: None,
      error: None,
    }
  }

  pub fn with_error(relative_path: PathBuf, error: String) -> Self {
    Self {
      relative_path,
      passed: false,
      diff_pixel_count: 0,
      total_pixel_count: 0,
      diff_path: None,
      error: Some(error),
    }
  }
}

/// 画像比較サービス trait
pub trait ImageComparatorService {
  fn compare(&self, pair: &ImagePair, policy: &ThresholdPolicy) -> ImageDiffResult;
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_image_diff_result_passed() {
    let result = ImageDiffResult::passed(PathBuf::from("test.png"));
    assert!(result.passed);
    assert_eq!(result.diff_pixel_count, 0);
  }

  #[test]
  fn test_image_diff_result_failed() {
    let result = ImageDiffResult::failed(PathBuf::from("test.png"), 100, 1000);
    assert!(!result.passed);
    assert_eq!(result.diff_pixel_count, 100);
    assert_eq!(result.total_pixel_count, 1000);
  }

  #[test]
  fn test_image_diff_result_with_error() {
    let result = ImageDiffResult::with_error(PathBuf::from("test.png"), "error".to_string());
    assert!(!result.passed);
    assert!(result.error.is_some());
  }
}
