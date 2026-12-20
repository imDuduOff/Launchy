use launchy::storage::json::{parse, JsonValue};

#[test]
fn round_trip_nested_json() {
    let value = JsonValue::object(vec![
        ("name".to_string(), "Launchy".into()),
        ("enabled".to_string(), true.into()),
        ("count".to_string(), 3_u64.into()),
        (
            "items".to_string(),
            JsonValue::Array(vec![JsonValue::from("one"), JsonValue::Null]),
        ),
    ]);
    let encoded = value.stringify();
    let decoded = parse(&encoded).unwrap();
    assert_eq!(decoded, value);
}

#[test]
fn parses_unicode_escapes() {
    let value = parse(r#"{"message":"Launchy \u263a"}"#).unwrap();
    assert_eq!(
        value.get("message").and_then(JsonValue::as_str),
        Some("Launchy ☺")
    );
}

#[test]
fn rejects_trailing_data() {
    assert!(parse("{} trailing").is_err());
}

#[test]
fn rejects_invalid_numbers() {
    assert!(parse("1.").is_err());
    assert!(parse("1e").is_err());
}
