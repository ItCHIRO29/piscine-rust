pub enum Security {
    Unknown,
    Message,
    Warning,
    NotFound,
    UnexpectedUrl,
}

pub fn fetch_data(server: Result<&str, &str>, security_level: Security) -> String {
    match security_level {
        Security::Message => server.expect("ERROR: program stops").to_string(),
        Security::UnexpectedUrl => server.unwrap_err().to_string(),
        Security::Unknown => server.unwrap().to_string(),
        Security::Warning => match server {
            Ok(v) => v.to_string(),
            Err(_) => "WARNING: check the server".to_string(),
        },
        Security::NotFound => match server {
            Ok(v) => v.to_string(),
            Err(err) => format!("Not found: {}", err),
        }
    }
}