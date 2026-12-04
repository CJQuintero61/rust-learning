/*
    practice slices and iterating over collections in Rust
*/

fn main() {
    // create a vector of integers
    let mut nums: Vec<i32> = vec![];
    println!("init vector: {:?}", nums);

    for i in 0..10 {
        nums.push(i * 10);
    }

    println!("vector after pushing: {:?}", nums);

    // get 30 - 60
    let slice: &[i32] = &nums[3..7]; // excludes last index
    println!("slice of vector: {:?}", slice);

    // find the first word in a string
    let s: String = String::from("hello world");
    let hello: &str = first_word(&s);
    println!("First word: {}", hello);
}

fn first_word(s: &str) -> &str {
    /*
        finds the first word in a string slice and returns
        the slice

        Args:
            s: &str - a string slice to search for the first word
        
        Returns:
            &str - a string slice containing the first word
    */

    let bytes: &[u8] = s.as_bytes();

    // loop over the bytes and find the first space character
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            // return the slice from the start to the index of the space
            return &s[..i];
        }
    }

    // if no space is found, return the whole string slice
    &s[..]
}
