use crate::domain::{CatalogEntry, CatalogEntryKind};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// 入力カタログサービス
pub struct InputCatalogService;

/// カタログエラー
#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
  #[error("Directory not found: {0}")]
  DirectoryNotFound(PathBuf),

  #[error("Failed to read directory: {0}")]
  ReadError(String),
}

impl InputCatalogService {
  /// actual と expected ディレクトリからカタログを生成する
  pub fn collect(
    &self,
    actual_dir: &Path,
    expected_dir: &Path,
  ) -> Result<Vec<CatalogEntry>, CatalogError> {
    if !actual_dir.exists() {
      return Err(CatalogError::DirectoryNotFound(actual_dir.to_path_buf()));
    }
    if !expected_dir.exists() {
      return Err(CatalogError::DirectoryNotFound(expected_dir.to_path_buf()));
    }

    let actual_files = self.collect_image_files(actual_dir)?;
    let expected_files = self.collect_image_files(expected_dir)?;

    let mut catalog = Vec::new();

    // actual にあるファイル
    for relative_path in &actual_files {
      if expected_files.contains(relative_path) {
        // 両方にある
        catalog.push(CatalogEntry {
          relative_path: relative_path.clone(),
          kind: CatalogEntryKind::Paired,
          actual_path: Some(actual_dir.join(relative_path)),
          expected_path: Some(expected_dir.join(relative_path)),
        });
      } else {
        // actual だけにある
        catalog.push(CatalogEntry {
          relative_path: relative_path.clone(),
          kind: CatalogEntryKind::NewOnly,
          actual_path: Some(actual_dir.join(relative_path)),
          expected_path: None,
        });
      }
    }

    // expected だけにあるファイル
    for relative_path in &expected_files {
      if !actual_files.contains(relative_path) {
        catalog.push(CatalogEntry {
          relative_path: relative_path.clone(),
          kind: CatalogEntryKind::DeletedOnly,
          actual_path: None,
          expected_path: Some(expected_dir.join(relative_path)),
        });
      }
    }

    // 決定的な順序を保証
    catalog.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

    Ok(catalog)
  }

  fn collect_image_files(&self, dir: &Path) -> Result<HashSet<PathBuf>, CatalogError> {
    let mut files = HashSet::new();

    let walker = WalkDir::new(dir)
      .follow_links(false)
      .into_iter()
      .filter_map(|e| e.ok());

    for entry in walker {
      let path = entry.path();
      if path.is_file() && self.is_image_file(path) {
        if let Ok(relative) = path.strip_prefix(dir) {
          files.insert(relative.to_path_buf());
        }
      }
    }

    Ok(files)
  }

  fn is_image_file(&self, path: &Path) -> bool {
    let extensions = ["png", "jpg", "jpeg", "gif", "bmp", "webp"];
    path
      .extension()
      .and_then(|ext| ext.to_str())
      .map(|ext| extensions.contains(&ext.to_lowercase().as_str()))
      .unwrap_or(false)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::fs;
  use tempfile::tempdir;

  #[test]
  fn test_collect_paired_images() {
    let actual_dir = tempdir().unwrap();
    let expected_dir = tempdir().unwrap();

    fs::write(actual_dir.path().join("test.png"), "actual").unwrap();
    fs::write(expected_dir.path().join("test.png"), "expected").unwrap();

    let service = InputCatalogService;
    let catalog = service
      .collect(actual_dir.path(), expected_dir.path())
      .unwrap();

    assert_eq!(catalog.len(), 1);
    assert_eq!(catalog[0].kind, CatalogEntryKind::Paired);
  }

  #[test]
  fn test_collect_new_images() {
    let actual_dir = tempdir().unwrap();
    let expected_dir = tempdir().unwrap();

    fs::write(actual_dir.path().join("new.png"), "new").unwrap();

    let service = InputCatalogService;
    let catalog = service
      .collect(actual_dir.path(), expected_dir.path())
      .unwrap();

    assert_eq!(catalog.len(), 1);
    assert_eq!(catalog[0].kind, CatalogEntryKind::NewOnly);
  }

  #[test]
  fn test_collect_deleted_images() {
    let actual_dir = tempdir().unwrap();
    let expected_dir = tempdir().unwrap();

    fs::write(expected_dir.path().join("deleted.png"), "deleted").unwrap();

    let service = InputCatalogService;
    let catalog = service
      .collect(actual_dir.path(), expected_dir.path())
      .unwrap();

    assert_eq!(catalog.len(), 1);
    assert_eq!(catalog[0].kind, CatalogEntryKind::DeletedOnly);
  }

  #[test]
  fn test_collect_sorted_output() {
    let actual_dir = tempdir().unwrap();
    let expected_dir = tempdir().unwrap();

    fs::write(actual_dir.path().join("z.png"), "z").unwrap();
    fs::write(actual_dir.path().join("a.png"), "a").unwrap();
    fs::write(expected_dir.path().join("z.png"), "z").unwrap();
    fs::write(expected_dir.path().join("a.png"), "a").unwrap();

    let service = InputCatalogService;
    let catalog = service
      .collect(actual_dir.path(), expected_dir.path())
      .unwrap();

    assert_eq!(catalog[0].relative_path, PathBuf::from("a.png"));
    assert_eq!(catalog[1].relative_path, PathBuf::from("z.png"));
  }
}
