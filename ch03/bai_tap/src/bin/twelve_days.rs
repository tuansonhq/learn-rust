// Bài cuối chương 3 — The Twelve Days of Christmas (bài hát dân gian)
// Chạy: cargo run --bin twelve_days

fn main() {
    let days = [
        "first", "second", "third", "fourth", "fifth", "sixth",
        "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth",
    ];

    let gifts = [
        "a partridge in a pear tree", // quà ngày 1: viết thường, vì từ ngày 2 sẽ in "And a partridge..."
        "Two turtle doves",
        "Three French hens",
        "Four calling birds",
        "Five gold rings",
        "Six geese a-laying",
        "Seven swans a-swimming",
        "Eight maids a-milking",
        "Nine ladies dancing",
        "Ten lords a-leaping",
        "Eleven pipers piping",
        "Twelve drummers drumming",
    ];

    // Vòng ngoài: từng ngày
    for day in 0..12 {
        println!("On the {} day of Christmas, my true love sent to me:", days[day]);

        // Vòng trong: quà từ ngày hiện tại lùi về ngày đầu
        for gift in (0..=day).rev() {
            if gift > 0 {
                println!("{},", gifts[gift]);
            } else if day == 0 {
                println!("A partridge in a pear tree."); // ngày 1 chỉ có 1 món
            } else {
                println!("And {}.", gifts[0]);
            }
        }

        println!();
    }
}
