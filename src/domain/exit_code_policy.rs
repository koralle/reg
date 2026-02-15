use crate::domain::RunSummary;
use serde::{Deserialize, Serialize};

/// 終了理由コード
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReasonCode {
  Ok,
  DiffDetected,
  ExtendedDiffDetected,
  InvalidInput,
  ReportWriteFailed,
  RuntimeError,
}

/// プロセス終了結果
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessExit {
  pub exit_code: i32,
  pub reason_code: ReasonCode,
}

impl ProcessExit {
  pub fn ok() -> Self {
    Self {
      exit_code: 0,
      reason_code: ReasonCode::Ok,
    }
  }

  pub fn diff_detected() -> Self {
    Self {
      exit_code: 10,
      reason_code: ReasonCode::DiffDetected,
    }
  }

  pub fn extended_diff_detected() -> Self {
    Self {
      exit_code: 11,
      reason_code: ReasonCode::ExtendedDiffDetected,
    }
  }

  pub fn invalid_input() -> Self {
    Self {
      exit_code: 20,
      reason_code: ReasonCode::InvalidInput,
    }
  }

  pub fn report_write_failed() -> Self {
    Self {
      exit_code: 30,
      reason_code: ReasonCode::ReportWriteFailed,
    }
  }

  pub fn runtime_error() -> Self {
    Self {
      exit_code: 40,
      reason_code: ReasonCode::RuntimeError,
    }
  }
}

/// 終了ポリシー
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExitPolicy {
  pub ignore_change: bool,
  pub extended_errors: bool,
}

impl Default for ExitPolicy {
  fn default() -> Self {
    Self {
      ignore_change: false,
      extended_errors: false,
    }
  }
}

/// 終了コード決定サービス
pub struct ExitCodePolicy;

impl ExitCodePolicy {
  pub fn evaluate(summary: &RunSummary, policy: &ExitPolicy) -> ProcessExit {
    // エラーがある場合はランタイムエラー
    if !summary.errors.is_empty() {
      return ProcessExit::runtime_error();
    }

    // 差分がある場合
    if summary.has_failures() {
      if policy.ignore_change {
        return ProcessExit::ok();
      }
      return ProcessExit::diff_detected();
    }

    // new/deleted がある場合
    if summary.has_new_or_deleted() && policy.extended_errors {
      return ProcessExit::extended_diff_detected();
    }

    // 差分があっても ignore_change が有効なら成功
    if summary.has_new_or_deleted() && !policy.ignore_change {
      // extended_errors が無効でも new/deleted は差分として扱わない（仕様通り）
    }

    ProcessExit::ok()
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::domain::ItemError;
  use std::path::PathBuf;

  fn make_summary_with_failed() -> RunSummary {
    RunSummary {
      passed_items: vec![],
      failed_items: vec![PathBuf::from("fail.png")],
      new_items: vec![],
      deleted_items: vec![],
      errors: vec![],
    }
  }

  fn make_summary_with_passed() -> RunSummary {
    RunSummary {
      passed_items: vec![PathBuf::from("pass.png")],
      failed_items: vec![],
      new_items: vec![],
      deleted_items: vec![],
      errors: vec![],
    }
  }

  fn make_summary_with_new() -> RunSummary {
    RunSummary {
      passed_items: vec![],
      failed_items: vec![],
      new_items: vec![PathBuf::from("new.png")],
      deleted_items: vec![],
      errors: vec![],
    }
  }

  fn make_summary_with_deleted() -> RunSummary {
    RunSummary {
      passed_items: vec![],
      failed_items: vec![],
      new_items: vec![],
      deleted_items: vec![PathBuf::from("deleted.png")],
      errors: vec![],
    }
  }

  fn make_summary_with_error() -> RunSummary {
    RunSummary {
      passed_items: vec![],
      failed_items: vec![],
      new_items: vec![],
      deleted_items: vec![],
      errors: vec![ItemError {
        relative_path: PathBuf::from("error.png"),
        message: "error".to_string(),
      }],
    }
  }

  #[test]
  fn test_exit_code_ok() {
    let exit = ProcessExit::ok();
    assert_eq!(exit.exit_code, 0);
    assert_eq!(exit.reason_code, ReasonCode::Ok);
  }

  #[test]
  fn test_exit_code_diff_detected() {
    let exit = ProcessExit::diff_detected();
    assert_eq!(exit.exit_code, 10);
    assert_eq!(exit.reason_code, ReasonCode::DiffDetected);
  }

  #[test]
  fn test_exit_code_extended_diff_detected() {
    let exit = ProcessExit::extended_diff_detected();
    assert_eq!(exit.exit_code, 11);
    assert_eq!(exit.reason_code, ReasonCode::ExtendedDiffDetected);
  }

  #[test]
  fn test_evaluate_passed() {
    let summary = make_summary_with_passed();
    let policy = ExitPolicy::default();
    let result = ExitCodePolicy::evaluate(&summary, &policy);
    assert_eq!(result.exit_code, 0);
  }

  #[test]
  fn test_evaluate_failed_without_ignore() {
    let summary = make_summary_with_failed();
    let policy = ExitPolicy {
      ignore_change: false,
      extended_errors: false,
    };
    let result = ExitCodePolicy::evaluate(&summary, &policy);
    assert_eq!(result.exit_code, 10);
    assert_eq!(result.reason_code, ReasonCode::DiffDetected);
  }

  #[test]
  fn test_evaluate_failed_with_ignore() {
    let summary = make_summary_with_failed();
    let policy = ExitPolicy {
      ignore_change: true,
      extended_errors: false,
    };
    let result = ExitCodePolicy::evaluate(&summary, &policy);
    assert_eq!(result.exit_code, 0);
  }

  #[test]
  fn test_evaluate_new_with_extended_errors() {
    let summary = make_summary_with_new();
    let policy = ExitPolicy {
      ignore_change: false,
      extended_errors: true,
    };
    let result = ExitCodePolicy::evaluate(&summary, &policy);
    assert_eq!(result.exit_code, 11);
    assert_eq!(result.reason_code, ReasonCode::ExtendedDiffDetected);
  }

  #[test]
  fn test_evaluate_deleted_with_extended_errors() {
    let summary = make_summary_with_deleted();
    let policy = ExitPolicy {
      ignore_change: false,
      extended_errors: true,
    };
    let result = ExitCodePolicy::evaluate(&summary, &policy);
    assert_eq!(result.exit_code, 11);
    assert_eq!(result.reason_code, ReasonCode::ExtendedDiffDetected);
  }

  #[test]
  fn test_evaluate_error() {
    let summary = make_summary_with_error();
    let policy = ExitPolicy::default();
    let result = ExitCodePolicy::evaluate(&summary, &policy);
    assert_eq!(result.exit_code, 40);
    assert_eq!(result.reason_code, ReasonCode::RuntimeError);
  }
}
