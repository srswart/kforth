// Shared with generated Rust. Two i32 factors fit in i64 and cannot produce
// i64::MIN. Narrow only the final results, including i32::MIN divided by -1.
pub fn divide(a: i32, factor: i32, divisor: i32) -> Result<(i32, i32), &'static str> {
    if divisor == 0 {
        return Err("division by zero");
    }
    let dividend = i64::from(a) * i64::from(factor);
    let divisor = i64::from(divisor);
    Ok(((dividend % divisor) as i32, (dividend / divisor) as i32))
}
