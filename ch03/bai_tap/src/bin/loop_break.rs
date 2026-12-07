// Bài cuối chương 3 — loop + break giá_trị
// Tìm số đầu tiên lớn hơn 1000 chia hết cho cả 7 và 13
// Chạy: cargo run --bin loop_break

fn main() {
    let mut n = 1001;

    let ket_qua = loop {
        if n % 7 == 0 && n % 13 == 0 {
            break n; // thoát vòng lặp và trả n ra làm giá trị của loop
        }
        n += 1;
    };

    println!("Số đầu tiên > 1000 chia hết cho 7 và 13 là: {ket_qua}");
    println!("Kiểm tra: {ket_qua} / 7 = {}, {ket_qua} / 13 = {}", ket_qua / 7, ket_qua / 13);
}
