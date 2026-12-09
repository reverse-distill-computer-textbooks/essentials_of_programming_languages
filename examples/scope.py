"""Small call-by-value lexical-address interpreter; Python 3.10+."""
import sys
import unittest


def resolve(term, context=()):
    tag, *args = term
    if tag == "num":
        return term
    if tag == "var":
        name, = args
        if name not in context:
            raise ValueError("unbound name")
        return ("slot", context.index(name))
    if tag == "fn":
        name, body = args
        return ("fn", resolve(body, (name, *context)))
    if tag == "let":
        name, init, body = args
        return ("let", resolve(init, context), resolve(body, (name, *context)))
    if tag in ("call", "add"):
        return (tag, *(resolve(arg, context) for arg in args))
    raise ValueError("unknown syntax")


class Closure:
    def __init__(self, body, captures, name=None):
        self.body, self.captures, self.name = body, captures, name


def eval_slots(term, slots=()):
    tag, *args = term
    if tag == "num":
        return args[0]
    if tag == "slot":
        return slots[args[0]]
    if tag == "fn":
        return Closure(args[0], slots)
    if tag == "let":
        init, body = args
        return eval_slots(body, (eval_slots(init, slots), *slots))
    left = eval_slots(args[0], slots)
    right = eval_slots(args[1], slots)
    if tag == "add":
        if not isinstance(left, int) or not isinstance(right, int):
            raise ValueError("expected numbers")
        return left + right
    if not isinstance(left, Closure):
        raise ValueError("expected a function")
    return eval_slots(left.body, (right, *left.captures))


def eval_names(term, bindings=None):
    """Independent reference: lookup by name in a copied dictionary."""
    bindings = {} if bindings is None else bindings
    tag, *args = term
    if tag == "num":
        return args[0]
    if tag == "var":
        name, = args
        if name not in bindings:
            raise ValueError("unbound name")
        return bindings[name]
    if tag == "fn":
        name, body = args
        return Closure(body, bindings.copy(), name)
    if tag == "let":
        name, init, body = args
        value = eval_names(init, bindings)
        return eval_names(body, {**bindings, name: value})
    left = eval_names(args[0], bindings)
    right = eval_names(args[1], bindings)
    if tag == "add":
        if not isinstance(left, int) or not isinstance(right, int):
            raise ValueError("expected numbers")
        return left + right
    if not isinstance(left, Closure):
        raise ValueError("expected a function")
    return eval_names(left.body, {**left.captures, left.name: right})


def examples():
    n = lambda x: ("num", x)
    v = lambda x: ("var", x)
    f = lambda x, b: ("fn", x, b)
    l = lambda x, a, b: ("let", x, a, b)
    c = lambda a, b: ("call", a, b)
    a = lambda x, y: ("add", x, y)
    lexical = l("x", n(10), l("f", f("y", a(v("x"), v("y"))),
                 l("x", n(100), c(v("f"), n(2)))))
    higher = c(c(f("x", f("y", a(v("x"), v("y")))), n(3)), n(4))
    shadow = l("x", n(3), l("x", a(v("x"), n(2)), v("x")))
    return (lexical, 12), (higher, 7), (shadow, 5)


class Tests(unittest.TestCase):
    def test_examples(self):
        for program, expected in examples():
            self.assertEqual(eval_slots(resolve(program)), expected)
            self.assertEqual(eval_names(program), expected)

    def test_exact_addresses(self):
        self.assertEqual(resolve(("fn", "x", ("fn", "y",
                         ("add", ("var", "x"), ("var", "y"))))),
                         ("fn", ("fn", ("add", ("slot", 1), ("slot", 0)))))

    def test_static_unbound(self):
        with self.assertRaisesRegex(ValueError, "unbound name"):
            resolve(("fn", "x", ("var", "missing")))
        with self.assertRaisesRegex(ValueError, "unbound name"):
            resolve(("let", "x", ("var", "x"), ("var", "x")))

    def test_error_order(self):
        # Calls evaluate the callee then the argument, then check callability.
        programs = [
            (("call", ("num", 1), ("num", 2)), "expected a function"),
            (("call", ("num", 1), ("add", ("fn", "k", ("var", "k")),
                                         ("num", 2))), "expected numbers"),
            (("add", ("call", ("num", 1), ("num", 2)),
                     ("add", ("fn", "k", ("var", "k")), ("num", 3))),
                     "expected a function"),
        ]
        for term, message in programs:
            for run in (lambda t: eval_slots(resolve(t)), eval_names):
                with self.assertRaisesRegex(ValueError, message):
                    run(term)

    def test_differential_nested(self):
        result = ("num", 0)
        for x in range(1, 51):
            result = ("let", "x", result, ("call", ("fn", "y",
                       ("add", ("var", "x"), ("var", "y"))), ("num", x)))
            self.assertEqual(eval_slots(resolve(result)), x * (x + 1) // 2)
            self.assertEqual(eval_slots(resolve(result)), eval_names(result))


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "--test":
        unittest.main(argv=[sys.argv[0], *sys.argv[2:]])
    else:
        for title, (program, _) in zip(("lexical", "higher-order", "shadow"), examples()):
            print(f"{title}: {eval_slots(resolve(program))}")
