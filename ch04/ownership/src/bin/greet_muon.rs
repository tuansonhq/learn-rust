// Chương 4 — Phần B, cách 3 (xem trước phần References & Borrowing)
// Chạy: cargo run --bin greet_muon
//
// greet chỉ cần ĐỌC tên, không cần sở hữu -> nhận &String (mượn) thay vì String.

fn main() {
    let name = String::from("Sơn");
    greet(&name); // cho mượn: không move, không copy dữ liệu heap
    greet(&name); // name vẫn là của main nên mượn tiếp được
    println!("name vẫn còn nguyên: {name}");
}

fn greet(n: &String) {
    println!("Xin chào {n}");
} // n chỉ là reference, ra khỏi scope KHÔNG drop dữ liệu của name
