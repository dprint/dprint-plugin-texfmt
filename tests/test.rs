extern crate dprint_development;
extern crate dprint_plugin_texfmt;

use std::path::PathBuf;
use std::sync::Arc;

use dprint_core::configuration::*;
use dprint_development::*;
use dprint_plugin_texfmt::configuration::Configuration;
use dprint_plugin_texfmt::configuration::resolve_config;
use dprint_plugin_texfmt::*;

#[test]
fn test_specs() {
  let global_config = GlobalConfiguration::default();

  run_specs(
    &PathBuf::from("./tests/specs"),
    &ParseSpecOptions {
      default_file_name: "file.tex",
    },
    &RunSpecsOptions {
      fix_failures: false,
      format_twice: true,
    },
    {
      let global_config = global_config.clone();
      Arc::new(move |file_path, file_text, _range, spec_config| {
        let spec_config: ConfigKeyMap = serde_json::from_value(spec_config.clone().into()).unwrap();
        let config_result = resolve_config(spec_config, &global_config);
        ensure_no_diagnostics(&config_result.diagnostics);

        format_text(file_path, file_text, &config_result.config).map_err(|err| err.into())
      })
    },
    Arc::new(move |_file_path, _file_text, _spec_config| panic!("Plugin does not support dprint-core tracing.")),
  )
}

#[test]
fn should_keep_extra_verbatim_environments() {
  let mut config = ConfigKeyMap::new();
  config.insert(
    "verbatims".to_string(),
    ConfigKeyValue::Array(vec![ConfigKeyValue::from_str("code")]),
  );
  let result = resolve_config(config, &GlobalConfiguration::default());
  assert!(result.diagnostics.is_empty());
  // without `code` in `verbatims`, its contents would be indented by one level
  let text = "\\begin{code}\nx\n    y\n\\end{code}\n";
  let formatted = format_text(&PathBuf::from("./file.tex"), text, &result.config).unwrap();
  assert!(formatted.is_none());
  let formatted = format_text(&PathBuf::from("./file.tex"), text, &default_config()).unwrap();
  assert_eq!(formatted.unwrap(), "\\begin{code}\n  x\n  y\n\\end{code}\n");
}

#[test]
fn should_add_extra_list_environments() {
  let mut config = ConfigKeyMap::new();
  config.insert(
    "lists".to_string(),
    ConfigKeyValue::Array(vec![ConfigKeyValue::from_str("steps")]),
  );
  let result = resolve_config(config, &GlobalConfiguration::default());
  assert!(result.diagnostics.is_empty());
  let text = "\\begin{steps}\n\\item first\nmore\n\\end{steps}\n";
  let formatted = format_text(&PathBuf::from("./file.tex"), text, &result.config).unwrap();
  assert_eq!(
    formatted.unwrap(),
    "\\begin{steps}\n  \\item first\n    more\n\\end{steps}\n"
  );
}

#[test]
fn should_add_extra_no_indent_environments() {
  let mut config = ConfigKeyMap::new();
  config.insert(
    "noIndentEnvs".to_string(),
    ConfigKeyValue::Array(vec![ConfigKeyValue::from_str("proof")]),
  );
  let result = resolve_config(config, &GlobalConfiguration::default());
  assert!(result.diagnostics.is_empty());
  let text = "\\begin{proof}\n  Obvious.\n\\end{proof}\n";
  let formatted = format_text(&PathBuf::from("./file.tex"), text, &result.config).unwrap();
  assert_eq!(formatted.unwrap(), "\\begin{proof}\nObvious.\n\\end{proof}\n");
}

#[test]
fn should_add_extra_table_environments() {
  let mut config = ConfigKeyMap::new();
  config.insert("formatTables".to_string(), ConfigKeyValue::from_bool(true));
  config.insert(
    "tables".to_string(),
    ConfigKeyValue::Array(vec![ConfigKeyValue::from_str("mytabular")]),
  );
  let result = resolve_config(config, &GlobalConfiguration::default());
  assert!(result.diagnostics.is_empty());
  let text = "\\begin{mytabular}{ll}\na & bb \\\\\nccc & d \\\\\n\\end{mytabular}\n";
  let formatted = format_text(&PathBuf::from("./file.tex"), text, &result.config).unwrap();
  assert_eq!(
    formatted.unwrap(),
    "\\begin{mytabular}{ll}\n  a   & bb \\\\\n  ccc & d \\\\\n\\end{mytabular}\n"
  );
  let mut without_extra = default_config();
  without_extra.format_tables = true;
  let formatted = format_text(&PathBuf::from("./file.tex"), text, &without_extra).unwrap();
  assert_eq!(
    formatted.unwrap(),
    "\\begin{mytabular}{ll}\n  a & bb \\\\\n  ccc & d \\\\\n\\end{mytabular}\n"
  );
}

#[test]
fn should_add_extra_math_environments() {
  let mut config = ConfigKeyMap::new();
  config.insert("formatMath".to_string(), ConfigKeyValue::from_bool(true));
  config.insert(
    "math".to_string(),
    ConfigKeyValue::Array(vec![ConfigKeyValue::from_str("myalign")]),
  );
  let result = resolve_config(config, &GlobalConfiguration::default());
  assert!(result.diagnostics.is_empty());
  let text = "\\begin{myalign}\na &= b \\\\\nccc &= d \\\\\n\\end{myalign}\n";
  let formatted = format_text(&PathBuf::from("./file.tex"), text, &result.config).unwrap();
  assert_eq!(
    formatted.unwrap(),
    "\\begin{myalign}\n  a   &= b \\\\\n  ccc &= d \\\\\n\\end{myalign}\n"
  );
  let mut without_extra = default_config();
  without_extra.format_math = true;
  let formatted = format_text(&PathBuf::from("./file.tex"), text, &without_extra).unwrap();
  assert_eq!(
    formatted.unwrap(),
    "\\begin{myalign}\n  a &= b \\\\\n  ccc &= d \\\\\n\\end{myalign}\n"
  );
}

#[test]
fn should_report_invalid_environment_names() {
  let mut config = ConfigKeyMap::new();
  config.insert("lists".to_string(), ConfigKeyValue::from_str("steps"));
  config.insert(
    "verbatims".to_string(),
    ConfigKeyValue::Array(vec![ConfigKeyValue::from_str("code"), ConfigKeyValue::from_i32(1)]),
  );
  config.insert(
    "tables".to_string(),
    ConfigKeyValue::Array(vec![ConfigKeyValue::from_str("")]),
  );
  config.insert("math".to_string(), ConfigKeyValue::from_bool(true));
  let result = resolve_config(config, &GlobalConfiguration::default());
  let property_names = result
    .diagnostics
    .iter()
    .map(|d| d.property_name.as_str())
    .collect::<Vec<_>>();
  assert_eq!(property_names, ["lists", "verbatims[1]", "tables[0]", "math"]);
  assert_eq!(result.config.verbatims, ["code"]);
}

#[test]
fn should_use_crlf_when_configured() {
  let mut config = default_config();
  config.new_line_kind = NewLineKind::CarriageReturnLineFeed;
  let result = format_text(
    &PathBuf::from("./file.tex"),
    "\\begin{center}\nx\n\\end{center}\n",
    &config,
  )
  .unwrap();
  assert_eq!(result.unwrap(), "\\begin{center}\r\n  x\r\n\\end{center}\r\n");
}

#[test]
fn should_keep_crlf_with_auto() {
  let mut config = default_config();
  config.new_line_kind = NewLineKind::Auto;
  let result = format_text(
    &PathBuf::from("./file.tex"),
    "\\begin{center}\r\nx\r\n\\end{center}\r\n",
    &config,
  )
  .unwrap();
  assert_eq!(result.unwrap(), "\\begin{center}\r\n  x\r\n\\end{center}\r\n");
}

#[test]
fn should_format_crlf_to_lf_by_default() {
  let result = format_text(
    &PathBuf::from("./file.tex"),
    "\\begin{center}\r\n  x\r\n\\end{center}\r\n",
    &default_config(),
  )
  .unwrap();
  assert_eq!(result.unwrap(), "\\begin{center}\n  x\n\\end{center}\n");
}

#[test]
fn should_return_none_when_formatted() {
  let result = format_text(
    &PathBuf::from("./file.tex"),
    "\\begin{center}\n  x\n\\end{center}\n",
    &default_config(),
  )
  .unwrap();
  assert!(result.is_none());
}

#[test]
fn should_have_schema_defaults_matching_resolved_config() {
  let schema: serde_json::Value = serde_json::from_str(include_str!("../deployment/schema.json")).unwrap();
  let properties = schema["properties"].as_object().unwrap();
  let config = serde_json::to_value(default_config()).unwrap();
  let config = config.as_object().unwrap();
  assert_eq!(properties.len(), config.len());
  for (key, value) in config {
    assert_eq!(&properties[key]["default"], value, "default of {key}");
  }
}

fn default_config() -> Configuration {
  resolve_config(Default::default(), &GlobalConfiguration::default()).config
}
