use regex::Regex;
use serde_json::Value;

pub use serde::{Deserialize, Serialize};
pub use serde_json::Value as JsonValue;

pub type ValidationValue = JsonValue;
pub type JsonMap = serde_json::Map<String, JsonValue>;

pub trait Validate {
    fn validate(&self) -> Result<(), Vec<FieldValidationError>>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldValidationError {
    pub property: String,
    pub constraint: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ValidationDecorator {
    pub name: String,
    pub constraints: Vec<JsonValue>,
}

impl ValidationDecorator {
    pub fn named(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            constraints: Vec::new(),
        }
    }
}

pub fn validate_named(name: &str, value: &ValidationValue) -> bool {
    validate_rule(name, value, &[])
}

pub fn validate_rule(name: &str, value: &ValidationValue, constraints: &[ValidationValue]) -> bool {
    let rule = canonical_rule_name(name);
    match rule.as_str() {
        "isDefined" => !value.is_null(),
        "isEmpty" => is_empty(value),
        "isNotEmpty" => !is_empty(value),
        "isOptional" => true,
        "isString" => value.is_string(),
        "isBoolean" => value.is_boolean(),
        "isArray" => value.is_array(),
        "isObject" => value.as_object().is_some(),
        "isInt" => value.as_i64().is_some() || value.as_u64().is_some(),
        "isNumber" => value.as_f64().is_some(),
        "isPositive" => value.as_f64().is_some_and(|v| v > 0.0),
        "isNegative" => value.as_f64().is_some_and(|v| v < 0.0),
        "isEmail" => regex_match(value, r"(?i)^[^@\s]+@[^@\s]+\.[^@\s]+$"),
        "isUrl" | "isURL" => value.as_str().is_some_and(|s| url::Url::parse(s).is_ok()),
        "isUUID" => value
            .as_str()
            .is_some_and(|s| uuid::Uuid::parse_str(s).is_ok()),
        "isJSON" => value
            .as_str()
            .is_some_and(|s| serde_json::from_str::<Value>(s).is_ok()),
        "isLowercase" => value
            .as_str()
            .is_some_and(|s| s.chars().any(char::is_alphabetic) && s == s.to_lowercase()),
        "isUppercase" => value
            .as_str()
            .is_some_and(|s| s.chars().any(char::is_alphabetic) && s == s.to_uppercase()),
        "isAlpha" => value
            .as_str()
            .is_some_and(|s| !s.is_empty() && s.chars().all(char::is_alphabetic)),
        "isAlphanumeric" => value
            .as_str()
            .is_some_and(|s| !s.is_empty() && s.chars().all(char::is_alphanumeric)),
        "isAscii" => value.as_str().is_some_and(str::is_ascii),
        "isHexadecimal" => value
            .as_str()
            .is_some_and(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_hexdigit())),
        "isHexColor" => regex_match(value, r"^#?([0-9a-fA-F]{3}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$"),
        "isMongoId" => regex_match(value, r"^[0-9a-fA-F]{24}$"),
        "isJWT" => regex_match(value, r"^[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+$"),
        "isPort" => value.as_str().is_some_and(|s| s.parse::<u16>().is_ok()),
        "isBooleanString" => value
            .as_str()
            .is_some_and(|s| matches!(s, "true" | "false" | "1" | "0")),
        "isNumberString" => value.as_str().is_some_and(|s| s.parse::<f64>().is_ok()),
        "isDate" | "isDateString" | "isISO8601" => value.as_str().is_some_and(|s| {
            chrono::DateTime::parse_from_rfc3339(s).is_ok()
                || chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
        }),
        "isRFC3339" => value
            .as_str()
            .is_some_and(|s| chrono::DateTime::parse_from_rfc3339(s).is_ok()),
        "isBase64" => regex_match(value, r"^[A-Za-z0-9+/]*={0,2}$"),
        "isBase32" => regex_match(value, r"^[A-Z2-7]+=*$"),
        "isBase58" => regex_match(value, r"^[1-9A-HJ-NP-Za-km-z]+$"),
        "isBtcAddress" => regex_match(value, r"^(bc1|[13])[a-zA-HJ-NP-Z0-9]{25,90}$"),
        "isEthereumAddress" => regex_match(value, r"^0x[0-9a-fA-F]{40}$"),
        "isIP" => value
            .as_str()
            .is_some_and(|s| s.parse::<std::net::IpAddr>().is_ok()),
        "isFQDN" => regex_match(
            value,
            r"(?i)^([a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,}$",
        ),
        "isMimeType" => regex_match(value, r"^[\w.+-]+/[\w.+-]+$"),
        "isSemVer" => regex_match(value, r"^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$"),
        "isMilitaryTime" => regex_match(value, r"^([01]\d|2[0-3]):[0-5]\d$"),
        "isISO31661Alpha2" => regex_match(value, r"^[A-Z]{2}$"),
        "isISO31661Alpha3" => regex_match(value, r"^[A-Z]{3}$"),
        "isISO4217CurrencyCode" => regex_match(value, r"^[A-Z]{3}$"),
        "isCreditCard" => value.as_str().is_some_and(luhn),
        "minLength" => string_len(value).is_some_and(|len| {
            constraints
                .first()
                .and_then(ValidationValue::as_u64)
                .is_some_and(|min| len >= min as usize)
        }),
        "maxLength" => string_len(value).is_some_and(|len| {
            constraints
                .first()
                .and_then(ValidationValue::as_u64)
                .is_some_and(|max| len <= max as usize)
        }),
        "length" => string_len(value).is_some_and(|len| {
            let min = constraints.first().and_then(ValidationValue::as_u64);
            let max = constraints.get(1).and_then(ValidationValue::as_u64);
            match (min, max) {
                (Some(min), Some(max)) => len >= min as usize && len <= max as usize,
                (Some(exact), None) => len == exact as usize,
                _ => false,
            }
        }),
        _ => default_validate(value),
    }
}

pub fn is_optional_value(value: &ValidationValue) -> bool {
    value.is_null()
}

fn canonical_rule_name(name: &str) -> String {
    if let Some(rest) = name.strip_prefix("Is") {
        if rest == "URL" || rest == "Url" {
            return "isURL".to_string();
        }
        if rest == "UUID" {
            return "isUUID".to_string();
        }
        if rest == "JSON" {
            return "isJSON".to_string();
        }
        if rest == "IP" {
            return "isIP".to_string();
        }
        if rest == "JWT" {
            return "isJWT".to_string();
        }
        return format!("is{rest}");
    }
    if matches!(name, "MinLength" | "MaxLength" | "Length") {
        let mut chars = name.chars();
        if let Some(first) = chars.next() {
            return first.to_lowercase().chain(chars).collect();
        }
    }
    name.to_string()
}

fn is_empty(value: &ValidationValue) -> bool {
    match value {
        Value::Null => true,
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
        _ => false,
    }
}

fn string_len(value: &ValidationValue) -> Option<usize> {
    value.as_str().map(|value| value.chars().count())
}

fn regex_match(value: &ValidationValue, pattern: &str) -> bool {
    value
        .as_str()
        .is_some_and(|s| Regex::new(pattern).is_ok_and(|re| re.is_match(s)))
}

fn luhn(value: &str) -> bool {
    let digits: Vec<u32> = value.chars().filter_map(|c| c.to_digit(10)).collect();
    if digits.len() < 12 {
        return false;
    }
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, d)| {
            if i % 2 == 1 {
                let doubled = d * 2;
                if doubled > 9 { doubled - 9 } else { doubled }
            } else {
                *d
            }
        })
        .sum();
    sum % 10 == 0
}

fn default_validate(value: &ValidationValue) -> bool {
    match value {
        Value::String(s) => !s.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        Value::Null => false,
        _ => true,
    }
}
