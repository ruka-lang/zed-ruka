# `zed-ruka`
[![License: APACHE](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://opensource.org/licenses/Apache-2.0) |
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

Zed support for the `Ruka` programming language: syntax highlighting, bracket matching, auto-indentation, and the outline panel.

## Install locally

In Zed, run `zed: install dev extension` and choose this folder. Zed builds the grammar from the [tree-sitter-ruka](https://github.com/ruka-lang/tree-sitter-ruka) commit named by `rev` in `extension.toml`; after pushing a grammar change, update `rev` and reinstall.

## Queries

`languages/ruka/highlights.scm` is generated from `tree-sitter-ruka/queries/highlights.scm`. Don't edit it here; change the grammar's queries and run:

```sh
scripts/sync-queries.sh
```

# License
`Ruka` is distributed under the terms of both the MIT license and the Apache License (Version 2.0). See license-apache and license-mit for details.
