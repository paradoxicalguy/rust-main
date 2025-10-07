fn main() {
    stack_fn();
    heap_fn();
    update_string();
}

fn stack_fn() {
    let a = 69;
    let b = 420; 
    let c = a + b;
    println!("stack fn: sum of {} and {} is {}", a, b, c);
}

fn heap_fn() {
    let s1: String = String::from("hellu");
    let s2: String = String::from("world");
    let combined = format!("{} {}", s1, s2);
    println!("heap fn: combined string is: '{}'", combined);
}

fn update_string() {
    let mut s= String::from("initial string");
    println!("before update:{}", s);

    s.push_str("   adding some after the initial string");
    println!("after update: {}", s);
}

