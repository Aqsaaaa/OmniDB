use serde_json::Value;

pub const MASK_PLACEHOLDER: &str = "••••••••";

const PII_PATTERNS: &[&str] = &[
    "email",
    "phone",
    "telp",
    "hp",
    "mobile",
    "nik",
    "ktp",
    "ssn",
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "credit_card",
    "card_number",
    "cvv",
    "address",
    "alamat",
];

/// Returns true if a column or field name likely holds sensitive PII data.
pub fn is_pii_column(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    PII_PATTERNS.iter().any(|pattern| lower.contains(pattern))
}

/// Returns the 0-based indexes of columns flagged as PII.
pub fn detect_pii_columns(columns: &[String]) -> Vec<usize> {
    columns
        .iter()
        .enumerate()
        .filter_map(|(idx, col)| is_pii_column(col).then_some(idx))
        .collect()
}

/// Formats a cell value as a masked placeholder when non-null.
pub fn mask_value(val: &Value) -> String {
    if val.is_null() {
        "NULL".to_string()
    } else {
        MASK_PLACEHOLDER.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn detects_common_pii_column_names() {
        assert!(is_pii_column("email"));
        assert!(is_pii_column("user_EMAIL"));
        assert!(is_pii_column("phone_number"));
        assert!(is_pii_column("no_hp"));
        assert!(is_pii_column("nik_ktp"));
        assert!(is_pii_column("password_hash"));
        assert!(is_pii_column("access_token"));
        assert!(is_pii_column("alamat_rumah"));
        assert!(!is_pii_column("id"));
        assert!(!is_pii_column("created_at"));
        assert!(!is_pii_column("username"));
    }

    #[test]
    fn detects_pii_indexes_and_masks_values() {
        let cols = vec![
            "id".to_string(),
            "full_name".to_string(),
            "email".to_string(),
            "nik".to_string(),
        ];
        assert_eq!(detect_pii_columns(&cols), vec![2, 3]);
        assert_eq!(mask_value(&json!("a@b.com")), MASK_PLACEHOLDER);
        assert_eq!(mask_value(&Value::Null), "NULL");
    }
}

