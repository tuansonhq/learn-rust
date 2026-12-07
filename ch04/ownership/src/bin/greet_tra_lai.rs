// Chương 4 — Phần B, cách 2: hàm trả lại String cho người gọi
// Chạy: cargo run --bin greet_tra_lai

fn main() {
    let name = String::from("Sơn");
    let name = greet(name); // move vào hàm, rồi nhận lại quyền sở hữu qua giá trị trả về
    let name = greet(name);
    println!("Sau 2 lần chào, name vẫn là: {name}");
}

fn greet(n: String) -> String {
    println!("Xin chào {n}");
    n // trả ownership về lại cho người gọi
}
