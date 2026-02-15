use crate::cli::{CliCommand, ExecutionMode, ExitPolicyCli, ThresholdPolicyCli};
use crate::domain::{ExitPolicy, ThresholdPolicy};
use std::path::PathBuf;

/// 実行計画
#[derive(Debug, Clone)]
pub enum ExecutionPlan {
  Compare(ComparePlan),
  Update(UpdatePlan),
  ReportOnly(ReportOnlyPlan),
}

/// 比較モードの実行計画
#[derive(Debug, Clone)]
pub struct ComparePlan {
  pub actual_dir: PathBuf,
  pub expected_dir: PathBuf,
  pub diff_dir: Option<PathBuf>,
  pub json_output: Option<PathBuf>,
  pub html_output: Option<PathBuf>,
  pub concurrency: usize,
  pub exit_policy: ExitPolicy,
  pub threshold_policy: ThresholdPolicy,
}

/// 更新モードの実行計画
#[derive(Debug, Clone)]
pub struct UpdatePlan {
  pub actual_dir: PathBuf,
  pub expected_dir: PathBuf,
  pub diff_dir: Option<PathBuf>,
  pub json_output: Option<PathBuf>,
  pub html_output: Option<PathBuf>,
  pub concurrency: usize,
  pub threshold_policy: ThresholdPolicy,
}

/// レポート専用モードの実行計画
#[derive(Debug, Clone)]
pub struct ReportOnlyPlan {
  pub json_input: PathBuf,
  pub diff_dir: Option<PathBuf>,
  pub json_output: Option<PathBuf>,
  pub html_output: Option<PathBuf>,
}

/// 計画エラー
#[derive(Debug, Clone, thiserror::Error)]
pub enum PlanError {
  #[error("Input validation failed: {0}")]
  ValidationFailed(String),

  #[error("Directory does not exist: {0}")]
  DirectoryNotFound(PathBuf),

  #[error("IO error: {0}")]
  IoError(String),
}

/// 実行計画サービス
pub struct ExecutionPlanner;

impl ExecutionPlanner {
  /// CLI コマンドから実行計画を構築する
  pub fn build(command: CliCommand) -> Result<ExecutionPlan, PlanError> {
    match command.mode {
      ExecutionMode::Compare => {
        let plan = Self::build_compare_plan(&command)?;
        Ok(ExecutionPlan::Compare(plan))
      }
      ExecutionMode::Update => {
        let plan = Self::build_update_plan(&command)?;
        Ok(ExecutionPlan::Update(plan))
      }
      ExecutionMode::FromJson => {
        let plan = Self::build_report_only_plan(&command)?;
        Ok(ExecutionPlan::ReportOnly(plan))
      }
    }
  }

  fn build_compare_plan(command: &CliCommand) -> Result<ComparePlan, PlanError> {
    Self::validate_directories(&command.actual_dir, &command.expected_dir)?;

    let threshold_policy = Self::convert_threshold_policy(&command.threshold_policy)?;
    let exit_policy = Self::convert_exit_policy(&command.exit_policy);
    let concurrency = command.concurrency.unwrap_or_else(|| {
      std::thread::available_parallelism()
        .map(|p| p.get())
        .unwrap_or(1)
    });

    Ok(ComparePlan {
      actual_dir: command.actual_dir.clone(),
      expected_dir: command.expected_dir.clone(),
      diff_dir: command.diff_dir.clone(),
      json_output: command.json_output.clone(),
      html_output: command.html_output.clone(),
      concurrency,
      exit_policy,
      threshold_policy,
    })
  }

  fn build_update_plan(command: &CliCommand) -> Result<UpdatePlan, PlanError> {
    Self::validate_directories(&command.actual_dir, &command.expected_dir)?;

    let threshold_policy = Self::convert_threshold_policy(&command.threshold_policy)?;
    let concurrency = command.concurrency.unwrap_or_else(|| {
      std::thread::available_parallelism()
        .map(|p| p.get())
        .unwrap_or(1)
    });

    Ok(UpdatePlan {
      actual_dir: command.actual_dir.clone(),
      expected_dir: command.expected_dir.clone(),
      diff_dir: command.diff_dir.clone(),
      json_output: command.json_output.clone(),
      html_output: command.html_output.clone(),
      concurrency,
      threshold_policy,
    })
  }

  fn build_report_only_plan(command: &CliCommand) -> Result<ReportOnlyPlan, PlanError> {
    let json_input = command.json_input.as_ref().ok_or_else(|| {
      PlanError::ValidationFailed("JSON input path is required for from-json mode".to_string())
    })?;

    if !json_input.exists() {
      return Err(PlanError::DirectoryNotFound(json_input.clone()));
    }

    Ok(ReportOnlyPlan {
      json_input: json_input.clone(),
      diff_dir: command.diff_dir.clone(),
      json_output: command.json_output.clone(),
      html_output: command.html_output.clone(),
    })
  }

  fn validate_directories(actual: &PathBuf, expected: &PathBuf) -> Result<(), PlanError> {
    if !actual.exists() {
      return Err(PlanError::DirectoryNotFound(actual.clone()));
    }
    if !expected.exists() {
      return Err(PlanError::DirectoryNotFound(expected.clone()));
    }
    Ok(())
  }

  fn convert_threshold_policy(cli: &ThresholdPolicyCli) -> Result<ThresholdPolicy, PlanError> {
    ThresholdPolicy::new(
      cli.matching_threshold,
      cli.threshold_rate,
      cli.threshold_pixel,
    )
    .map_err(|e| PlanError::ValidationFailed(e.to_string()))
  }

  fn convert_exit_policy(cli: &ExitPolicyCli) -> ExitPolicy {
    ExitPolicy {
      ignore_change: cli.ignore_change,
      extended_errors: cli.extended_errors,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::cli::{CliCommand, ExecutionMode, ExitPolicyCli, LogLevel, ThresholdPolicyCli};
  use std::path::PathBuf;
  use tempfile::tempdir;

  fn make_command_with_mode(mode: ExecutionMode) -> CliCommand {
    CliCommand {
      mode,
      actual_dir: PathBuf::from("/nonexistent/actual"),
      expected_dir: PathBuf::from("/nonexistent/expected"),
      diff_dir: None,
      json_output: None,
      html_output: None,
      json_input: None,
      concurrency: None,
      log_level: LogLevel::Default,
      exit_policy: ExitPolicyCli::default(),
      threshold_policy: ThresholdPolicyCli::default(),
    }
  }

  #[test]
  fn test_build_compare_plan_directory_not_found() {
    let command = make_command_with_mode(ExecutionMode::Compare);
    let result = ExecutionPlanner::build(command);
    assert!(result.is_err());
  }

  #[test]
  fn test_build_compare_plan_includes_exit_policy() {
    let actual_dir = tempdir().unwrap();
    let expected_dir = tempdir().unwrap();

    let command = CliCommand {
      mode: ExecutionMode::Compare,
      actual_dir: actual_dir.path().to_path_buf(),
      expected_dir: expected_dir.path().to_path_buf(),
      diff_dir: None,
      json_output: None,
      html_output: None,
      json_input: None,
      concurrency: Some(2),
      log_level: LogLevel::Default,
      exit_policy: ExitPolicyCli {
        ignore_change: true,
        extended_errors: true,
      },
      threshold_policy: ThresholdPolicyCli::default(),
    };

    let plan = ExecutionPlanner::build(command).unwrap();

    match plan {
      ExecutionPlan::Compare(plan) => {
        assert!(plan.exit_policy.ignore_change);
        assert!(plan.exit_policy.extended_errors);
      }
      _ => panic!("expected compare plan"),
    }
  }
}
