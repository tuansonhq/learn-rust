// Chương 3.3: Hàm (functions)
// Chạy: cargo run --bin ham

fn main() {
    // --- Mục 1: Định nghĩa và gọi hàm ---
    println!("Hello, world!");
    another_function();

    // --- Mục 2: Tham số ---
    print_value(5);
    print_labeled_measurement(5, 'h');

    // --- Mục 3: Câu lệnh (statement) và biểu thức (expression) ---
    let y = {
        let x = 3;
        x + 1 // không có ; -> đây là biểu thức, giá trị của khối là 4
    };
    println!("The value of y is: {y}");

    // --- Mục 4: Hàm trả về giá trị ---
    let x = five();
    println!("five() = {x}");

    let x = plus_one(5);
    println!("plus_one(5) = {x}");

    // --- Bài tập ---
    println!("area(3, 4) = {}", area(3, 4));

    println!("is_even(4) = {}", is_even(4));
    println!("is_even(7) = {}", is_even(7));
    println!("is_even(-2) = {}", is_even(-2));

    for c in [0.0, 37.0, 100.0, -40.0] {
        println!("{c}°C = {}°F", c_to_f(c));
    }
}

fn another_function() {
    println!("Another function.");
}

fn print_value(x: i32) {
    println!("The value of x is: {x}");
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn five() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1
}

// Diện tích hình chữ nhật, không dùng return: dòng cuối không có ; là giá trị trả về
fn area(width: u32, height: u32) -> u32 {
    width * height
}

fn is_even(n: i32) -> bool {
    n % 2 == 0
}

// Đổi độ C sang độ F (dùng lại ở bài tập cuối chương 3)
fn c_to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}
