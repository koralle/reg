use crate::domain::{ImageComparatorService, ImageDiffResult, ImagePair, ThresholdPolicy};
use std::path::Path;

/// blazediff アダプタ
pub struct BlazediffAdapter;

impl BlazediffAdapter {
  pub fn new() -> Self {
    Self
  }

  /// 画像を比較する
  pub fn compare(
    &self,
    pair: &ImagePair,
    policy: &ThresholdPolicy,
    diff_dir: Option<&Path>,
  ) -> ImageDiffResult {
    let actual = match image::open(&pair.actual_path) {
      Ok(img) => img.to_rgba8(),
      Err(e) => {
        return ImageDiffResult::with_error(
          pair.relative_path.clone(),
          format!("Failed to load actual image: {}", e),
        );
      }
    };

    let expected = match image::open(&pair.expected_path) {
      Ok(img) => img.to_rgba8(),
      Err(e) => {
        return ImageDiffResult::with_error(
          pair.relative_path.clone(),
          format!("Failed to load expected image: {}", e),
        );
      }
    };

    // 画像サイズの確認
    if actual.width() != expected.width() || actual.height() != expected.height() {
      return ImageDiffResult::with_error(
        pair.relative_path.clone(),
        format!(
          "Image size mismatch: actual {}x{}, expected {}x{}",
          actual.width(),
          actual.height(),
          expected.width(),
          expected.height()
        ),
      );
    }

    let width = actual.width();
    let height = actual.height();
    let total_pixels = (width * height) as u64;

    // 差分計算
    let mut diff_pixel_count = 0u64;
    let threshold = (policy.matching_threshold * 255.0) as u8;

    let mut diff_image = image::RgbaImage::new(width, height);

    for y in 0..height {
      for x in 0..width {
        let actual_pixel = actual.get_pixel(x, y);
        let expected_pixel = expected.get_pixel(x, y);

        let is_different = (actual_pixel[0].abs_diff(expected_pixel[0]) > threshold)
          || (actual_pixel[1].abs_diff(expected_pixel[1]) > threshold)
          || (actual_pixel[2].abs_diff(expected_pixel[2]) > threshold);

        if is_different {
          diff_pixel_count += 1;
          // 差分ピクセルを赤色でマーク
          diff_image.put_pixel(x, y, image::Rgba([255, 0, 0, 255]));
        } else {
          diff_image.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
        }
      }
    }

    // 差分画像を保存
    let diff_path = if diff_pixel_count > 0 {
      if let Some(diff_dir) = diff_dir {
        let diff_path = diff_dir.join(&pair.relative_path);
        if let Some(parent) = diff_path.parent() {
          std::fs::create_dir_all(parent).ok();
        }
        diff_image.save(&diff_path).ok();
        Some(diff_path)
      } else {
        None
      }
    } else {
      None
    };

    let passed = !policy.is_failed(diff_pixel_count, total_pixels);

    ImageDiffResult {
      relative_path: pair.relative_path.clone(),
      passed,
      diff_pixel_count,
      total_pixel_count: total_pixels,
      diff_path,
      error: None,
    }
  }
}

impl ImageComparatorService for BlazediffAdapter {
  fn compare(&self, pair: &ImagePair, policy: &ThresholdPolicy) -> ImageDiffResult {
    self.compare(pair, policy, None)
  }
}

impl Default for BlazediffAdapter {
  fn default() -> Self {
    Self::new()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_blazediff_adapter_creation() {
    let _adapter = BlazediffAdapter::new();
  }
}
