fn main(){
    let s1 = String::from("Hello");
    takes_ownership(s1);

    // println!("{}", s1); // This will throw a borrow of moved value error because the value ownership of s1 got moved to takes_ownership function variable
    // So now s1 and the Hello value is no longer accessible

    // There are two ways to fix it
    // One is by return the value in the function
    let s2 = String::from("Hello");
    let s3 = takes_ownership_and_return(s2);
    println!("Takes ownership and returns {}", s3);

    let s4 = String::from("Hello");
    takes_ownership(s4.clone());
    println!("Clones s4 and prints the original s4 {}", s4);
}

fn takes_ownership(some_string: String){
    println!("Takes ownership and prints the passed string {}", some_string);
}

fn takes_ownership_and_return(some_string: String) -> String{
    println!("Takes ownership and prints the passed string and returns {}", some_string);
    return some_string;
}