use super::{ProfileId, ProfileIdError};

#[test]
fn profile_preserves_name() {
    for raw in [
        "dima",
        "a",
        "home-2",
        "user123",
        "a2-",
        "console",
        "com10",
        "lpt0",
        "auxiliary",
    ] {
        let id = ProfileId::parse(raw).expect("значение dima должно проходить парсинг");
        assert_eq!(id.as_str(), raw);
    }
}

#[test]
fn profile_outlives_input() {
    let id = {
        let s = String::from("dima");
        ProfileId::parse(&s).expect("значение dima должно проходить парсинг")
    };

    assert_eq!(id.as_str(), "dima")
}

#[test]
fn profile_accepts_max_length() {
    let raw = "a".repeat(32);
    let id = ProfileId::parse(&raw).expect("Идентификатор должен поддерживать длину в 32B");
    assert_eq!(id.as_str(), raw);
}

#[test]
fn profile_rejects_empty() {
    let raw = "";
    let id = ProfileId::parse(raw);
    assert_eq!(id, Err(ProfileIdError::Empty));
}

#[test]
fn profile_rejects_too_long() {
    let raw = "a".repeat(33);
    let id = ProfileId::parse(&raw);
    assert_eq!(id, Err(ProfileIdError::TooLong));
}

#[test]
fn profile_rejects_invalid_start() {
    for name in [
        "2user",
        "7user",
        "0user",
        "9user",
        "Dima",
        "дима",
        "-home",
        "../partner",
        " user",
    ] {
        let id = ProfileId::parse(name);
        assert_eq!(
            id,
            Err(ProfileIdError::InvalidStart),
            "Ошибка при проверке {name} недопустимый первый символ"
        );
    }
}

#[test]
fn profile_rejects_invalid_characters() {
    for name in [
        "a/b", "a\\b", "a b", "a.1", "a_B", "aB", "aд", "ab/", "home-2!", "user123@", "abc def",
    ] {
        let id = ProfileId::parse(name);
        assert_eq!(
            id,
            Err(ProfileIdError::InvalidCharacter),
            "Ошибка при проверке {name}: недопустимый символ"
        );
    }
}

#[test]
fn profile_rejects_reserved_names() {
    for name in ["con", "prn", "aux", "nul", "com1", "com9", "lpt1", "lpt9"] {
        let id = ProfileId::parse(name);
        assert_eq!(
            id,
            Err(ProfileIdError::Reserved),
            "Ошибка при проверке {name}: недопустимый идентификатор"
        );
    }
}

#[test]
fn profile_displays_name() {
    let id = ProfileId::parse("dima").expect("значение dima должно проходить парсинг");
    assert_eq!(format!("{id}"), "dima")
}

#[test]
fn profile_error_displays_empty() {
    let error = ProfileIdError::Empty;
    assert_eq!(
        error.to_string(),
        "Идентификатор профиля не может быть пустым"
    )
}
