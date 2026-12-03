pub fn verify_user_cpf(cpf: &str) -> bool {
    let cpf = cpf.replace(".", "").replace("-", "");
    if cpf.len() != 11 {
        return false;
    }
    let mut sum = 0;
    for i in 0..9 {
        sum += cpf.chars().nth(i).unwrap().to_digit(10).unwrap() * (10 - i as u32);
    }
    let mut check_digit = 11 - (sum % 11);
    if check_digit >= 10 {
        check_digit = 0;
    }
    if check_digit != cpf.chars().nth(9).unwrap().to_digit(10).unwrap() {
        return false;
    }
    sum = 0;
    for i in 0..10 {
        sum += cpf.chars().nth(i).unwrap().to_digit(10).unwrap() * (11 - i as u32);
    }
    check_digit = 11 - (sum % 11);
    if check_digit >= 10 {
        check_digit = 0;
    }
    if check_digit != cpf.chars().nth(10).unwrap().to_digit(10).unwrap() {
        return false;
    }
    true
}