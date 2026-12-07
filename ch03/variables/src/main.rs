fn main() {
    let x = 5;

    let x = x + 1;          // x mới = 6, che đi x cũ

    {
        let x = x * 2;      // x trong khối { } = 12
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");   // ra khỏi { } thì quay về 6
}