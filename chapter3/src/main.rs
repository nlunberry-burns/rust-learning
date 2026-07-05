fn main() {
    const MY_BIRTHDAY: u32 = 7102004;

    println!("my birthday is {MY_BIRTHDAY}");

    //Shadowing

    let x = 6;

    {
        let x = 42;
        println!("{x}");
    }



}
