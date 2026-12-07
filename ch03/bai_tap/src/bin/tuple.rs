// Bài 3: Tuple và destructuring
fn main() {
    let nguoi = ("Sơn", 30, 1.75);

    // Destructure: tách tuple ra 3 biến
    let (ten, tuoi, chieu_cao) = nguoi;

    println!("Tên: {ten}, Tuổi: {tuoi}, Chiều cao: {chieu_cao}m");

    // Cách khác: truy cập theo chỉ số
    println!("nguoi.0 = {}, nguoi.1 = {}, nguoi.2 = {}", nguoi.0, nguoi.1, nguoi.2);
}
