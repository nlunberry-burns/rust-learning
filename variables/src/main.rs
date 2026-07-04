
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;


fn main() {
    let x = 5;

    let x = x + 1;
    {
        let x = x * 2;
        println!("The value of x: {x}")
    }
    println!("The value of x is: {x}");
    println!("{THREE_HOURS_IN_SECONDS}");
    println!("The value of x is: {x}");



    let f: bool = true;
    if (f) {
        println!("The value of f is: {f}");
    }
    for i in 0..9{
        for j in 0..9 {
            for k in 0..99999 {
                println!("The value of i is: {i}");
                println!("The value of j is: {j}");
                println!("The value of k is: {k}");
            }
        }
    }

}

pub unsafe extern "C" fn dangerous() {
    println!("This is a dangerous function");
}

