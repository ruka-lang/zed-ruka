(declaration
  [
    "const"
    "private"
    "override"
  ] @context
  name: (identifier) @name
  receiver: (receiver)? @context) @item

(test_declaration
  "test" @context
  name: (string) @name) @item
