//! Call-by-value lexical-address evaluator. Compile with rustc --edition=2021.
#[derive(Debug, PartialEq, Clone)]
enum Expr {
    Num(i64),
    Var(&'static str),
    Slot(usize),
    Fn(&'static str, Box<Expr>),
    Let(&'static str, Box<Expr>, Box<Expr>),
    Call(Box<Expr>, Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
}

#[derive(Clone)]
enum Value {
    Num(i64),
    Closure(Box<Expr>, Vec<Value>),
}

type Fallible<T> = Result<T, &'static str>;
use Expr::*;

fn resolve(t: &Expr, scope: &[&'static str]) -> Fallible<Expr> {
    fn extend(name: &'static str, scope: &[&'static str]) -> Vec<&'static str> {
        std::iter::once(name).chain(scope.iter().copied()).collect()
    }
    let child = |e| resolve(e, scope).map(Box::new);
    Ok(match t {
        Num(_) => t.clone(),
        Var(name) => Slot(scope.iter().position(|&x| x == *name).ok_or("unbound name")?),
        Fn(name, body) => Fn("", Box::new(resolve(body, &extend(name, scope))?)),
        Let(name, init, body) => Let("", child(init)?,
                                    Box::new(resolve(body, &extend(name, scope))?)),
        Call(a, b) => Call(child(a)?, child(b)?),
        Add(a, b) => Add(child(a)?, child(b)?),
        Slot(_) => return Err("source term already has a slot"),
    })
}

fn eval(t: &Expr, slots: &[Value]) -> Fallible<Value> {
    fn extend(v: Value, slots: &[Value]) -> Vec<Value> {
        std::iter::once(v).chain(slots.iter().cloned()).collect()
    }
    match t {
        Num(n) => Ok(Value::Num(*n)),
        Slot(i) => slots.get(*i).cloned().ok_or("invalid slot"),
        Fn(_, body) => Ok(Value::Closure(body.clone(), slots.to_vec())),
        Let(_, init, body) => eval(body, &extend(eval(init, slots)?, slots)),
        Call(f, arg) => {
            let callee = eval(f, slots)?;
            let value = eval(arg, slots)?;
            match callee {
                Value::Closure(body, captured) => eval(&body, &extend(value, &captured)),
                _ => Err("expected a function"),
            }
        }
        Add(a,b) => {
            let left = eval(a, slots)?;
            let right = eval(b, slots)?;
            match (left, right) {
                (Value::Num(x), Value::Num(y)) =>
                    x.checked_add(y).map(Value::Num).ok_or("integer overflow"),
                _ => Err("expected numbers"),
            }
        }
        Var(_) => Err("unresolved name"),
    }
}

fn f(name: &'static str, body: Expr) -> Expr { Fn(name, Box::new(body)) }
fn l(name: &'static str, init: Expr, body: Expr) -> Expr {
    Let(name, Box::new(init), Box::new(body))
}
fn c(a: Expr, b: Expr) -> Expr { Call(Box::new(a), Box::new(b)) }
fn a(x: Expr, y: Expr) -> Expr { Add(Box::new(x), Box::new(y)) }
fn run(program: &Expr) -> Fallible<i64> {
    match eval(&resolve(program, &[])?, &[])? {
        Value::Num(n) => Ok(n),
        _ => Err("expected a numeric result"),
    }
}

fn examples() -> [(Expr, i64); 3] {
    let lexical = l("x", Num(10), l("f", f("y", a(Var("x"), Var("y"))),
                  l("x", Num(100), c(Var("f"), Num(2)))));
    let higher = c(c(f("x", f("y", a(Var("x"), Var("y")))), Num(3)), Num(4));
    let shadow = l("x", Num(3), l("x", a(Var("x"), Num(2)), Var("x")));
    [(lexical, 12), (higher, 7), (shadow, 5)]
}

fn main() {
    for (title, (program, _)) in ["lexical", "higher-order", "shadow"].into_iter().zip(examples()) {
        println!("{title}: {}", run(&program).expect("valid example"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_examples() {
        for (program, n) in examples() { assert_eq!(run(&program), Ok(n)); }
    }
    #[test]
    fn exact_addresses() {
        assert_eq!(resolve(&f("x", f("y", a(Var("x"), Var("y")))), &[]),
                   Ok(f("", f("", a(Slot(1), Slot(0))))));
    }
    #[test]
    fn static_unbound() {
        assert_eq!(resolve(&f("x", Var("missing")), &[]), Err("unbound name"));
        assert_eq!(resolve(&l("x", Var("x"), Var("x")), &[]), Err("unbound name"));
    }
    #[test]
    fn error_order() {
        assert_eq!(run(&c(Num(1), Num(2))), Err("expected a function"));
        assert_eq!(run(&c(Num(1), a(f("k", Var("k")), Num(2)))), Err("expected numbers"));
        assert_eq!(run(&a(c(Num(1), Num(2)), a(f("k", Var("k")), Num(3)))),
                   Err("expected a function"));
    }
    #[test]
    fn nested() {
        let mut program = Num(0);
        for x in 1..=50 {
            program = l("x", program, c(f("y", a(Var("x"), Var("y"))), Num(x)));
            assert_eq!(run(&program), Ok(x * (x + 1) / 2));
        }
    }
}
