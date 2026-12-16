# `zed-ruka`
[![License: APACHE](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://opensource.org/licenses/Apache-2.0) |
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

Zed support for the `Ruka` programming language: syntax highlighting, bracket matching, auto-indentation, the outline panel, and the language server.

## Install locally

In Zed, run `zed: install dev extension` and choose this folder. Zed builds the grammar from the [tree-sitter-ruka](https://github.com/ruka-lang/tree-sitter-ruka) commit named by `rev` in `extension.toml`; after pushing a grammar change, update `rev` and reinstall.

Zed also compiles `src/lib.rs` to WebAssembly when it installs the extension, which needs Rust installed through [rustup](https://rustup.rs).

## Language server

With the `ruka` tool on your `PATH`, opening a Ruka file starts its language server, `ruka lsp`. It shows the errors `ruka check` would report as you type, goes to where a name is declared, shows a name's type and doc comment on hover, finds references, renames, completes fields, methods and tags, and gives inlay hints.

To use a `ruka` that is not on the `PATH`, name it in Zed's settings:

```json
{
    "lsp": {
        "ruka": {
            "binary": { "path": "/Users/you/src/ruka/bin/ruka" }
        }
    }
}
```

The inlay hints are the type of a name, of a parameter and of what a pattern binds, where the code does not write it, and the name of the parameter each argument of a call is for. Zed shows inlay hints when they are switched on, for every language or for Ruka alone. The server gives every kind unless its settings switch one off:

```json
{
    "languages": {
        "Ruka": {
            "inlay_hints": { "enabled": true }
        }
    },
    "lsp": {
        "ruka": {
            "settings": {
                "inlayHints": {
                    "types": true,
                    "parameterTypes": true,
                    "patterns": true,
                    "parameterNames": false
                }
            }
        }
    }
}
```

## Queries

`languages/ruka/highlights.scm` is generated from `tree-sitter-ruka/queries/highlights.scm`. Don't edit it here; change the grammar's queries and run:

```sh
scripts/sync-queries.sh
```

# License
`Ruka` is distributed under the terms of both the MIT license and the Apache License (Version 2.0). See license-apache and license-mit for details.
