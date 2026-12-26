#[cfg(test)]
mod tests;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub struct ProfileId(String);

#[derive(Debug, PartialEq, Eq)]
pub enum ProfileIdError {
    Empty,
    TooLong,
    InvalidStart,
    InvalidCharacter,
    Reserved,
}

impl ProfileId {
    pub fn parse(raw: &str) -> Result<Self, ProfileIdError> {
        if raw.is_empty() {
            return Err(ProfileIdError::Empty);
        }

        if raw.len() > 32 {
            return Err(ProfileIdError::TooLong);
        }

        if !raw.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
            return Err(ProfileIdError::InvalidStart);
        }

        for c in raw.chars().skip(1) {
            if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' {
                continue;
            }

            return Err(ProfileIdError::InvalidCharacter);
        }

        if is_reserved(raw) {
            return Err(ProfileIdError::Reserved);
        }

        Ok(Self(raw.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Display for ProfileId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Display for ProfileIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "Идентификатор профиля не может быть пустым"),
            Self::TooLong => write!(f, "Идентификатор превышает максимальную длину"),
            Self::InvalidStart => write!(
                f,
                "Идентификатор должен начинаться со строчной латинской буквы"
            ),
            Self::InvalidCharacter => write!(f, "Идентификатор содержит недопустимый символ"),
            Self::Reserved => write!(f, "Идентификатор использует зарезервированное имя"),
        }
    }
}

fn is_reserved(raw: &str) -> bool {
    matches!(raw, "con" | "prn" | "aux" | "nul")
        || matches!(
            raw.as_bytes(),
            [b'c', b'o', b'm', b'1'..=b'9'] | [b'l', b'p', b't', b'1'..=b'9']
        )
}
