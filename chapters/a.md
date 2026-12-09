# A · Further reading

The [authors’ third-edition site](https://www.eopl3.com/) is a starting point for the official examples and edition context. This reading map groups ideas by questions, rather than reproducing the appendix’s bibliography.

## Meaning before implementation

When comparing interpreter designs, start with the smallest program on which two semantics disagree. Lexical and dynamic scope, for example, both evaluate many simple arithmetic programs the same way. Read work on lexical environments or the lambda calculus when the disagreement concerns binding. Choose a notation that offers an independent reference, such as capture-avoiding substitution for a pure fragment.

## State and control

Read about stores when the question is which locations can change or alias. Read about continuations when the question is what happens next, as with exceptions or suspended computations. These are different axes: a continuation may remember what computation remains, while a store records the current values of mutable locations.

**Worked reading plan.** To compare call-by-value and call-by-reference, bind x to 5, run a procedure that assigns 9 to its parameter, then read x. A value parameter with a fresh mutable location leaves x at 5; a reference parameter aliases x and leaves it at 9. A derivation showing only values but not location identities cannot explain the difference.

## Types, modular contracts, and objects

Read a type-system reference when investigating why a term is rejected before execution. Read about abstract representation when two modules expose the same API but hide different state. Read dispatch and subtyping examples together when analyzing objects, since using one implementation at runtime is not the same as promising that implementation's full interface to callers.

## Parsing as an independent layer

Start with grammars and syntax trees when a language extension fails before evaluation. An evaluator can be tested directly on constructed trees to isolate it from parsing problems. Use scanner documentation for lexeme boundaries and grammar documentation for tree shape; changing both at once can hide the actual reason for an error.

**Q: Which reading is most useful when the interpreter selects the wrong variable but the parse is correct?** Trace lexical binding and environment lookup first. A different parser is not likely to fix an already correct tree.
