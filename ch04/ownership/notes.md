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
