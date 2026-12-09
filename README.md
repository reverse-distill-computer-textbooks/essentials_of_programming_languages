# Essentials of Programming Languages: Study Companion

Original study notes for Daniel P. Friedman and Mitchell Wand, *Essentials of Programming Languages*, 3rd ed. (MIT Press, 2008; ISBN 9780262062794). All nine chapters and both appendices follow the printed sequence. The explanations, worked problems, and interpreter are independent of the authors' text and Scheme code.

## Read locally

From the repository root:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Open <http://127.0.0.1:8000/>. The reader searches chapter text, links to individual sections, and previews the source files. It needs internet access to load its Markdown renderer and syntax highlighter. This private repository has no public GitHub Pages deployment.

## Run the interpreter lab

```sh
python3 examples/scope.py
python3 examples/scope.py --test -v
rustc --edition=2021 examples/scope.rs -o /tmp/eopl-scope
/tmp/eopl-scope
rustc --edition=2021 --test examples/scope.rs -o /tmp/eopl-scope-test
/tmp/eopl-scope-test
```

The lab implements a small call-by-value language over hand-built trees: integers, addition, variables, nonrecursive `let`, unary functions, and application. A resolution pass replaces names with lexical offsets; closures preserve the environment from function creation. A separate named evaluator provides a reference for differential tests. This is a teaching model, not a port of the full textbook language: no parser, recursive bindings, mutable store, or tail-call elimination. Python integers are unbounded; Rust reports overflow on signed 64-bit addition.

## Sources

- [MIT Press edition record](https://mitpress.mit.edu/9780262062794/essentials-of-programming-languages/)
- [MIT Press edition contents preview](https://books.google.com/books?id=Hy43AgAAQBAJ); numbered section order checked against print contents pp. v–vii.
- [Authors' third-edition site and errata links](https://eopl3.com/)

The repository license applies to the original companion material, not the textbook or the authors’ linked resources.
