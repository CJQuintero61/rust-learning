/*
    factorial

    computes a factorial of a value using recursion
*/
fn main() {
    let n = 10;
    let result = fact(n);

    println!("The result is {}", result);
}

fn fact(n: u64) -> u64 {
    /*
        computes a factorial of a value using recursion

        Args:
            n (u64) - the current base value
        
        Returns:
            u64 - the current base times the recursive
                call of n - 1, or 1 if the base case is reached
    */

    // base case
    if n <= 1 {
        return 1;
    }

    // return
    n * fact(n - 1)
}