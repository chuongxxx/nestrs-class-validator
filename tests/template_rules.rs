use class_validator::{Validate, ValidationDecorator, validate_rule};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Case {
    rule: String,
    value: Value,
    constraints: Vec<Value>,
    accepted: bool,
}

#[test]
fn dto_rules_match_npm_class_validator_reference() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("fixtures/class-validator-0.14.2.json")).unwrap();
    assert!(cases.len() >= 170);
    for case in cases {
        assert_eq!(
            validate_rule(&case.rule, &case.value, &case.constraints),
            case.accepted,
            "rule {}, values: {}, constraints: {:?}",
            case.rule,
            case.value,
            case.constraints
        );
    }
}

#[derive(Serialize, Validate)]
struct FilterDto {
    #[validate(IsOptional, IsIn(["vi", "en"]))]
    locale: Option<String>,
    #[validate(Min(1), Max(100))]
    limit: u16,
    #[validate(ArrayUnique, Each("IsUUID", "4"))]
    ids: Vec<String>,
    #[validate(Matches("^[a-z0-9-]+$"))]
    slug: String,
}

#[test]
fn rust_derive_enforces_constraints_without_a_sibling_checkout() {
    let id = "550e8400-e29b-41d4-a716-446655440000".to_owned();
    let dto = FilterDto {
        locale: None,
        limit: 2,
        ids: vec![id.clone()],
        slug: "nest-rs".into(),
    };
    assert!(dto.validate().is_ok());
    let dto = FilterDto {
        locale: Some("fr".into()),
        limit: 0,
        ids: vec![
            id.clone(),
            id,
            "00000000-0000-0000-0000-000000000000".into(),
        ],
        slug: "bad slug".into(),
    };
    let errors = dto.validate().unwrap_err();
    assert_eq!(
        errors
            .iter()
            .map(|e| e.constraint.as_str())
            .collect::<Vec<_>>(),
        ["IsIn", "Min", "ArrayUnique", "Each", "Matches"]
    );
}

#[test]
fn runtime_rules_require_well_formed_constraints() {
    assert!(ValidationDecorator::with_constraints("Min", vec![json!(2)]).validates(&json!(2)));
    assert!(!ValidationDecorator::named("Min").validates(&json!(2)));
    assert!(!validate_rule("Matches", &json!("a"), &[json!("(")]));
    assert!(!validate_rule("Each", &json!([1]), &[json!("Each")]));
}
