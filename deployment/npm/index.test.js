// @ts-check
const assert = require("assert");
const createFromBuffer = require("@dprint/formatter").createFromBuffer;
const getBuffer = require("./index").getBuffer;

const formatter = createFromBuffer(getBuffer());
const result = formatter.formatText({
  filePath: "file.tex",
  fileText: "\\begin{itemize}\n\\item a\n\\end{itemize}\n",
});

assert.strictEqual(result, "\\begin{itemize}\n  \\item a\n\\end{itemize}\n");
