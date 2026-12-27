fn main() {
    let s1 = String::from("Hello");
    let s2 = s1;

    // println!("{}, world", s1); // This will throw a borrow of moved value error because the value owner of s1 got moved to s2
    // so now s1 is no longer accessible

    
}
