mod frontend;

fn main() {
    let program = frontend::parse_program(
        "
        fn add(a: i32, b: i32) -> i32 {
            return a + b;
        }

        fn main() {
            let a: i32 = 1;
            let b: i32 = 1;
            let c: i32 = add(a, b);
            output(c);
        }
        ",
    );

    println!("{:#?}", program.unwrap());
}
