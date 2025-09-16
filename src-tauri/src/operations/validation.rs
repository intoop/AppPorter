use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub enum InputType {
    Url,
    File,
    Invalid,
}

#[command(async)]
#[specta]
pub async fn validate_file_path(input: &str) -> Result<bool> {
    let trimmed = input.trim();

    if trimmed.is_empty() {
        return Ok(false);
    }

    let chars: Vec<char> = trimmed.chars().collect();
    Ok(chars.len() >= 3 && chars[0].is_ascii_alphabetic() && chars[1] == ':' && chars[2] == '\\')
}

#[command(async)]
#[specta]
pub async fn validate_url(input: &str) -> Result<bool> {
    let trimmed = input.trim();

    if trimmed.is_empty() {
        return Ok(false);
    }

    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return Ok(true);
    }

    if trimmed.starts_with("www.") {
        return Ok(true);
    }

    if trimmed.contains('.') && !trimmed.contains('\\') && !trimmed.contains(':') {
        let parts: Vec<&str> = trimmed.split('.').collect();
        if parts.len() >= 2 {
            let last_part = parts.last().unwrap();
            if last_part.len() >= 2 && last_part.chars().all(|c| c.is_ascii_alphabetic()) {
                return Ok(true);
            }
        }
    }

    Ok(false)
}

#[command(async)]
#[specta]
pub async fn validate_path(path: &str) -> Result<String> {
    let chars: Vec<char> = path.chars().collect();
    if !(chars.first().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.get(1).is_some_and(|c| *c == ':')
        && chars.get(2).is_some_and(|c| *c == '\\'))
    {
        return Err(err!("Invalid drive letter or path format"));
    }

    let normalized_path = path
        .chars()
        .fold(String::new(), |mut acc, c| {
            if c == '\\' {
                if !acc.ends_with('\\') {
                    acc.push(c);
                }
            } else {
                acc.push(c);
            }
            acc
        })
        .trim_end_matches('\\')
        .to_owned();

    match fs::metadata(&normalized_path).await {
        Ok(metadata) if metadata.is_dir() => Ok(normalized_path),
        Ok(_) => Err(err!("Path exists but is not a directory")),
        Err(e) => Err(err!("Directory does not exist: {}", e)),
    }
}

#[command(async)]
#[specta]
pub async fn check_path_empty(path: &str) -> Result<()> {
    if let Ok(mut entries) = fs::read_dir(path).await {
        if entries.next_entry().await?.is_some() {
            return Err(err!("Directory is not empty"));
        }
    }

    Ok(())
}
