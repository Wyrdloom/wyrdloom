<webui-data data-page-title="Fabric Highlight" data-page-subtitle="Syntax highlighting made in-house" data-page-description="Fabric Highlight is our Rust syntax highlighter: Sublime Text syntax definitions run by its own engine, regular expressions, and YAML reader."></webui-data>

<webui-page-segment elevation="10">

Fabric Highlight highlights code for our apps, such as Task Proxy's editor and its pages' code blocks. It reads Sublime Text's syntax definitions (`.sublime-syntax`) and runs them with its own engine, the way Sublime Text 4 does, over its own regular expressions and its own YAML reader, with no outside crates.

Fabric Highlight is new, and its crates aren't on crates.io yet, so their crates.io links below will work once they're published. Each crate has its own repository on GitHub, listed beside it. Licensed MIT OR Apache-2.0. The bundled syntaxes each keep their own licence.

</webui-page-segment>

## The crates

<webui-page-segment elevation="10">

| Crate | What it does | Source |
|:---|:---|:---|
| [`fabric_highlight`](https://crates.io/crates/fabric_highlight) | Reads `.sublime-syntax` files (variables, `extends`, `version: 2`), links them into a set, and highlights line by line as Sublime Text 4 does: push, pop, set, embed and escape, prototypes, `clear_scopes`, and `branch_point` with `fail`, which can rewind up to 128 lines. A set saves to and loads from bytes. Its `classes` feature sorts scopes into [Fabric UI](/fabric-ui)'s code colours. | [FabricHighlighter](https://github.com/Wyrdloom/FabricHighlighter) |
| [`fabric_syntaxes`](https://crates.io/crates/fabric_syntaxes) | The bundled syntaxes, compiled when it's built: bat's, each with its licence, plus our own PowerShell and Proxy Terminal syntaxes. Features pick the groups carried: `web`, `systems`, `scripting`, `data` and `markup`, or `all`, the default. | [FabricSyntax](https://github.com/Wyrdloom/FabricSyntax) |
| [`fabric_regex`](https://crates.io/crates/fabric_regex) | A backtracking regular expression engine reading .NET's or Oniguruma's syntax, with lookaround, possessive and lazy quantifiers, atomic groups, backreferences, Unicode classes, and a work budget per search. | [FabricRegex](https://github.com/Wyrdloom/FabricRegex) |
| [`fabric_yaml`](https://crates.io/crates/fabric_yaml) | A YAML 1.2 reader into values with their line numbers: every scalar style, flow and block collections, tags, and anchors and aliases with a limit on how far aliases expand. | [FabricYaml](https://github.com/Wyrdloom/FabricYaml) |

</webui-page-segment>

## Using it

<webui-page-segment elevation="10">

```rust
use fabric_highlight::{Highlighter, classes::Classifier};

let set = fabric_syntaxes::all();
let syntax = set.find_by_extension("rs").unwrap_or(set.plain_text());
let mut highlighter = Highlighter::new(syntax);
let mut classes = Classifier::default();
for line in text.lines() {
    // This line comes last; before it come any earlier lines a `fail` redid, each replacing what it was.
    for done in highlighter.line(&format!("{line}\n"), set) {
        let runs = classes.runs(line, &done.stack, &done.ops, set.scopes());
    }
}
```

A `Highlighter` keeps the scope stack between lines. Two highlighters at lines with the same stacks are equal, so an editor that keeps one every so many lines can stop highlighting again once an edit's effect has ended.

</webui-page-segment>

## How it's tested

<webui-page-segment elevation="10">

Every bundled syntax ships with Sublime's own `syntax_test_*` files, and each must pass: one that fails is treated as a bug in the engine and fixed, never skipped.

</webui-page-segment>
