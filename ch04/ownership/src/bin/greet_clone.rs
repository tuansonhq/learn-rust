// Chương 4 — Phần B, cách 1: sửa bằng .clone()
// Chạy: cargo run --bin greet_clone
//
// Bản gốc lỗi ở dòng greet(name) THỨ HAI:
//   error[E0382]: use of moved value: `name`
//   lần gọi đầu đã move `name` vào tham số `n`, nên lần sau không còn gì để dùng.

fn main() {
    let name = String::from("Sơn");
    greet(name.clone()); // truyền một bản sao, name vẫn giữ nguyên
    greet(name);         // lần cuối dùng: cho move luôn, không cần clone
}

fn greet(n: String) {
    println!("Xin chào {n}");
}
