use super::user_error::UserError;
use super::validate_email_format::email_validation;
use super::validate_phone_format::phone_validation;
use super::validate_user_cpf::cpf_validation;

#[derive(Debug, Clone, PartialEq)]
pub enum Role {
    Admin,
    Holder,
    Military,
}

pub struct NewUser {
    pub name: String,
    pub warname: String,
    pub rank: String,
    pub cpf: String,
    pub om: String,
    pub section: String,
    pub phone: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Clone)]
pub struct User {

    name: String,
    warname: String,
    rank: String,
    cpf: String,
    om: String,
    section: String,
    phone: Option<String>,
    email: Option<String>,
    password_hash: Option<String>,
    role: Role,
}

impl User {
    pub fn new(input: NewUser) -> Result<User, UserError> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(UserError::EmptyName);
        }

        // Guarda só os dígitos do CPF (a formatação é papel da apresentação)
        let cpf = normalize_cpf(&input.cpf)?;
        if !cpf_validation(&cpf) {
            return Err(UserError::InvalidCpf);
        }

        // E-mail e telefone são opcionais: só validam se vierem preenchidos
        let email = clean(input.email).map(|e| e.to_lowercase());
        if let Some(email) = &email {
            if !email_validation(email) {
                return Err(UserError::InvalidEmail);
            }
        }

        let phone = clean(input.phone);
        if let Some(phone) = &phone {
            if !phone_validation(phone) {
                return Err(UserError::InvalidPhone);
            }
        }

        Ok(User {
            name,
            warname: input.warname.trim().to_string(),
            rank: input.rank.trim().to_string(),
            cpf,
            om: input.om.trim().to_string(),
            section: input.section.trim().to_string(),
            phone,
            email,
            password_hash: None,
            role: Role::Military,
        })
    }

    pub fn name(&self) -> &str { &self.name }
    pub fn warname(&self) -> &str { &self.warname }
    pub fn rank(&self) -> &str { &self.rank }
    pub fn cpf(&self) -> &str { &self.cpf }
    pub fn om(&self) -> &str { &self.om }
    pub fn section(&self) -> &str { &self.section }
    pub fn phone(&self) -> Option<&str> { self.phone.as_deref() }
    pub fn email(&self) -> Option<&str> { self.email.as_deref() }
    pub fn password_hash(&self) -> Option<&str> { self.password_hash.as_deref() }
    pub fn role(&self) -> &Role { &self.role }
}

/// Texto vazio ou só com espaços vira None.
fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Aceita só dígitos, '.' e '-'. Devolve apenas os dígitos.
/// Isso evita que letras cheguem ao cpf_validation e causem panic.
fn normalize_cpf(raw: &str) -> Result<String, UserError> {
    let raw = raw.trim();
    if !raw.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') {
        return Err(UserError::InvalidCpf);
    }
    Ok(raw.chars().filter(|c| c.is_ascii_digit()).collect())
}