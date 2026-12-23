# M0.1 Scheme profile

M0.1 implements only the surface subset needed by the resource prototype:

- parentheses, identifiers, integers, booleans, strings;
- line comments `;` and nested block comments `#| |#`;
- quote, quasiquote, unquote, unquote-splicing;
- `let`, `if`, `begin`;
- `new-handle`, `unit`, `move`, `delete`, `with-borrow`, `read`.

M0.1 excludes lambda, application, recursion, macros, modules, IO, ST, vectors
in expressions, characters, standalone `borrow`, and the full Scheme numeric
tower. The reader retains vector datums for parser conformance, but the core
parser rejects them in M0.1.
