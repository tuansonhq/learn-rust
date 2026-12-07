// Chương 4 — Phần A: Ownership & move
// Chạy: cargo run

fn main() {
    // --- 1 & 2. Move s1 -> s2, sửa bằng .clone() ---
    let s1 = String::from("hello");
    let s2 = s1.clone(); // copy cả dữ liệu trên heap -> s1 vẫn dùng được
    // let s2 = s1;      // <- nếu viết thế này: s1 bị move, dòng println dưới báo lỗi E0382

    println!("s1 = {s1}, s2 = {s2}");

    // --- 3. Đoán trước: đoạn nào lỗi? ---

    // (a) OK: i32 có Copy -> `let b = a` sao chép giá trị, a vẫn dùng được
    let a = 10;
    let b = a;
    println!("(a) a = {a}, b = {b}");

    // (b) OK: tuple chỉ chứa kiểu Copy (i32, f64) thì cả tuple cũng là Copy
    let t = (1, 2.5);
    let u = t;
    println!("(b) t = {:?}, u = {:?}", t, u);

    // (c) LỖI nếu viết `let q = p;` rồi dùng p:
    //     tuple chứa String -> không phải Copy -> p bị move sang q
    //     error[E0382]: borrow of moved value: `p`
    // Sửa bằng .clone():
    let p = (1, String::from("x"));
    let q = p.clone();
    println!("(c) p = {:?}, q = {:?}", p, q);
}
