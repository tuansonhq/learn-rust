# Chương 4 — Ownership: ghi chú

## Vì sao Rust vô hiệu hóa `s1` sau `let s2 = s1;`?

Một `String` gồm 2 phần:

- **Trên stack:** con trỏ (ptr), độ dài (len), sức chứa (capacity).
- **Trên heap:** các byte thật của chuỗi (`"hello"`).

`let s2 = s1;` chỉ copy phần trên stack (ptr, len, capacity), **không** copy dữ liệu trên heap.
Sau dòng đó, `s1` và `s2` cùng trỏ vào **một** vùng nhớ heap.

Khi biến ra khỏi phạm vi (scope), Rust tự gọi `drop` để giải phóng vùng heap mà biến sở hữu.
Nếu cả `s1` lẫn `s2` đều còn hợp lệ thì cuối hàm vùng nhớ đó bị giải phóng **2 lần**
(lỗi *double free*), có thể làm hỏng bộ nhớ hoặc gây lỗ hổng bảo mật.

Vì vậy Rust coi phép gán này là **move**: quyền sở hữu chuyển từ `s1` sang `s2`, `s1` không
còn dùng được nữa. Mỗi giá trị luôn chỉ có **một chủ sở hữu**, nên chỉ có một lần `drop`.
Compiler kiểm tra việc này lúc build, không tốn chi phí lúc chạy.

## Khi nào không bị move?

- Kiểu có trait `Copy` (số nguyên, số thực, `bool`, `char`, tuple/mảng chỉ chứa kiểu `Copy`)
  nằm hoàn toàn trên stack, copy rất rẻ, nên `let b = a;` sao chép luôn và `a` vẫn dùng được.
- Muốn có bản sao thật của dữ liệu trên heap thì gọi `.clone()` một cách rõ ràng
  (tốn chi phí cấp phát và copy, nên Rust bắt bạn phải viết ra).

## Kết quả bài "đoán trước"

| Đoạn | Kết quả | Lý do |
|---|---|---|
| (a) `let b = a;` với `a: i32` | Chạy được | `i32` là `Copy` |
| (b) `let u = t;` với `t: (i32, f64)` | Chạy được | tuple toàn kiểu `Copy` thì cũng là `Copy` |
| (c) `let q = p;` với `p: (i32, String)` | **Lỗi E0382** | có `String` nên tuple không phải `Copy` → bị move |

---

# Phần B — Ownership khi truyền vào hàm

## Truyền `String` vào hàm = move

`takes_ownership(s);` move `s` vào tham số của hàm. Hết hàm, tham số bị `drop` và vùng nhớ
heap được giải phóng, nên sau dòng đó dùng lại `s` sẽ báo lỗi E0382. Kiểu `Copy` như `i32`
thì được sao chép vào hàm, biến gốc vẫn dùng tiếp được.

## Đoạn `greet(name); greet(name);`

Lỗi ở lần gọi **thứ hai**: lần đầu đã move `name` vào `n`, hết hàm `n` bị drop.

## Nhược điểm của 2 cách sửa

| Cách | Nhược điểm |
|---|---|
| 1. `greet(name.clone())` | Tốn chi phí: mỗi lần gọi lại cấp phát heap và copy cả chuỗi, trong khi `greet` chỉ cần đọc. Chuỗi lớn hoặc gọi nhiều lần thì chậm. |
| 2. `let name = greet(name)` (trả lại `String`) | Rườm rà: hàm nào cũng phải trả lại thứ nó nhận, người gọi phải gán lại mỗi lần. Hàm cần trả thêm kết quả thật thì phải trả tuple `(String, kết_quả)`, khó đọc. Nếu quên gán lại thì mất luôn giá trị. |

Điểm chung: cả hai cách đều **chuyển quyền sở hữu** trong khi `greet` chỉ cần **nhìn** chuỗi.

## Cách 3: mượn bằng reference `&String`

```rust
fn greet(n: &String) {
    println!("Xin chào {n}");
}

greet(&name);
greet(&name); // vẫn được: name chưa bao giờ bị move
```

`&name` tạo một reference: cho hàm mượn để đọc, quyền sở hữu vẫn ở `main`. Không copy dữ liệu
(nhanh như cách 2) và không cần trả lại (gọn như code bình thường). Ra khỏi hàm, `n` không
drop gì cả vì nó không sở hữu dữ liệu. Đây là nội dung phần tiếp theo: **References & Borrowing**.
