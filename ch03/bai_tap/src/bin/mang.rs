// Bài 4: Truy cập mảng ngoài phạm vi
use std::io;

fn main() {
    let a = [1, 2, 3];

    println!("Nhập chỉ số mảng (0..2):");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = a[index]; // nhập 10 -> panic: index out of bounds

    println!("Phần tử tại chỉ số {index} là: {element}");
}
