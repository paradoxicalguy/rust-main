#![allow(unused)]

fn main() {
    // variables == immutable by default
    // use mut keyword to make it mutable
    
    let mut x = 1;
    x += 1;

    // type inference == compiler infers the type of the variable, generally i32 when not specified
    let y= 2; 
    let z: i8 = 2; 

    // shadowing == can redeclare the variable having different values and different types
    let x: i32 = 1;
    let x: i32 = 1;
    let x: bool = true;

    // placeholder _, when you dont know the value
    let x: _ =1234;

    //constants == when value is not gonna change, you can declare them const, can also be written outside the main function
    const NUM: u32 = 1;

    //println!
    println! ("x is {}" ,x);

    //InLine
    println! ("x is {x}");

    // positional arguments
    let z = x + x;
    println! ("{x} + {x} = {z}", );
    // println! ("{0} + {0} = {1}", x, x + x);
    
    //debug
    println!("DEBUG: x {:?}", x);
    println!("DEBUG: x {:#?}", x);
    
}