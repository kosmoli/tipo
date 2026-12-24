# M1.1 Scheme profile

M1.1 implements the surface subset needed by the resource and function
prototype:

- parentheses, identifiers, integers, booleans, strings;
- line comments `;` and nested block comments `#| |#`;
- quote, quasiquote, unquote, unquote-splicing;
- `let`, `if`, `begin`, `lambda`, single-argument application;
- `new-handle`, `unit`, `move`, `delete`, `with-borrow`, `read`;
- top-level `declare` signatures and `define` values in a single module.

M1.1 excludes recursion, closure capture, macros, multi-module imports, IO, ST,
vectors in expressions, characters, standalone `borrow`, and the full Scheme
numeric tower. The reader retains vector datums for parser conformance, but the
core parser rejects them in expressions.
