# @dprint/texfmt

npm distribution of [dprint-plugin-texfmt](https://github.com/dprint/dprint-plugin-texfmt) which is an adapter plugin for [tex-fmt](https://github.com/WGUNDERWOOD/tex-fmt).

Use this with [@dprint/formatter](https://github.com/dprint/js-formatter) or just use @dprint/formatter and download the [dprint-plugin-texfmt Wasm file](https://github.com/dprint/dprint-plugin-texfmt/releases).

## Example

```ts
import { createFromBuffer } from "@dprint/formatter";
import { getBuffer } from "@dprint/texfmt";

const formatter = createFromBuffer(getBuffer());

console.log(formatter.formatText({
  filePath: "main.tex",
  fileText: "\\begin{itemize}\n\\item a\n\\end{itemize}\n",
}));
```
