use class_validator::Validate;
use class_validator::decorator::string::{
    is_email::isEmail, is_hex_color::isHexColor, is_json::isJSON, is_url::isURL, is_uuid::isUUID,
};
use class_validator::decorator::typechecker::{
    is_array::isArray, is_boolean::isBoolean, is_int::isInt, is_string::isString,
};
use serde::Serialize;
use serde_json::json;

#[test]
fn validates_common_string_predicates() {
    assert!(isEmail(&json!("user@example.com")));
    assert!(!isEmail(&json!("not-email")));
    assert!(isURL(&json!("https://nestjs.com")));
    assert!(isUUID(&json!("550e8400-e29b-41d4-a716-446655440000")));
    assert!(isJSON(&json!("{\"ok\":true}")));
    assert!(isHexColor(&json!("#ff00aa")));
}

#[test]
fn validates_common_typechecker_predicates() {
    assert!(isString(&json!("value")));
    assert!(isBoolean(&json!(true)));
    assert!(isArray(&json!([1, 2, 3])));
    assert!(isInt(&json!(42)));
    assert!(!isInt(&json!(42.5)));
}

#[derive(Debug, Serialize, Validate)]
struct CreateUserDto {
    #[validate(IsEmail, IsString, IsNotEmpty, MaxLength(64))]
    email: String,
    #[validate(IsUUID)]
    id: String,
    #[validate(IsOptional, IsString)]
    nickname: Option<String>,
    #[validate(MinLength(8), MaxLength(50))]
    password: String,
}

#[test]
fn derive_validate_attaches_rules_to_fields() {
    let ok = CreateUserDto {
        email: "user@example.com".to_string(),
        id: "550e8400-e29b-41d4-a716-446655440000".to_string(),
        nickname: None,
        password: "Password@123".to_string(),
    };
    assert!(ok.validate().is_ok());

    let invalid = CreateUserDto {
        email: "not-email".to_string(),
        id: "not-a-uuid".to_string(),
        nickname: Some("Ada".to_string()),
        password: "short".to_string(),
    };
    let errors = invalid.validate().unwrap_err();
    assert_eq!(errors.len(), 3);
    assert_eq!(errors[0].property, "email");
    assert_eq!(errors[0].constraint, "IsEmail");
    assert_eq!(errors[1].property, "id");
    assert_eq!(errors[1].constraint, "IsUUID");
    assert_eq!(errors[2].property, "password");
    assert_eq!(errors[2].constraint, "MinLength");
}
