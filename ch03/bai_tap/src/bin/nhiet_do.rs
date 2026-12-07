// Bài cuối chương 3 — Đổi nhiệt độ
// Chạy: cargo run --bin nhiet_do

fn main() {
    println!("{:>6} | {:>6}", "°C", "°F");
    println!("-------+-------");

    for c in (0..=100).step_by(10) {
        let c = c as f64; // range số nguyên -> đổi sang f64 để tính
        println!("{:>6} | {:>6}", c, c_to_f(c));
    }

    // Kiểm tra chiều ngược lại
    println!();
    println!("212°F = {}°C", f_to_c(212.0));
    println!("98.6°F = {:.1}°C", f_to_c(98.6));
    println!("-40°F = {}°C", f_to_c(-40.0));
}

// Hàm c_to_f từ bài tập chương 3.3 (ham.rs)
fn c_to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn f_to_c(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}
