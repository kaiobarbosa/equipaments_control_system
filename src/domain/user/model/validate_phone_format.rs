use regex::Regex;

pub fn phone_validation(telefone: &str) -> bool {

    // Remove espaços das extremidades
    let telefone = telefone.trim();

    // Expressão regular para telefone brasileiro
    let padrao = Regex::new(
        r"^(?:\+55\s?)?(?:\(?[1-9][0-9]\)?\s?)?(?:9[0-9]{4}|[2-5][0-9]{3})-?[0-9]{4}$"
    ).unwrap();

    padrao.is_match(telefone)
}
