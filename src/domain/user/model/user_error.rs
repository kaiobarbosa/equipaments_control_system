#[derive(Debug, PartialEq)]
pub enum UserError {
    EmptyName,
    InvalidCpf,
    InvalidEmail,
    InvalidPhone,
}