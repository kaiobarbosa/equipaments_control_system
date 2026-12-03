use serde::Deserialize;
use crate::domain::user::model::user::NewUser;

#[derive(Deserialize)]
pub struct CreateUserDto {
    name: String,
    warname: String,
    rank: String,
    cpf: String,
    om: String,
    section: String,
    phone: Option<String>,
    email: Option<String>,
}

impl From<CreateUserDto> for NewUser {
    fn from(dto: CreateUserDto) -> Self {
        NewUser {
            name: dto.name,
            warname: dto.warname,
            rank: dto.rank,
            cpf: dto.cpf,
            om: dto.om,
            section: dto.section,
            phone: dto.phone,
            email: dto.email,
        }
    }
}