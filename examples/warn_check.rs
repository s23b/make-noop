use make_noop::{make_noop, noop_returns};
use std::collections::HashMap; // used only inside a noop'd body
use std::fmt::Write as _; // used only inside a noop'd body

#[make_noop]
fn builds_map(n: usize) -> usize {
    let mut m = HashMap::new();
    m.insert(n, n);
    m.len()
}

#[make_noop]
fn returns_via_return(flag: bool) -> u32 {
    if flag {
        return 1;
    }
    2
}

#[make_noop]
fn void_with_arg(name: &str) {
    let mut s = String::new();
    let _ = write!(s, "{name}");
    println!("{s}");
}

struct S;
#[make_noop]
impl S {
    fn method(&self, value: i32) -> i32 {
        value * 2
    }
}

#[noop_returns(7)]
fn custom(x: i32) -> i32 {
    x + 1
}

fn main() {
    assert_eq!(builds_map(3), 0);
    assert_eq!(returns_via_return(true), 0);
    void_with_arg("hi");
    assert_eq!(S.method(2), 0);
    assert_eq!(custom(3), 7);
}
