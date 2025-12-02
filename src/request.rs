use reqwest::header::{HeaderMap, HeaderValue};

use crate::UsptoApiError;

pub fn construct_headers(api_key: &str) -> Result<HeaderMap, UsptoApiError> {
  // Build headers with API key
  let mut headers = HeaderMap::new();
  if api_key.is_empty() {
    return Err(UsptoApiError::MissingApiKey);
  }
  headers.insert("X-API-KEY", HeaderValue::from_str(api_key)?);

  Ok(headers)
}

pub fn construct_query_params(patent_number: &str) -> [(&str, String); 3] {
  let q = format!("applicationMetaData.patentNumber:{patent_number}");
  [
    ("q", q),
    ("pagination[offset]", "0".to_string()),
    ("pagination[limit]", "1".to_string()),
  ]
}
