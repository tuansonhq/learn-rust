// Bài 1: Tràn số (integer overflow)
// So sánh: `cargo run --bin tran_so` và `cargo run --release --bin tran_so`
fn main() {
    let x: u8 = 255;
    let y: u8 = "1".parse().unwrap(); // dùng parse để compiler không biết trước giá trị
    println!("{}", x + y);
}
