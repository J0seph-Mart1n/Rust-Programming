fn main() {
    stack_fn();

    heap_fn();

    update_string_fn();    
}

fn stack_fn(){
    let x = 0;
    let y = 5;
    let z = x + y;
    
    println!("X, Y and Z are stacked; z={}", z);   
}

fn heap_fn(){
    let a = String::from("Hello");
    let b = String::from("World");
    let c = format!("{} {}", a, b);

    println!("{}", c);
}

fn update_string_fn(){

    let mut a = String::from("Hello");
    println!("Length:{}, Capacity:{}, Position:{:p}", a.len(), a.capacity(), a.as_ptr());
    a.push_str(" World");
    println!("Length:{}, Capacity:{}, Position:{:p}", a.len(), a.capacity(), a.as_ptr());

    println!("{}", a);
}

