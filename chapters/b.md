# B · From tokens to trees

## B.1 Specify token boundaries before syntax

A scanner converts characters into classified tokens, often discarding whitespace while retaining locations for diagnostics. Start by deciding what counts as an identifier, literal, or punctuation. For instance, a scanner for an invented expression language might produce IDENT(mix), LPAREN, INT(24), COMMA, IDENT(level2), RPAREN from mix(24, level2). The scanner does not know whether mix names a function or whether it accepts two arguments.

Record rules for ambiguous prefixes. If the scanner treats the minus sign as part of a numeral, then x-2 can tokenize differently from x - 2 under a naive rule. An alternative is to tokenize minus separately and let grammar context decide whether it is unary or binary. Add source spans so scanning failures point to the character region that could not be recognized.

## B.2 Derive tree shape from grammar choices

A parser accepts or rejects a token sequence according to a grammar and builds a syntax tree that keeps semantically relevant structure. A common trap is to use Expr → Expr + Expr | Expr * Expr | Number, which admits readings (2+3)*4 and 2+(3*4). Split the grammar into layers for expressions, products, and atoms if multiplication should bind tighter. For a top-down predictive parser, represent chains as a first term followed by zero or more operator-and-term pairs; construct left-associative operator trees by folding from the left.

**Worked parse.** With layered precedence, 2+3*4 yields Add(Int(2), Mul(Int(3), Int(4))), which evaluates to 14. With a subtraction chain, 9-4-1 yields Sub(Sub(9,4),1) and evaluates to 4. Folding from the right instead yields 6, so a passing test containing only addition would not expose the wrong fold shape.

## B.3 Use SLLGEN to connect a grammar and its data model

SLLGEN ties lexical rules and grammar productions to constructors for abstract syntax. Plan the constructors as part of the interpreter interface: an application production can create Call(name, args) while parentheses and comma separators simply delimit the source text. For an optional or repeated field, decide whether downstream visitors receive a list, a separate variant, or another shape; then verify a representative parse rather than relying on a guess.

When two alternatives share an initial prefix, factor out that prefix or refactor the grammar so the predictive parser can choose from the token stream. Avoid assuming that every context-free grammar can be used directly just because its intended language is well-defined. Read the [EOPL language documentation](https://docs.racket-lang.org/eopl/) when using Racket's pedagogical package, whose facilities should be distinguished from general Scheme parser interfaces.

**Worked integration.** For mix(24, level2), first test the token sequence, then verify the parser creates Call(mix, [Int(24), Var(level2)]). Finally, feed that AST directly to the evaluator and confirm that lookup supplies the value for level2. If the tree is correct but its name is reported unbound, debug evaluation, not the scanner.

**Q: Should a scanner reject an unmatched right parenthesis?** In the ordinary split, it can emit the right-parenthesis token; the grammar rejects the unmatched structure. **Q: Does valid syntax imply valid types?** No. For example, a syntactically valid addition can still have operands a checker rejects.
