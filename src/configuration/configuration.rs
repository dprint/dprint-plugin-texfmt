use dprint_core::configuration::NewLineKind;
use serde::Deserialize;
use serde::Serialize;

/// Resolved configuration.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Configuration {
  /// The width a line is wrapped at when `wrap` is on (tex-fmt's `wraplen`).
  pub line_width: u32,
  /// Whether to indent with tabs instead of spaces (tex-fmt's `tabchar`).
  pub use_tabs: bool,
  /// The number of characters for an indent (tex-fmt's `tabsize`).
  pub indent_width: u8,
  pub new_line_kind: NewLineKind,
  /// Whether to wrap long lines.
  pub wrap: bool,
  /// Whether to indent the contents of sectioning commands.
  pub indent_sections: bool,
  /// Whether to align the columns of tables.
  pub format_tables: bool,
  /// Whether to align ampersands in math environments.
  pub format_math: bool,
  /// Environments that are lists, in addition to tex-fmt's defaults.
  pub lists: Vec<String>,
  /// Environments that are left as they are, in addition to tex-fmt's defaults.
  pub verbatims: Vec<String>,
  /// Environments whose content isn't indented, in addition to tex-fmt's defaults.
  pub no_indent_envs: Vec<String>,
  /// Environments that are tables, in addition to tex-fmt's defaults.
  pub tables: Vec<String>,
  /// Environments that are math, in addition to tex-fmt's defaults.
  pub math: Vec<String>,
}
