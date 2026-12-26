# M1.3 Scheme profile

M1.3 implements the surface subset needed by the resource and function
prototype:

- parentheses, identifiers, integers, booleans, strings;
- line comments `;` and nested block comments `#| |#`;
- quote, quasiquote, unquote, unquote-splicing;
- `let`, `if`, `begin`, `lambda`, single-argument application;
- `new-handle`, `unit`, `move`, `delete`, `with-borrow`, `read`;
- top-level `declare` signatures and `define` values in a single module.

M1.3 excludes recursion, closure capture, macros, multi-module imports, IO, ST,
vectors in expressions, characters, standalone `borrow`, and the full Scheme
numeric tower. A module has ordered `declare`/`define` pairs followed by exactly
one body expression; duplicate declarations and declarations after the body are
rejected. The reader retains vector datums for parser conformance, but the core
parser rejects them in expressions.
