// Chương 4 — Phần B, mục 1: Ownership khi truyền vào hàm
// Chạy: cargo run --bin ham

fn main() {
    let s = String::from("hello");
    takes_ownership(s);            // s bị MOVE vào hàm
    // println!("{s}");            // ❌ bỏ comment để xem lỗi E0382: s đã bị move ở dòng trên

    let x = 5;
    makes_copy(x);                 // i32 là Copy nên x được copy vào hàm
    println!("x vẫn dùng được: {x}");   // ✅
}

fn takes_ownership(some_string: String) {
    println!("{some_string}");
}   // some_string ra khỏi scope: drop, bộ nhớ trên heap được giải phóng

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}   // ra khỏi scope nhưng không có gì đặc biệt (dữ liệu nằm trên stack)
