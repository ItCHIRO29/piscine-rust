pub fn fibonacci(n: u32) -> u32 {
    // let mut nb = n + 1;
    if n <= 1 {
        return n
    }
    fibonacci(n-1) + fibonacci(n-2)
}