mod backend;
mod frontend;

fn main() {
    let program = frontend::parse_program(
        "
        fn add(a: i32, b: i32) -> i32 {
            return a + b;
        }

        fn main() {
            let x: i32 = 5;
            let y: i32 = add(x, 1);
            output(x);
        }

        fn output(num: i32) {
            __URCL__(\"LLOD R1 SP 0\nOUT %NUMB R1\");
        }
        ",
    )
    .unwrap();

    let compiled = backend::compile_program(program).unwrap();

    println!("{}", compiled);
}
