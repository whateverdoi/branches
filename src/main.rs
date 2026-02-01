//输出第n个斐波那契数
use std::io;

fn fib(n: u64) -> u128 {
    let mut a: u128 = 0;
    let mut b: u128 = 1;

    for _ in 0..n -1{
        let next = a + b;
        a = b;
        b = next;
    }

    a
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let n: u64 = input.trim().parse().unwrap();
    println!("{}", fib(n));
}
