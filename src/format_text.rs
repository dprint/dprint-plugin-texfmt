use std::borrow::Cow;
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
  let new_line = resolve_new_line_kind(input_text, config.new_line_kind);
  // tex-fmt converts CRLF input to LF and back internally, so pass LF directly and apply newLineKind once
  let lf_input = if input_text.contains("\r\n") {
    Cow::Owned(input_text.replace("\r\n", "\n"))
  } else {
    Cow::Borrowed(input_text)
  };
  let formatted = tex_fmt::format::format_file(&lf_input, file_path, &args, &mut logs);
  // tex-fmt reports what it couldn't make sense of (ex. an indent that doesn't return to zero) as
  // warnings and still formats the file, like its CLI does. Nothing in formatting logs an error
  // today, but treat one as a failure if it ever does
  if let Some(log) = logs.iter().find(|log| log.level == log::Level::Error) {
    return Err(FormatError::TexFmt(log.message.clone()));
  }

  let formatted = if new_line == "\n" {
    formatted
  } else {
    formatted.replace('\n', new_line)
  };
  Ok(if formatted == input_text { None } else { Some(formatted) })
}

fn build_args(config: &Configuration) -> Args {
  let defaults = OptionArgs::defaults();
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
    indent_sections: Some(config.indent_sections),
    format_tables: Some(config.format_tables),
    format_math: Some(config.format_math),
    // these add to tex-fmt's defaults, like they do in its config file
    lists: concat(defaults.lists, &config.lists),
    verbatims: concat(defaults.verbatims, &config.verbatims),
    no_indent_envs: concat(defaults.no_indent_envs, &config.no_indent_envs),
    tables: concat(defaults.tables, &config.tables),
    math: concat(defaults.math, &config.math),
    ..defaults
  })
}

fn concat(mut names: Vec<String>, extra_names: &[String]) -> Vec<String> {
  names.extend(extra_names.iter().cloned());
  names
}
