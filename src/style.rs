pub fn parse_color(input: Option<&str>) -> Result<Option<[u8; 4]>, String> {
    let Some(raw) = input else {
        return Ok(None);
    };

    let parsed = csscolorparser::parse(raw).map_err(|_| format!("Invalid color value: {raw}"))?;
    Ok(Some(parsed.to_rgba8()))
}

#[cfg(test)]
mod tests {
    use super::parse_color;

    #[test]
    fn parse_color_accepts_named_values() {
        let parsed = parse_color(Some("red")).expect("named color should parse");
        assert_eq!(parsed, Some([255, 0, 0, 255]));
    }

    #[test]
    fn parse_color_accepts_hex_values() {
        let parsed = parse_color(Some("#00ff7f")).expect("hex color should parse");
        assert_eq!(parsed, Some([0, 255, 127, 255]));
    }

    #[test]
    fn parse_color_returns_error_for_invalid_input() {
        let err = parse_color(Some("definitely-not-a-color")).expect_err("expected parse error");
        assert!(err.contains("Invalid color value"));
        assert!(err.contains("definitely-not-a-color"));
    }
}
