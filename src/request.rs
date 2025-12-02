use reqwest::header::{HeaderMap, HeaderValue};

use crate::UsptoApiError;

/// Prepares HTTP headers that include the provided `api_key` as `X-API-KEY` to authenticate
/// with the USPTO.
///
/// Returns a [`HeaderMap`] of headers or [`UsptoApiError::MissingApiKey`] if `api_key` is
/// empty.
pub fn construct_headers(api_key: &str) -> Result<HeaderMap, UsptoApiError> {
  let mut headers = HeaderMap::new();
  if api_key.is_empty() {
    return Err(UsptoApiError::MissingApiKey);
  }
  headers.insert("X-API-KEY", HeaderValue::from_str(api_key)?);

  Ok(headers)
}

/// Prepares query parameters containing the provided `patent_number` as a query string and
/// indicating that only one page containing one result should be returned.
///
/// Returns an array of query keys and values.
pub fn construct_query_params(patent_number: &str) -> [(&str, String); 3] {
  let q = format!("applicationMetaData.patentNumber:{patent_number}");
  [
    ("q", q),
    ("pagination[offset]", "0".to_string()),
    ("pagination[limit]", "1".to_string()),
  ]
}
