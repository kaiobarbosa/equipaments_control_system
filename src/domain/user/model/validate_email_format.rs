use regex::Regex;

pub fn email_validation(email: &str) -> bool {
    let padrao = Regex::new(
        r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]*[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]*[a-zA-Z0-9])?)+$"
    ).unwrap();

    let email = email.trim();

    if email.len() > 254 {
        return false;
    }

    if !padrao.is_match(email) {
        return false;
    }

    let partes: Vec<&str> = email.split('@').collect();

    if partes[0].len() > 64 {
        return false;
    }

    true
}