use std::path::PathBuf;

/// 実行モード
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionMode {
  Compare,
  Update,
  FromJson,
}

/// CLI コマンド
#[derive(Debug, Clone, PartialEq)]
pub struct CliCommand {
  /// 実行モード
  pub mode: ExecutionMode,
  /// actual ディレクトリ
  pub actual_dir: PathBuf,
  /// expected ディレクトリ
  pub expected_dir: PathBuf,
  /// diff 出力ディレクトリ
  pub diff_dir: Option<PathBuf>,
  /// JSON 出力先
  pub json_output: Option<PathBuf>,
  /// HTML 出力先
  pub html_output: Option<PathBuf>,
  /// from-json 入力
  pub json_input: Option<PathBuf>,
  /// 並列度
  pub concurrency: Option<usize>,
  /// ログレベル
  pub log_level: LogLevel,
  /// 終了ポリシー
  pub exit_policy: ExitPolicyCli,
  /// しきい値ポリシー
  pub threshold_policy: ThresholdPolicyCli,
}

/// ログレベル
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
  Quiet,
  Default,
  Verbose,
}

/// 終了ポリシー (CLI 版)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExitPolicyCli {
  pub ignore_change: bool,
  pub extended_errors: bool,
}

impl Default for ExitPolicyCli {
  fn default() -> Self {
    Self {
      ignore_change: false,
      extended_errors: false,
    }
  }
}

/// しきい値ポリシー (CLI 版)
#[derive(Debug, Clone, PartialEq)]
pub struct ThresholdPolicyCli {
  pub matching_threshold: f32,
  pub threshold_rate: Option<f32>,
  pub threshold_pixel: Option<u64>,
}

impl Default for ThresholdPolicyCli {
  fn default() -> Self {
    Self {
      matching_threshold: 0.0,
      threshold_rate: None,
      threshold_pixel: None,
    }
  }
}

/// CLI 入力エラー
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CliInputError {
  #[error("Missing required argument: {0}")]
  MissingArgument(String),

  #[error("Invalid threshold value: {0}")]
  InvalidThreshold(String),

  #[error("Mutually exclusive arguments: {0}")]
  MutuallyExclusive(String),

  #[error("Input directory does not exist: {0}")]
  InputDirectoryNotFound(String),

  #[error("Cannot specify both --verbose and --quiet")]
  VerboseAndQuiet,

  #[error("Invalid concurrency value: {0}")]
  InvalidConcurrency(String),

  #[error("Invalid argument: {0}")]
  InvalidArgument(String),
}
