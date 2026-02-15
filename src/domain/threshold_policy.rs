use serde::{Deserialize, Serialize};

/// しきい値判定ポリシー
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThresholdPolicy {
  /// 差分ピクセル判定の閾値 (0.0 ~ 1.0)
  pub matching_threshold: f32,
  /// 失敗判定の比率閾値 (0.0 ~ 1.0)
  pub threshold_rate: Option<f32>,
  /// 失敗判定のピクセル数閾値
  pub threshold_pixel: Option<u64>,
}

impl Default for ThresholdPolicy {
  fn default() -> Self {
    Self {
      matching_threshold: 0.0,
      threshold_rate: None,
      threshold_pixel: None,
    }
  }
}

impl ThresholdPolicy {
  /// 新しいしきい値ポリシーを作成する
  pub fn new(
    matching_threshold: f32,
    threshold_rate: Option<f32>,
    threshold_pixel: Option<u64>,
  ) -> Result<Self, ThresholdPolicyError> {
    if !(0.0..=1.0).contains(&matching_threshold) {
      return Err(ThresholdPolicyError::InvalidMatchingThreshold(
        matching_threshold,
      ));
    }
    if let Some(rate) = threshold_rate {
      if !(0.0..=1.0).contains(&rate) {
        return Err(ThresholdPolicyError::InvalidThresholdRate(rate));
      }
    }
    Ok(Self {
      matching_threshold,
      threshold_rate,
      threshold_pixel,
    })
  }

  /// ピクセル数が失敗判定かどうかを判定する
  /// threshold_pixel が指定されている場合は優先する
  pub fn is_failed(&self, diff_pixel_count: u64, total_pixel_count: u64) -> bool {
    if total_pixel_count == 0 {
      return false;
    }

    if let Some(pixel_threshold) = self.threshold_pixel {
      return diff_pixel_count > pixel_threshold;
    }

    if let Some(rate_threshold) = self.threshold_rate {
      let rate = diff_pixel_count as f64 / total_pixel_count as f64;
      return rate > rate_threshold as f64;
    }

    // デフォルト: 差分があれば失敗
    diff_pixel_count > 0
  }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ThresholdPolicyError {
  #[error("Invalid matching_threshold: {0}, must be in range 0.0..=1.0")]
  InvalidMatchingThreshold(f32),
  #[error("Invalid threshold_rate: {0}, must be in range 0.0..=1.0")]
  InvalidThresholdRate(f32),
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_threshold_policy_default() {
    let policy = ThresholdPolicy::default();
    assert_eq!(policy.matching_threshold, 0.0);
    assert_eq!(policy.threshold_rate, None);
    assert_eq!(policy.threshold_pixel, None);
  }

  #[test]
  fn test_threshold_policy_new_valid() {
    let policy = ThresholdPolicy::new(0.5, Some(0.1), Some(100));
    assert!(policy.is_ok());
    let policy = policy.unwrap();
    assert_eq!(policy.matching_threshold, 0.5);
    assert_eq!(policy.threshold_rate, Some(0.1));
    assert_eq!(policy.threshold_pixel, Some(100));
  }

  #[test]
  fn test_threshold_policy_invalid_matching_threshold() {
    let result = ThresholdPolicy::new(1.5, None, None);
    assert!(result.is_err());
  }

  #[test]
  fn test_threshold_policy_invalid_threshold_rate() {
    let result = ThresholdPolicy::new(0.0, Some(1.5), None);
    assert!(result.is_err());
  }

  #[test]
  fn test_is_failed_with_threshold_pixel() {
    let policy = ThresholdPolicy::new(0.0, Some(0.5), Some(100)).unwrap();

    // threshold_pixel が優先される
    assert!(!policy.is_failed(100, 1000)); // 100 <= 100
    assert!(policy.is_failed(101, 1000)); // 101 > 100
  }

  #[test]
  fn test_is_failed_with_threshold_rate() {
    let policy = ThresholdPolicy::new(0.0, Some(0.1), None).unwrap();

    assert!(!policy.is_failed(100, 1000)); // 10% <= 10%
    assert!(policy.is_failed(101, 1000)); // 10.1% > 10%
  }

  #[test]
  fn test_is_failed_default_no_threshold() {
    let policy = ThresholdPolicy::default();

    assert!(!policy.is_failed(0, 1000));
    assert!(policy.is_failed(1, 1000));
  }

  #[test]
  fn test_is_failed_zero_total_pixels() {
    let policy = ThresholdPolicy::default();

    assert!(!policy.is_failed(0, 0));
  }
}
