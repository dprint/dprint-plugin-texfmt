use super::Configuration;
use dprint_core::configuration::*;

/// Resolves configuration from a collection of key value strings.
///
/// # Example
///
/// ```
/// use dprint_core::configuration::ConfigKeyMap;
/// use dprint_core::configuration::resolve_global_config;
/// use dprint_plugin_texfmt::configuration::resolve_config;
///
/// let mut config_map = ConfigKeyMap::new(); // get a collection of key value pairs from somewhere
/// let global_config_result = resolve_global_config(&mut config_map);
///
/// // check global_config_result.diagnostics here...
///
/// let config_map = ConfigKeyMap::new(); // get a collection of k/v pairs from somewhere
/// let config_result = resolve_config(
///     config_map,
///     &global_config_result.config
/// );
///
/// // check config_result.diagnostics here and use config_result.config
/// ```
pub fn resolve_config(
  config: ConfigKeyMap,
  global_config: &GlobalConfiguration,
) -> ResolveConfigurationResult<Configuration> {
  let mut diagnostics = Vec::new();
  let mut config = config;

  // the defaults are tex-fmt's rather than dprint's recommended ones
  let resolved_config = Configuration {
    line_width: get_value(
      &mut config,
      "lineWidth",
      global_config.line_width.unwrap_or(80),
      &mut diagnostics,
    ),
    use_tabs: get_value(
      &mut config,
      "useTabs",
      global_config.use_tabs.unwrap_or(false),
      &mut diagnostics,
    ),
    indent_width: get_value(
      &mut config,
      "indentWidth",
      global_config.indent_width.unwrap_or(2),
      &mut diagnostics,
    ),
    new_line_kind: get_value(
      &mut config,
      "newLineKind",
      global_config.new_line_kind.unwrap_or(NewLineKind::LineFeed),
      &mut diagnostics,
    ),
    wrap: get_value(&mut config, "wrap", true, &mut diagnostics),
    indent_sections: get_value(&mut config, "indentSections", false, &mut diagnostics),
    format_tables: get_value(&mut config, "formatTables", false, &mut diagnostics),
    format_math: get_value(&mut config, "formatMath", false, &mut diagnostics),
    lists: get_environment_names(&mut config, "lists", &mut diagnostics),
    verbatims: get_environment_names(&mut config, "verbatims", &mut diagnostics),
    no_indent_envs: get_environment_names(&mut config, "noIndentEnvs", &mut diagnostics),
    tables: get_environment_names(&mut config, "tables", &mut diagnostics),
    math: get_environment_names(&mut config, "math", &mut diagnostics),
  };

  diagnostics.extend(get_unknown_property_diagnostics(config));

  ResolveConfigurationResult {
    config: resolved_config,
    diagnostics,
  }
}

fn get_environment_names(
  config: &mut ConfigKeyMap,
  key: &str,
  diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Vec<String> {
  get_nullable_vec(
    config,
    key,
    |value, index, diagnostics| match value {
      ConfigKeyValue::String(name) if !name.is_empty() => Some(name),
      _ => {
        diagnostics.push(ConfigurationDiagnostic {
          property_name: format!("{key}[{index}]"),
          message: "Expected an environment name.".to_string(),
        });
        None
      }
    },
    diagnostics,
  )
  .unwrap_or_default()
}
