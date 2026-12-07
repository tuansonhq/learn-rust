// Bài cuối chương 3 — Fibonacci (dùng vòng lặp, không đệ quy)
// Chạy: cargo run --bin fibonacci

fn main() {
    for n in 0..=10 {
        print!("{} ", fibonacci(n));
    }
    println!();

    println!("F(47) = {}", fibonacci(47)); // số lớn nhất còn vừa u32
    println!("F(50) = {}", fibonacci(50)); // vượt u32::MAX = 4294967295
    println!("u32::MAX = {}", u32::MAX);
}

fn fibonacci(n: u32) -> u64 {
    let mut a: u64 = 0; // F(i)
    let mut b: u64 = 1; // F(i + 1)

    for _ in 0..n {
        let tiep = a + b;
        a = b;
        b = tiep;
    }

    a
}
