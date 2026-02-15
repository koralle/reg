use crate::cli::args::*;
use bpaf::{construct, long, positional, Parser};
use std::path::PathBuf;

/// CLI パーサーサービス
pub struct CliParser;

impl CliParser {
  /// 引数をパースして検証済みのコマンドを返す
  pub fn parse() -> Result<CliCommand, CliInputError> {
    let opts = parse_args().to_options().run();
    validate_and_build(opts)
  }

  /// ヘルプ文字列を生成する
  pub fn render_help() -> String {
    // bpaf doesn't have a direct render_help method
    // Use --help flag at runtime to see help
    "Usage: reg [ACTUAL_DIR] [EXPECTED_DIR] [OPTIONS]

Visual regression comparison tool.

Arguments:
  ACTUAL_DIR              Actual directory containing current screenshots
  EXPECTED_DIR            Expected directory containing baseline screenshots

Options:
  -d, --diff-dir DIR      Output directory for diff images
  -j, --json FILE         Output JSON report to specified file
  --html FILE             Output HTML report to specified file
  --from-json FILE        Input JSON to regenerate report (skip comparison)
  -u, --update            Update expected with actual images
  --matching-threshold NUM  Threshold for pixel matching (0.0-1.0)
  --threshold-rate NUM    Failure threshold as ratio (0.0-1.0)
  --threshold-pixel NUM   Failure threshold as pixel count
  -c, --concurrency NUM   Number of parallel workers
  -v, --verbose           Enable verbose output
  -q, --quiet             Suppress non-essential output
  --ignore-change         Exit with success even if differences detected
  --extended-errors       Treat new/deleted items as failures
  -h, --help              Print help information
"
    .to_string()
  }
}

/// 内部パース用のオプション構造体
#[derive(Debug, Clone)]
struct RawOpts {
  actual_dir: Option<String>,
  expected_dir: Option<String>,
  diff_dir: Option<String>,
  json_output: Option<String>,
  html_output: Option<String>,
  json_input: Option<String>,
  update: bool,
  matching_threshold: Option<f32>,
  threshold_rate: Option<f32>,
  threshold_pixel: Option<u64>,
  concurrency: Option<usize>,
  verbose: bool,
  quiet: bool,
  ignore_change: bool,
  extended_errors: bool,
}

fn parse_args() -> impl Parser<RawOpts> {
  let actual_dir = positional("ACTUAL_DIR")
    .help("Actual directory containing current screenshots")
    .optional();

  let expected_dir = positional("EXPECTED_DIR")
    .help("Expected directory containing baseline screenshots")
    .optional();

  let diff_dir = long("diff-dir")
    .short('d')
    .help("Output directory for diff images")
    .argument::<String>("DIR")
    .optional();

  let json_output = long("json")
    .short('j')
    .help("Output JSON report to specified file")
    .argument::<String>("FILE")
    .optional();

  let html_output = long("html")
    .help("Output HTML report to specified file")
    .argument::<String>("FILE")
    .optional();

  let json_input = long("from-json")
    .help("Input JSON to regenerate report (skip comparison)")
    .argument::<String>("FILE")
    .optional();

  let update = long("update")
    .short('u')
    .help("Update expected with actual images")
    .switch();

  let matching_threshold = long("matching-threshold")
    .help("Threshold for pixel matching (0.0-1.0)")
    .argument::<f32>("NUM")
    .optional();

  let threshold_rate = long("threshold-rate")
    .help("Failure threshold as ratio (0.0-1.0)")
    .argument::<f32>("NUM")
    .optional();

  let threshold_pixel = long("threshold-pixel")
    .help("Failure threshold as pixel count")
    .argument::<u64>("NUM")
    .optional();

  let concurrency = long("concurrency")
    .short('c')
    .help("Number of parallel workers")
    .argument::<usize>("NUM")
    .optional();

  let verbose = long("verbose")
    .short('v')
    .help("Enable verbose output")
    .switch();

  let quiet = long("quiet")
    .short('q')
    .help("Suppress non-essential output")
    .switch();

  let ignore_change = long("ignore-change")
    .help("Exit with success even if differences detected")
    .switch();

  let extended_errors = long("extended-errors")
    .help("Treat new/deleted items as failures")
    .switch();

  construct!(RawOpts {
    actual_dir,
    expected_dir,
    diff_dir,
    json_output,
    html_output,
    json_input,
    update,
    matching_threshold,
    threshold_rate,
    threshold_pixel,
    concurrency,
    verbose,
    quiet,
    ignore_change,
    extended_errors,
  })
}

/// パース結果を検証して CliCommand を構築する
fn validate_and_build(opts: RawOpts) -> Result<CliCommand, CliInputError> {
  // verbose と quiet の排他チェック
  if opts.verbose && opts.quiet {
    return Err(CliInputError::VerboseAndQuiet);
  }

  // ログレベル決定
  let log_level = if opts.quiet {
    LogLevel::Quiet
  } else if opts.verbose {
    LogLevel::Verbose
  } else {
    LogLevel::Default
  };

  // しきい値の検証
  if let Some(threshold) = opts.matching_threshold {
    if !(0.0..=1.0).contains(&threshold) {
      return Err(CliInputError::InvalidThreshold(format!(
        "matching-threshold must be 0.0-1.0, got {}",
        threshold
      )));
    }
  }

  if let Some(rate) = opts.threshold_rate {
    if !(0.0..=1.0).contains(&rate) {
      return Err(CliInputError::InvalidThreshold(format!(
        "threshold-rate must be 0.0-1.0, got {}",
        rate
      )));
    }
  }

  // 並列度の検証
  if let Some(c) = opts.concurrency {
    if c == 0 {
      return Err(CliInputError::InvalidConcurrency(
        "concurrency must be at least 1".to_string(),
      ));
    }
  }

  // モード決定
  let mode = if opts.json_input.is_some() {
    ExecutionMode::FromJson
  } else if opts.update {
    ExecutionMode::Update
  } else {
    ExecutionMode::Compare
  };

  // from-json モードの場合
  if mode == ExecutionMode::FromJson {
    let json_input = opts.json_input.map(PathBuf::from);
    return Ok(CliCommand {
      mode,
      actual_dir: PathBuf::new(),
      expected_dir: PathBuf::new(),
      diff_dir: opts.diff_dir.map(PathBuf::from),
      json_output: opts.json_output.map(PathBuf::from),
      html_output: opts.html_output.map(PathBuf::from),
      json_input,
      concurrency: opts.concurrency,
      log_level,
      exit_policy: ExitPolicyCli {
        ignore_change: opts.ignore_change,
        extended_errors: opts.extended_errors,
      },
      threshold_policy: ThresholdPolicyCli {
        matching_threshold: opts.matching_threshold.unwrap_or(0.0),
        threshold_rate: opts.threshold_rate,
        threshold_pixel: opts.threshold_pixel,
      },
    });
  }

  // Compare/Update モード: 必須引数チェック
  let actual_dir = opts
    .actual_dir
    .ok_or_else(|| CliInputError::MissingArgument("ACTUAL_DIR is required".to_string()))?;

  let expected_dir = opts
    .expected_dir
    .ok_or_else(|| CliInputError::MissingArgument("EXPECTED_DIR is required".to_string()))?;

  Ok(CliCommand {
    mode,
    actual_dir: PathBuf::from(actual_dir),
    expected_dir: PathBuf::from(expected_dir),
    diff_dir: opts.diff_dir.map(PathBuf::from),
    json_output: opts.json_output.map(PathBuf::from),
    html_output: opts.html_output.map(PathBuf::from),
    json_input: None,
    concurrency: opts.concurrency,
    log_level,
    exit_policy: ExitPolicyCli {
      ignore_change: opts.ignore_change,
      extended_errors: opts.extended_errors,
    },
    threshold_policy: ThresholdPolicyCli {
      matching_threshold: opts.matching_threshold.unwrap_or(0.0),
      threshold_rate: opts.threshold_rate,
      threshold_pixel: opts.threshold_pixel,
    },
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_render_help() {
    let help = CliParser::render_help();
    assert!(help.contains("ACTUAL_DIR"));
    assert!(help.contains("EXPECTED_DIR"));
    assert!(help.contains("--json"));
    assert!(help.contains("--html"));
    assert!(help.contains("--update"));
  }
}
