pub fn add_two_numbers(left: u64, right: u64) -> u64 {
    left + right
}

pub fn mul_two_numbers(left: u64, right: u64) -> u64 {
    left * right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        let result = add_two_numbers(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn test_mul() {
        let result = mul_two_numbers(3, 4);
        assert_eq!(result, 12);
    }
}
