#!/bin/sh
# Copies the highlight queries from tree-sitter-ruka, renaming the Neovim
# capture names Zed spells differently. Zed falls back from a dotted name to
# its prefix (keyword.repeat -> keyword), so only these renames are needed.
#
# Usage: scripts/sync-queries.sh [path/to/tree-sitter-ruka]

set -eu

extension_root=$(cd "$(dirname "$0")/.." && pwd)
grammar_root=${1:-"$extension_root/../tree-sitter-ruka"}

sed \
    -e 's/@comment\.documentation/@comment.doc/g' \
    -e 's/@variable\.member/@property/g' \
    -e 's/@variable\.builtin/@variable.special/g' \
    -e 's/@character/@string/g' \
    "$grammar_root/queries/highlights.scm" > "$extension_root/languages/ruka/highlights.scm"

echo "synced highlights.scm from $grammar_root"
