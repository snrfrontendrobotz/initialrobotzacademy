use regex::Regex;

use crate::error::ApiError;

pub fn sanitize_filename(filename: &str) -> String {
    let cleaned = filename
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();

    let cleaned = cleaned.trim_matches('_').trim_matches('.');

    if cleaned.is_empty() {
        return "upload.bin".to_owned();
    }

    // Collapse repeated separators to avoid awkward storage keys.
    let re = Regex::new(r"[_]{2,}").expect("regex literal is valid");
    re.replace_all(cleaned, "_").to_string()
}

pub fn ensure_allowed_mime(mime: &str, allowlist: &[String]) -> Result<String, ApiError> {
    let normalized = mime.trim().to_ascii_lowercase();
    if allowlist
        .iter()
        .any(|allowed| allowed.eq_ignore_ascii_case(&normalized))
    {
        return Ok(normalized);
    }

    Err(ApiError::bad_request("mime type is not allowed"))
}

#[cfg(test)]
mod tests {
    use super::sanitize_filename;

    #[test]
    fn sanitizes_filename() {
        assert_eq!(sanitize_filename("my file🔥.mp4"), "my_file_.mp4");
    }
}
