use reg::application::{
  ComparePlan, CompareUseCase, ExecutionPlan, ExecutionPlanner, ReportOnlyPlan, ReportOnlyUseCase,
  UpdatePlan, UpdateUseCase,
};
use reg::cli::CliParser;
use reg::domain::{ExitCodePolicy, ExitPolicy, ProcessExit, RunSummary};
use reg::infrastructure::{HtmlReportModel, HtmlReportWriter, JsonReportModel, JsonReportWriter};
use std::process::ExitCode;

fn main() -> ExitCode {
  color_eyre::install().expect("Failed to install color-eyre");

  // CLI パース
  let command = match CliParser::parse() {
    Ok(cmd) => cmd,
    Err(e) => {
      eprintln!("Error: {}", e);
      return ExitCode::from(20);
    }
  };

  // ログ初期化
  init_logging(&command.log_level);

  // 実行計画作成
  let plan = match ExecutionPlanner::build(command.clone()) {
    Ok(p) => p,
    Err(e) => {
      eprintln!("Error: {}", e);
      return ExitCode::from(20);
    }
  };

  // 実行
  let result = match plan {
    ExecutionPlan::Compare(compare_plan) => execute_compare(compare_plan),
    ExecutionPlan::Update(update_plan) => execute_update(update_plan),
    ExecutionPlan::ReportOnly(report_plan) => execute_report_only(report_plan),
  };

  match result {
    Ok((summary, exit)) => {
      // レポート出力
      if let Some(json_output) = &command.json_output {
        let model = JsonReportModel::from_summary(&summary, exit.exit_code, exit.reason_code);
        if let Err(e) = JsonReportWriter::write(json_output, &model) {
          eprintln!("Error writing JSON report: {}", e);
          return ExitCode::from(30);
        }
      }

      if let Some(html_output) = &command.html_output {
        let model = HtmlReportModel::from_summary(&summary);
        match HtmlReportWriter::render(&model) {
          Ok(html) => {
            if let Err(e) = HtmlReportWriter::write(html_output, &html) {
              eprintln!("Error writing HTML report: {}", e);
              return ExitCode::from(30);
            }
          }
          Err(e) => {
            eprintln!("Error rendering HTML report: {}", e);
            return ExitCode::from(30);
          }
        }
      }

      // サマリ表示
      print_summary(&summary);

      ExitCode::from(exit.exit_code as u8)
    }
    Err(e) => {
      eprintln!("Error: {}", e);
      ExitCode::from(40)
    }
  }
}

fn init_logging(log_level: &reg::cli::LogLevel) {
  let level = match log_level {
    reg::cli::LogLevel::Quiet => tracing::Level::WARN,
    reg::cli::LogLevel::Default => tracing::Level::INFO,
    reg::cli::LogLevel::Verbose => tracing::Level::DEBUG,
  };

  tracing_subscriber::fmt()
    .with_max_level(level)
    .with_target(false)
    .init();
}

fn execute_compare(plan: ComparePlan) -> color_eyre::Result<(RunSummary, ProcessExit)> {
  let use_case = CompareUseCase::new();
  let result = use_case.run(plan)?;

  let exit_policy = ExitPolicy {
    ignore_change: false,
    extended_errors: false,
  };
  let exit = ExitCodePolicy::evaluate(&result.summary, &exit_policy);

  Ok((result.summary, exit))
}

fn execute_update(plan: UpdatePlan) -> color_eyre::Result<(RunSummary, ProcessExit)> {
  let use_case = UpdateUseCase::new();
  let summary = use_case.run(plan)?;

  let exit = ProcessExit::ok();

  Ok((summary, exit))
}

fn execute_report_only(plan: ReportOnlyPlan) -> color_eyre::Result<(RunSummary, ProcessExit)> {
  let use_case = ReportOnlyUseCase::new();
  let result = use_case.run(plan)?;

  let exit = ProcessExit::ok();

  Ok((result.summary, exit))
}

fn print_summary(summary: &RunSummary) {
  use colored::Colorize;

  println!();
  println!("=== Visual Regression Summary ===");
  println!();
  println!("  {}: {}", "Passed".green(), summary.passed_items.len());
  println!("  {}: {}", "Failed".red(), summary.failed_items.len());
  println!("  {}: {}", "New".yellow(), summary.new_items.len());
  println!(
    "  {}: {}",
    "Deleted".bright_black(),
    summary.deleted_items.len()
  );
  println!();

  if !summary.failed_items.is_empty() {
    println!("{}", "Failed items:".red());
    for item in &summary.failed_items {
      println!("  - {}", item.display());
    }
    println!();
  }

  if !summary.new_items.is_empty() {
    println!("{}", "New items:".yellow());
    for item in &summary.new_items {
      println!("  - {}", item.display());
    }
    println!();
  }

  if !summary.deleted_items.is_empty() {
    println!("{}", "Deleted items:".bright_black());
    for item in &summary.deleted_items {
      println!("  - {}", item.display());
    }
    println!();
  }

  let total = summary.total_count();
  println!("Total: {} items", total);
}
