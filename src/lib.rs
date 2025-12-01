#![warn(clippy::pedantic)]
#![warn(clippy::nursery)]
#![allow(clippy::must_use_candidate, clippy::missing_errors_doc)]

mod error;
mod response_json;

use std::{fs, path::Path};

use reqwest::{
  blocking::Client,
  header::{HeaderMap, HeaderValue},
};

pub use crate::error::UsptoApiError;
use crate::response_json::FileWrapperResponse;

// TODO - Update eventually
const USER_AGENT_STRING: &str = "claim-charter/0.0.1 (development)";

/// The USPTO API endpoint that we use to search for patent numbers
const USPTO_SEARCH_ENDPOINT: &str = "https://api.uspto.gov/api/v1/patent/applications/search";

/// Downloads the XML for the `patent_number` provided to the location `xml_path`.
///
/// This function will only work if an API key is provided. This API key can be obtained
/// from the USPTO and should be kept secret because it is not easy to change.
pub fn download_patent_xml(
  patent_number: &str,
  xml_path: &Path,
  api_key: &str,
) -> Result<(), UsptoApiError> {
  // Build headers with API key
  let mut headers = HeaderMap::new();
  if api_key.is_empty() {
    return Err(UsptoApiError::MissingApiKey);
  }
  headers.insert("X-API-KEY", HeaderValue::from_str(api_key)?);

  let client = Client::builder()
    .default_headers(headers)
    .user_agent(USER_AGENT_STRING)
    .build()
    .map_err(UsptoApiError::ClientBuildError)?;

  // Build query parameters
  let q = format!("applicationMetaData.patentNumber:{patent_number}");
  let params = &[
    ("q", q.as_str()),
    ("pagination[offset]", "0"),
    ("pagination[limit]", "1"),
  ];

  // Send a request to get the JSON associated with the provided patent number
  let docs_json = client
    .get(USPTO_SEARCH_ENDPOINT)
    .query(&params)
    .send()
    .map_err(UsptoApiError::SendError)?
    .error_for_status()
    .map_err(UsptoApiError::HttpError)?
    .text()
    .map_err(UsptoApiError::ResponseReadFailed)?;

  // Parse the received JSON and check that it included results
  let parsed: FileWrapperResponse = serde_json::from_str(&docs_json)?;
  if parsed.count < 1 {
    return Err(UsptoApiError::NoSearchResults(patent_number.to_string()));
  }

  // Extract the URI for the patent XML
  let file_location_uri = parsed
    .patent_file_wrapper_data_bag
    .into_iter()
    .filter_map(|bag| bag.grant_document_meta_data)
    .map(|meta| meta.file_location_uri)
    .find(|s| !s.is_empty())
    .ok_or_else(|| UsptoApiError::FileUriNotFound)?;

  // Request the XML
  let xml_text = client
    .get(&file_location_uri)
    .send()
    .map_err(UsptoApiError::SendError)?
    .error_for_status()
    .map_err(UsptoApiError::HttpError)?
    .text()
    .map_err(UsptoApiError::ResponseReadFailed)?;

  fs::write(xml_path, xml_text)?;

  Ok(())
}
