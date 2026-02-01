fn main() {
    let mut counter = 0;

    let result = loop {
        counter += 1;
        println!("这是第 {counter} 次循环");

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {result}");
}
