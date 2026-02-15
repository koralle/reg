use std::path::Path;

/// ファイルシステムゲートウェイ
pub struct FileSystemGateway;

impl FileSystemGateway {
  /// ディレクトリが存在するか確認
  pub fn directory_exists(path: &Path) -> bool {
    path.exists() && path.is_dir()
  }

  /// ファイルが存在するか確認
  pub fn file_exists(path: &Path) -> bool {
    path.exists() && path.is_file()
  }

  /// ディレクトリを作成
  pub fn create_dir_all(path: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(path)
  }

  /// ファイルをコピー
  pub fn copy_file(from: &Path, to: &Path) -> std::io::Result<u64> {
    std::fs::copy(from, to)
  }

  /// ファイルを読み込む
  pub fn read_file(path: &Path) -> std::io::Result<String> {
    std::fs::read_to_string(path)
  }

  /// ファイルに書き込む
  pub fn write_file(path: &Path, content: &str) -> std::io::Result<()> {
    std::fs::write(path, content)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use tempfile::tempdir;

  #[test]
  fn test_directory_exists() {
    let dir = tempdir().unwrap();
    assert!(FileSystemGateway::directory_exists(dir.path()));
    assert!(!FileSystemGateway::directory_exists(Path::new(
      "/nonexistent"
    )));
  }

  #[test]
  fn test_file_exists() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("test.txt");
    std::fs::write(&file_path, "test").unwrap();
    assert!(FileSystemGateway::file_exists(&file_path));
    assert!(!FileSystemGateway::file_exists(Path::new(
      "/nonexistent.txt"
    )));
  }
}
