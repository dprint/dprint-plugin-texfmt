use std::path::Path;

use dprint_core::configuration::resolve_new_line_kind;
use tex_fmt::args::Args;
use tex_fmt::args::OptionArgs;
use tex_fmt::args::TabChar;

use crate::configuration::Configuration;

/// Error that occurred while formatting LaTeX text.
#[derive(Debug, thiserror::Error)]
pub enum FormatError {
  /// tex-fmt reported an error.
  #[error("{0}")]
  TexFmt(String),
}

pub fn format_text(file_path: &Path, input_text: &str, config: &Configuration) -> Result<Option<String>, FormatError> {
  let args = build_args(config);
  let mut logs = Vec::new();
  let formatted = tex_fmt::format::format_file(input_text, file_path, &args, &mut logs);
  // tex-fmt reports what it couldn't make sense of (ex. an indent that doesn't return to zero) as
  // warnings and still formats the file, like its CLI does. Nothing in formatting logs an error
  // today, but treat one as a failure if it ever does
  if let Some(log) = logs.iter().find(|log| log.level == log::Level::Error) {
    return Err(FormatError::TexFmt(log.message.clone()));
  }

  let mut formatted = normalize_new_lines(formatted, resolve_new_line_kind(input_text, config.new_line_kind));
  // tex-fmt's table formatting adds a blank line before a table on the first line of a file
  if config.format_tables && !starts_with_new_line(input_text) && starts_with_new_line(&formatted) {
    formatted.drain(..formatted.find('\n').unwrap() + 1);
  }
  Ok(if formatted == input_text { None } else { Some(formatted) })
}

fn build_args(config: &Configuration) -> Args {
  let defaults = OptionArgs::default();
  // tex-fmt repeats the indent character `tabsize` times, so one tab per indent needs a size of 1
  let (tabsize, tabchar) = if config.use_tabs {
    (1, TabChar::Tab)
  } else {
    (config.indent_width, TabChar::Space)
  };
  Args::from(OptionArgs {
    wrap: Some(config.wrap),
    wraplen: Some(config.line_width as usize),
    tabsize: Some(tabsize),
    tabchar: Some(tabchar),
    stdin: Some(true),
    format_tables: Some(config.format_tables),
    // these add to tex-fmt's defaults, like they do in its config file
    lists: concat(defaults.lists, &config.lists),
    verbatims: concat(defaults.verbatims, &config.verbatims),
    no_indent_envs: concat(defaults.no_indent_envs, &config.no_indent_envs),
    ..defaults
  })
}

fn concat(mut names: Vec<String>, extra_names: &[String]) -> Vec<String> {
  names.extend(extra_names.iter().cloned());
  names
}

/// tex-fmt writes `\r\n` when compiled for Windows and `\n` otherwise.
fn normalize_new_lines(text: String, new_line: &str) -> String {
  let text = if text.contains('\r') {
    text.replace("\r\n", "\n")
  } else {
    text
  };
  if new_line == "\n" {
    text
  } else {
    text.replace('\n', new_line)
  }
}

fn starts_with_new_line(text: &str) -> bool {
  text.starts_with('\n') || text.starts_with("\r\n")
}
