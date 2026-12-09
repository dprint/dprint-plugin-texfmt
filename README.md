# dprint-plugin-texfmt

[![npm version](https://img.shields.io/npm/v/@dprint/texfmt.svg)](https://www.npmjs.com/package/@dprint/texfmt) [![CI](https://github.com/dprint/dprint-plugin-texfmt/workflows/CI/badge.svg)](https://github.com/dprint/dprint-plugin-texfmt/actions?query=workflow%3ACI)

Wrapper for [tex-fmt](https://github.com/WGUNDERWOOD/tex-fmt) for use as a formatting plugin in [dprint](https://github.com/dprint/dprint). It formats LaTeX (`.tex`, `.sty` and `.cls`) and BibTeX (`.bib`) files.

## Install

[Install](https://dprint.dev/install/) and [setup](https://dprint.dev/setup/) dprint.

Then in your project's directory with a dprint.json file, run:

```shellsession
dprint add texfmt
```

Note: You do not need tex-fmt installed globally as dprint will run the formatter from the .wasm file in a sandboxed environment.

## Configuration

See the [configuration page](https://dprint.dev/plugins/texfmt/config/) for all the options. The defaults are tex-fmt's, so the plugin formats like the tex-fmt CLI does out of the box:

```jsonc
{
  "texfmt": {
    // the global lineWidth, indentWidth, useTabs and newLineKind apply too
    "lineWidth": 80,
    "wrap": true,
    "formatTables": false,
    // environments in addition to tex-fmt's defaults
    "lists": [],
    "verbatims": [],
    "noIndentEnvs": []
  },
  "plugins": [
    // ...etc...
  ]
}
```

A few differences from the tex-fmt CLI:

- A `tex-fmt.toml` file isn't read. Use the configuration above instead.
- `useTabs` indents with one tab per level, rather than `indentWidth` tabs.
- tex-fmt's warnings (ex. an indent that doesn't return to zero) aren't shown. The file is still formatted, like the CLI does.

Range formatting isn't supported, so a request to format part of a file leaves it as it is.

## JS Formatting API

- [JS Formatter](https://github.com/dprint/js-formatter) - Browser/Deno and Node
- [npm package](https://www.npmjs.com/package/@dprint/texfmt)

## Versioning

This repo automatically upgrades to the latest version of tex-fmt once a day. You can check which version of tex-fmt is being used by looking at the `tex-fmt` entry in the Cargo.toml file in this repo:

https://github.com/dprint/dprint-plugin-texfmt/blob/main/Cargo.toml

At the moment, the version of this plugin does not reflect the version of tex-fmt.

## Credits

- [tex-fmt](https://github.com/WGUNDERWOOD/tex-fmt) by William George Underwood, under the MIT license.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details. See [third_party](third_party) for the license of the tex-fmt code it includes.
