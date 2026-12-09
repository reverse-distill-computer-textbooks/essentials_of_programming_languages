# Start here

The same expression can be studied three ways: as a tree, as a rule describing the value it denotes, and as a machine step that produces that value. This guide moves between those views. When two implementations must agree, pick a small program that distinguishes the rules rather than starting with a large demo.

![Resolution and evaluation are separate stages: names are resolved using binder scope, and offsets are evaluated against a captured environment.](../images/scope.svg)

## First pass

- **Data and meaning (1–4):** Derive recursive traversals, design data interfaces, evaluate expressions and closures, then add a store. Trace one lookup and one assignment by hand. They need different maps.
- **Control (5–6):** Write down what remains to be done after evaluating each subexpression. Represent those pending actions as continuations, then ask which calls can reuse the existing continuation.
- **Contracts (7–9):** Separate the type environment from the runtime environment. Track what a module exposes versus what its implementation knows. In the object model, separate the selected method from the receiver.
- **Appendices:** Use A to choose a follow-up direction and B to understand how token and grammar decisions determine the tree your interpreter sees.

## Paired interpreter lab

[Python source](../examples/scope.py) · [Rust source](../examples/scope.rs)

Both demos yield 12 on the lexical-scope case. A dynamic lookup in that case would capture the caller's value and yield 102 instead. Read the resolve and evaluate functions side by side: the resolver counts intervening binders, while the evaluator indexes the corresponding environment captured by a procedure. Try changing the shadowing value, then predict which programs change and why.

## Keep these distinctions straight

| Distinction | Diagnostic question |
| --- | --- |
| Environment vs. store | Did a name acquire a new binding, or did an existing location change contents? |
| Scope vs. lifetime | Is this use admitted by the source nesting, and how long do its captured values survive at runtime? |
| Continuation vs. closure | Is this value pending work after a result, or code with the bindings needed to invoke it? |
| Type vs. representation | Can a client express an operation with the published interface, or only with knowledge of how its values happen to be stored? |
