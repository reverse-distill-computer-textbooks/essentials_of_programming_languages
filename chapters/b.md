# B · From tokens to trees

## Learning goals

- Write an SLLGEN lexical specification and tokenise a string by hand using longest match.
- Write an SLLGEN grammar and predict the datatypes it generates, including the lists produced by `arbno` and `separated-list`.
- Explain how an LL(1) parser chooses with one token of lookahead, and repair left recursion, common prefixes and repetition clashes.
- Build and run a matching tokenizer and recursive-descent parser to check a parse.

The front ends of every interpreter in chapters 3–9 are built this way: a lexical specification and a grammar are handed to SLLGEN, which returns a scanner, a parser and the abstract-syntax datatypes. The examples below use BOX, an invented language, not one of the book's languages.

## B.1 Specify token boundaries before syntax

A scanner converts characters into classified tokens, often discarding whitespace while retaining locations for diagnostics. Start by deciding what counts as an identifier, literal, or punctuation. For instance, a scanner for an invented expression language might produce IDENT(mix), LPAREN, INT(24), COMMA, IDENT(level2), RPAREN from mix(24, level2). The scanner does not know whether mix names a function or whether it accepts two arguments.

Record rules for ambiguous prefixes. If the scanner treats the minus sign as part of a numeral, then x-2 can tokenize differently from x - 2 under a naive rule. An alternative is to tokenize minus separately and let grammar context decide whether it is unary or binary. Add source spans so scanning failures point to the character region that could not be recognized.

### SLLGEN lexical specifications

A lexical specification is a list of entries, each of the form

```text
(class-name (regexp …) action)
```

The regexps in the list are matched one after another (an implicit concatenation). The regexp language:

```text
regexp ::= tester | (or regexp …) | (arbno regexp) | (concat regexp …)
tester ::= "string"        matches exactly that text
         | letter          any alphabetic character
         | digit           any decimal digit
         | whitespace      space, tab, newline, …
         | any             any single character
         | (not #\c)       any single character except c
```

`arbno` means zero or more repetitions (the Kleene star), `or` is alternation, `concat` is sequencing. There is no built-in "one or more"; write `digit (arbno digit)`.

Actions say what to do with the matched text:

```text
skip     discard it (whitespace, comments)
symbol   produce a token whose data is the text as a Scheme symbol
number   produce a token whose data is the text converted to a number
string   produce a token whose data is the text as a string
```

The lexical specification of BOX:

```scheme
(define box-lexical-spec
  '((ws   (whitespace) skip)
    (note ("#" (arbno (not #\newline))) skip)
    (name (letter (arbno (or letter digit "_"))) symbol)
    (num  (digit (arbno digit)) number)))
```

### How the scanner picks a token

```text
1. Longest match: at the current position, try every class (and every literal
   string of the grammar, see below) and take the longest text any of them matches.
2. Ties: if two classes match the same longest text, the one listed first wins.
3. Keywords: every literal string in the grammar ("put", "=", "(" …) is also a token.
   If text matched by a symbol class is exactly a literal of the grammar, the token is
   that keyword, not an identifier.
4. Apply the action; on skip, discard and continue; if nothing matches, report an error.
```

Consequences: `show` is the keyword show but `shown` is the identifier shown (longest match beats the shorter keyword); `put7` is an identifier; `x1_y#comment` followed by a newline and `22` gives just two tokens, name `x1_y` and number 22.

The book's later languages show why these rules matter. Their identifiers may contain `-` and `?` after the first letter, and their numbers may start with `-`. So `-(x-1,-2)` scans as `-` `(` identifier `x-1` `,` number −2 `)`: inside `x-1` longest match keeps the hyphen in the identifier, and `-2` is a single negative literal. Write `-(x, 1)` when you mean subtraction. `zero?` is a keyword (it is a literal of the grammar) while `zero?x` is an identifier.

### Worked example 1: tokenising a BOX program

```text
put a = 4;   # first
put b = max(a, 9, [a + 2 + 1]);
show [b + a]
```

Scanning left to right (whitespace and the comment `# first` are skipped):

```text
put  name:a  =  num:4  ;
put  name:b  =  max  (  name:a  ,  num:9  ,  [  name:a  +  num:2  +  num:1  ]  )  ;
show  [  name:b  +  name:a  ]
```

That is 29 tokens. Decisions worth checking: `put`, `max` and `show` match the name class but are grammar literals, so they become keywords; `4;` splits because `;` is not in any number regexp; the comment runs to the end of its line only.

## B.2 Derive tree shape from grammar choices

A parser accepts or rejects a token sequence according to a grammar and builds a syntax tree that keeps semantically relevant structure. A common trap is to use Expr → Expr + Expr | Expr * Expr | Number, which admits readings (2+3)*4 and 2+(3*4). Split the grammar into layers for expressions, products, and atoms if multiplication should bind tighter. For a top-down predictive parser, represent chains as a first term followed by zero or more operator-and-term pairs; construct left-associative operator trees by folding from the left.

**Worked parse.** With layered precedence, 2+3*4 yields Add(Int(2), Mul(Int(3), Int(4))), which evaluates to 14. With a subtraction chain, 9-4-1 yields Sub(Sub(9,4),1) and evaluates to 4. Folding from the right instead yields 6, so a passing test containing only addition would not expose the wrong fold shape.

### Concrete syntax, parse trees and abstract syntax

A grammar is a set of productions `A ::= α`; a derivation repeatedly replaces a nonterminal by one of its right-hand sides. The parse tree records every token, including parentheses and separators. The abstract syntax tree keeps only what later stages need: which production was used, and the meaningful parts (subtrees, identifiers, numbers). In SLLGEN each production name is a variant of the abstract syntax and the literal strings disappear.

### Predictive (LL(1)) parsing

A recursive-descent parser has one procedure per nonterminal. LL(1) means: read the input Left to right, build a Leftmost derivation, and decide every choice by looking at 1 token. Two sets make the decisions precise:

```text
FIRST(α)   the tokens that can begin a string derived from α
FOLLOW(A)  the tokens that can come right after A in some derivation
```

A grammar is LL(1) when every such choice is decided by the next token: the alternatives of a nonterminal have disjoint FIRST sets, and a repetition can tell from one token whether to go round again (precise conditions for SLLGEN's forms are in B.3).

Three standard obstacles and their cures:

```text
Left recursion      E ::= E "+" T | T
                    E calls E without consuming a token: infinite recursion.
   cure             E ::= T {"+" T}*          then fold the list from the left

Common prefix       S ::= id "=" E ";" | id "(" args ")" ";"
                    both start with id; one token cannot decide.
   cure             S ::= id Tail ;  Tail ::= "=" E ";" | "(" args ")" ";"     (left factoring)

Repetition clash    P ::= {S}* E   where S and E can both start with id
                    after each S, seeing id does not say "another S" or "now E".
   cure             make the two start differently, e.g. a keyword: S ::= "put" id "=" E ";"
```

This is why the book's languages use prefix forms such as `-(e1, e2)`, `zero?(e)`, `if … then … else …`, `let … in …` and `(e1 e2)` for calls: every expression production starts with a distinct token (a number, an identifier, or a keyword or parenthesis used by no other production), so one token always decides.

### Worked example 2: precedence and associativity by running a parser

The layered grammar, written with repetitions:

```text
expr ::= term {("+" | "-") term}*
term ::= atom {"*" atom}*
atom ::= number | "(" expr ")"
```

A recursive-descent parser for this grammar has one procedure per line; `expr` and `term` each parse a first item and then loop while the next token is one of their operators, collecting a flat list. Folding the list from the left gives the expected trees. Running such a parser (about 30 lines of Python, in the same style as the BOX parser in B.3) gives:

```text
2+3*4   →  ('+', 2, ('*', 3, 4))      value 14
9-4-1   →  ('-', ('-', 9, 4), 1)      value 4
9-4-1 folded from the right  →  ('-', 9, ('-', 4, 1))   value 6
```

The repetition gives a flat list (9, [4, 1]); the grammar does not decide associativity, the fold does. That is exactly the situation with SLLGEN's `arbno`, which hands the interpreter a list.

## B.3 Use SLLGEN to connect a grammar and its data model

SLLGEN ties lexical rules and grammar productions to constructors for abstract syntax. Plan the constructors as part of the interpreter interface: an application production can create Call(name, args) while parentheses and comma separators simply delimit the source text. For an optional or repeated field, decide whether downstream visitors receive a list, a separate variant, or another shape; then verify a representative parse rather than relying on a guess.

When two alternatives share an initial prefix, factor out that prefix or refactor the grammar so the predictive parser can choose from the token stream. Avoid assuming that every context-free grammar can be used directly just because its intended language is well-defined. Read the [EOPL language documentation](https://docs.racket-lang.org/eopl/) when using Racket's pedagogical package, whose facilities should be distinguished from general Scheme parser interfaces.

**Worked integration.** For mix(24, level2), first test the token sequence, then verify the parser creates Call(mix, [Int(24), Var(level2)]). Finally, feed that AST directly to the evaluator and confirm that lookup supplies the value for level2. If the tree is correct but its name is reported unbound, debug evaluation, not the scanner.

### Grammar specifications

A grammar is a list of productions

```text
(lhs-nonterminal (rhs-item …) production-name)

rhs-item ::= nonterminal                      a subtree
           | lexical-class-name               e.g. name, num: a token's data
           | "literal"                        matched and discarded (becomes a keyword)
           | (arbno rhs-item …)               zero or more repetitions of the sequence
           | (separated-list rhs-item … "s")  zero or more, with "s" between them
```

The first production's left-hand side is the start symbol. Several productions may share a left-hand side; they are the alternatives.

### From productions to datatypes

`sllgen:make-define-datatypes` generates one `define-datatype` per nonterminal:

```text
datatype name          = the nonterminal (predicate: nonterminal?)
one variant            per production, named by the production name
one field              per non-literal rhs item, left to right
field predicate        nonterminal → nonterminal?
                       class with symbol action → symbol?,  number action → number?,
                       string action → string?
inside arbno / separated-list   → (list-of p)  for each item, one parallel list per item
nested arbno                    → (list-of (list-of p))
```

Field names are invented by SLLGEN; `cases` binds fields by position, so the names never matter in interpreter code.

The BOX grammar:

```scheme
(define box-grammar
  '((program   ((arbno statement) "show" expr)                  a-program)
    (statement ("put" name "=" expr ";")                        put-stmt)
    (expr      (num)                                            num-expr)
    (expr      (name)                                           name-expr)
    (expr      ("max" "(" (separated-list expr ",") ")")        max-expr)
    (expr      ("[" expr (arbno "+" expr) "]")                  sum-expr)))
```

The datatypes it implies (field names chosen here for readability):

```scheme
(define-datatype program program?
  (a-program (stmts (list-of statement?)) (result expr?)))
(define-datatype statement statement?
  (put-stmt (var symbol?) (rhs expr?)))
(define-datatype expr expr?
  (num-expr  (n number?))
  (name-expr (id symbol?))
  (max-expr  (args (list-of expr?)))
  (sum-expr  (first expr?) (rest (list-of expr?))))
```

When an `arbno` contains two non-literal items, as in a `let` with several bindings, `("let" (arbno name "=" expr) "in" expr)`, the variant gets two parallel lists, `(list-of symbol?)` for the names and `(list-of expr?)` for the right-hand sides, plus the body.

### The SLLGEN entry points

```text
(sllgen:make-string-scanner lex-spec grammar)   → procedure: string → list of tokens
(sllgen:make-string-parser  lex-spec grammar)   → procedure: string → abstract syntax tree
(sllgen:make-stream-parser  lex-spec grammar)   → parser over a character stream (interactive use)
(sllgen:make-define-datatypes lex-spec grammar) → defines the datatypes above
(sllgen:list-define-datatypes lex-spec grammar) → returns those definitions as a list, to inspect
(sllgen:show-define-datatypes lex-spec grammar) → prints them
(sllgen:make-rep-loop prompt eval-proc stream-parser) → a read-eval-print loop
```

The usual pattern is to define `scan&parse` with `sllgen:make-string-parser` and run `value-of-program` on its result. In Racket's `#lang eopl` the `make-…` forms are syntax and take quoted literal tables or names defined at top level as quoted tables.

### How SLLGEN's parser decides

```text
choosing a production for A     look at the next token; it must be in FIRST of exactly one
                                alternative of A
(arbno β…)                       if the next token ∈ FIRST(β…), parse another round; otherwise
                                stop. Needs FIRST(β…) ∩ (what may follow the arbno) = ∅
(separated-list β… "s")          if the next token ∈ FIRST(β…), parse one item, then continue
                                while the next token is "s"; otherwise the list is empty.
                                Needs "s" not to be able to follow the list
```

SLLGEN builds this table when the parser is constructed, so a grammar that breaks these conditions is reported at that point rather than by a wrong parse later.

### Worked example 3: the BOX parse, checked by running it

Parsing the program of worked example 1 with the tokens shown there:

```text
program:   next = put   ∈ FIRST(statement) → statement
  statement: put name:a = expr ;    expr sees num:4 → num-expr
program:   next = put   → statement
  statement: put name:b = expr ;
    expr sees max → max-expr; separated-list: next = name ∈ FIRST(expr) → item
      item 1: name-expr a;  next = "," → continue
      item 2: num-expr 9;   next = "," → continue
      item 3: expr sees "[" → sum-expr; its first expr sees name → name-expr a;
              arbno: next "+" → num-expr 2; next "+" → num-expr 1; next "]" → stop
      next = ")" → list ends
program:   next = show  ∉ FIRST(statement) → arbno stops; "show" expr
  expr sees "[" → sum-expr(name-expr b, [name-expr a])
```

Evaluating (sum = add all, max = largest): a = 4; b = max(4, 9, 4 + 2 + 1) = max(4, 9, 7) = 9; result b + a = 13.

The same scanner and parser written in Python, mirroring the SLLGEN specification one rule per branch:

```python
import re
LEX = [("skip", r"\s+|#[^\n]*"), ("name", r"[A-Za-z][A-Za-z0-9_]*"), ("num", r"[0-9]+")]
LITERALS = ["put", "=", ";", "show", "max", "(", ")", ",", "[", "+", "]"]

def scan(s):
    toks, i = [], 0
    while i < len(s):                     # longest match; earlier entry wins a tie
        cands = [(len(m.group()), -k, cls) for k, (cls, rx) in enumerate(LEX)
                 if (m := re.compile(rx).match(s, i)) and m.group()]
        cands += [(len(l), -99, l) for l in LITERALS if s.startswith(l, i)]
        if not cands: raise SyntaxError("no token at %r" % s[i])
        n, _, cls = max(cands); text = s[i:i + n]; i += n
        if cls == "skip": continue
        if text in LITERALS: cls = text                      # keyword
        toks.append((cls, int(text) if cls == "num" else text))
    return toks + [("eof", None)]

class Parser:
    def __init__(self, s): self.toks, self.i = scan(s), 0
    def look(self): return self.toks[self.i][0]
    def take(self, cls):
        if self.look() != cls: raise SyntaxError("expected %s, saw %s" % (cls, self.look()))
        self.i += 1; return self.toks[self.i - 1][1]
    def program(self):                    # {statement}* show expr
        stmts = []
        while self.look() == "put":       # arbno: go round again on FIRST(statement)
            self.take("put"); n = self.take("name"); self.take("=")
            stmts.append(("put-stmt", n, self.expr())); self.take(";")
        self.take("show"); e = self.expr(); self.take("eof")
        return ("a-program", stmts, e)
    def expr(self):
        k = self.look()                   # one token picks the production
        if k in ("num", "name"): return (k + "-expr", self.take(k))
        if k == "max":                    # separated-list
            self.take("max"); self.take("("); args = []
            if self.look() != ")":
                args.append(self.expr())
                while self.look() == ",": self.take(","); args.append(self.expr())
            self.take(")"); return ("max-expr", args)
        self.take("["); first, rest = self.expr(), []
        while self.look() == "+": self.take("+"); rest.append(self.expr())
        self.take("]"); return ("sum-expr", first, rest)

def run(tree, env={}):
    ev = lambda e: (e[1] if e[0] == "num-expr" else env[e[1]] if e[0] == "name-expr"
                    else max(map(ev, e[1])) if e[0] == "max-expr"
                    else ev(e[1]) + sum(map(ev, e[2])))
    for _, n, e in tree[1]: env[n] = ev(e)
    return ev(tree[2])

src = """put a = 4;   # first
put b = max(a, 9, [a + 2 + 1]);
show [b + a]"""
print(len(scan(src)) - 1, "tokens")
tree = Parser(src).program()
print(tree[1][1])
print(run(tree))
print(scan("shown show max maxi"))
```

It prints `29 tokens`, the second statement's tree (the same shape as above), the value `13`, and shows `shown` and `maxi` scanned as names but `show` and `max` as keywords. `show max(1,)` fails right after the comma (the comma committed the parser to another item, and `)` starts no expression); `put a = 1 show a` fails because `;` is missing where `show` appears.

### Worked example 4: grammars SLLGEN would reject, and their repairs

Each claim below was checked with a small FIRST/FOLLOW conflict checker written for this note.

```text
(1) Repetition clash
    (program ((arbno statement) expr) a-program)
    (statement (name "=" expr ";") assign-stmt)
    After a statement, the token name could start another statement or the final expr.
    Repair: give statements a keyword ("put" name "=" expr ";"), as BOX does.

(2) Common prefix
    (expr (name) name-expr)
    (expr (name "(" (separated-list expr ",") ")") call-expr)
    Both alternatives start with name.
    Repair without a new nonterminal: one production with a repetition,
    (expr (name (arbno "(" (separated-list expr ",") ")")) name-or-call)
    which allows x, f(1, 2) and even g(1)(2); the field is a list of argument lists,
    (list-of (list-of expr?)), empty for a plain variable.

(3) Left recursion
    (expr (expr "+" term) plus-expr)   (expr (term) term-expr)
    Repair: (expr (term (arbno "+" term)) sum-expr) and fold the list in the interpreter.

(4) Repetition swallowing its own terminator
    (expr ("[" (arbno expr "+") expr "]") sum-expr)
    Inside the brackets, a token that starts expr could begin another "expr +" round
    or the final expr: FIRST overlaps.
    Repair: the BOX form "[" expr (arbno "+" expr) "]", which decides on the "+".
```

**Q: Should a scanner reject an unmatched right parenthesis?** In the ordinary split, it can emit the right-parenthesis token; the grammar rejects the unmatched structure. **Q: Does valid syntax imply valid types?** No. For example, a syntactically valid addition can still have operands a checker rejects.

## Common mistakes / exam traps

- **Forgetting longest match.** `letx` is one identifier, not the keyword `let` followed by `x`; in the book's later languages `x-1` is one identifier.
- **Writing "one or more" as arbno.** `(arbno digit)` accepts the empty string; a number class needs `digit (arbno digit)` so that at least one digit is required.
- **Thinking literals produce fields.** Strings in a production are matched and discarded; only nonterminals and lexical classes become fields.
- **arbno with several items gives several lists, not a list of pairs.** `(arbno name "=" expr)` yields a list of names and a separate list of exprs of equal length.
- **separated-list vs terminator.** `(separated-list expr ",")` accepts `1,2` and the empty list but rejects `1,2,`; `(arbno expr ",")` accepts `1,2,` and rejects `1,2`.
- **A repetition followed by something that starts the same way.** The arbno has to decide from one token whether to continue; this is the conflict students miss most often.
- **Associativity from the grammar.** With `arbno` the parser returns a flat list; left or right association is decided by how the interpreter folds it.

## Cheat sheet

```text
LEXICAL SPEC   ((class (regexp …) action) …)
  regexp:  "text" | letter | digit | whitespace | any | (not #\c)
           | (or r …) | (arbno r) | (concat r …)        top-level list = concat
  action:  skip | symbol | number | string
  scanning: longest match; ties → earlier entry; grammar literals are tokens;
            symbol text equal to a literal → keyword

GRAMMAR        ((lhs (item …) production-name) …)      first lhs = start symbol
  item:    nonterminal | class | "literal" | (arbno item …) | (separated-list item … "sep")
  datatype per nonterminal, variant per production, field per non-literal item
  arbno/separated-list items → (list-of p), one list per item; nested → list of lists

LL(1)
  FIRST(α) = tokens that can start α;  FOLLOW(A) = tokens that can follow A
  alternatives: disjoint FIRST sets
  arbno: FIRST(body) ∩ (what may follow) = ∅;  separated-list: separator cannot follow it
  fixes: left recursion → X (arbno op X);  common prefix → left factor or arbno;
         clash → distinguishing keyword

API   make-string-scanner, make-string-parser, make-stream-parser,
      make-define-datatypes, list-define-datatypes, show-define-datatypes, make-rep-loop
```

## Practice problems with solutions

**1. (Tokenise)** Using the module languages' lexical rules (identifiers: a letter followed by letters, digits, `_`, `-` or `?`; numbers: digits, optionally preceded by `-`), tokenise `-(x-1,-2)` and `zero?(n) zero?x`.

**Solution.** `-` `(` identifier `x-1` `,` number −2 `)`. At the start, `-(` is not a number (a digit must follow `-`), so the literal `-` is the longest match. `x-1` is one identifier by longest match; `-2` is one number. Second string: keyword `zero?` (identifier text that is a grammar literal), `(`, identifier `n`, `)`, identifier `zero?x` (longer than the keyword). Both results were produced by the reference tokenizer used for chapter 8.

**2. (Write a lexical spec)** Write SLLGEN entries for: whitespace and comments from `//` to the end of a line (both skipped); identifiers that start with a letter and continue with letters, digits or `!`; non-negative integers. Then tokenise `go! 12//x`.

**Solution.**

```scheme
'((ws      (whitespace) skip)
  (comment ("//" (arbno (not #\newline))) skip)
  (ident   (letter (arbno (or letter digit "!"))) symbol)
  (int     (digit (arbno digit)) number))
```

`digit (arbno digit)` forces at least one digit; `(not #\newline)` ends the comment at the line end. `go! 12//x` gives identifier `go!` and number 12; `//x` is a comment.

**3. (Datatypes)** Give the variants SLLGEN generates for

```scheme
(stmt ("for" ident "in" (separated-list expr ",") "do" (arbno stmt) "end") for-stmt)
(expr ("let" (arbno ident "=" expr) "in" expr) let-expr)
```

**Solution.** `for-stmt` has three fields: `symbol?` for the loop variable, `(list-of expr?)` for the values, `(list-of stmt?)` for the body. `let-expr` has three fields: `(list-of symbol?)` for the bound names, `(list-of expr?)` for their right-hand sides (two parallel lists, same length), and `expr?` for the body. The strings "for", "in", ",", "do", "end", "let", "=" produce no fields.

**4. (Spot the conflict)** Is this grammar LL(1)? Fix it if not.

```scheme
(block ("{" (arbno decl) (arbno stmt) "}") a-block)
(decl  (ident ":" ident ";") a-decl)
(stmt  (ident "=" expr ";") assign)
```

**Solution.** No. After each declaration the parser sees `ident` and cannot tell whether another decl or the first stmt begins: FIRST(decl) = {ident} overlaps what follows the first arbno (FIRST(stmt) ∪ {"}"} = {ident, "}"}). Seeing `:` would decide, but that is the second token. Fix: start declarations with a keyword, `(decl ("var" ident ":" ident ";") a-decl)`; then FIRST(decl) = {var} is disjoint. (Checked with the conflict checker: conflict on ident before, none after.)

**5. (Left recursion and associativity)** Rewrite `(diff (diff "-" num) sub)`, `(diff (num) one)` for SLLGEN. Write the fold that gives the usual meaning and evaluate `10-3-2` with it and with a right fold.

**Solution.** `(diff (num (arbno "-" num)) diff-chain)` produces fields n0 and a list [n1 … nk]. Left fold: v = n0, then v = v − ni for each i. For `10-3-2`: (10 − 3) − 2 = 5. A right fold computes 10 − (3 − 2) = 9, which is wrong for subtraction. With only additions in a test both folds agree, so test with subtraction.

**6. (Left factoring)** Make this LL(1): `(stmt (ident "=" expr ";") assign)` and `(stmt (ident "(" (separated-list expr ",") ")" ";") call)`.

**Solution.** Factor out the shared identifier: `(stmt (ident stmt-tail) a-stmt)`, `(stmt-tail ("=" expr ";") assign-tail)`, `(stmt-tail ("(" (separated-list expr ",") ")" ";") call-tail)`. The two tails start with `=` and `(`, so one token decides. (Before: conflict on ident; after: none, by the checker.)

**7. (Extend the language)** Add negation `neg e` to BOX: give the production, the new variant, the parser branch, the evaluator case, and the value of `show [neg 3 + 10]`.

**Solution.** Production `(expr ("neg" expr) neg-expr)`; variant `(neg-expr (arg expr?))`. "neg" starts no other production, so the grammar stays LL(1). Parser: in expr, `if k == "neg": take("neg"); return ("neg-expr", expr())`, and add "neg" to the literals so the scanner makes it a keyword. Evaluator: `neg-expr` → −(value of arg). In `[neg 3 + 10]`, `neg` takes the single expression `3`; control returns to the sum's arbno, which sees `+`. Tree: sum-expr(neg-expr(num-expr 3), [num-expr 10]); value −3 + 10 = 7 (checked by running the extended parser).

**8. (Separators versus terminators)** Compare `("max" "(" (separated-list expr ",") ")")` with `("max" "(" (arbno expr ",") ")")` on `max()`, `max(1,2)` and `max(1,2,)`. Are both LL(1)?

**Solution.** separated-list: `max()` accepted (empty list), `max(1,2)` accepted, `max(1,2,)` rejected (after the comma an expr is required, and `)` cannot start one). arbno with `","` inside: each round is expr followed by a comma, so `max()` accepted, `max(1,2)` rejected (after 2 the parser needs `,` but sees `)`), `max(1,2,)` accepted. Both are LL(1): the repetition continues only when the next token is in FIRST(expr), and `)` is not.
