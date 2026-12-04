fn tinh_tien(gia: f64, so_luong: u32) -> f64 {
    gia * so_luong as f64
}

fn main() {
    let don_gia = vec![50.0, 100.0, 200.0];
    let mut tong = 0.0;

    // Mỗi loại mua 2 cái, cộng dồn vào tổng
    for gia in &don_gia {
        tong += tinh_tien(*gia, 2);
    }

    // Voucher: >= 500 giảm 10%, >= 200 giảm 5%, còn lại không giảm
    let giam = if tong >= 500.0 {
        tong * 0.10
    } else if tong >= 200.0 {
        tong * 0.05
    } else {
        0.0
    };

    println!("Tổng: {}, Giảm: {}, Thanh toán: {}", tong, giam, tong - giam);
}
