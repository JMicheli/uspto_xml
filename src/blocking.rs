use std::{fs, path::Path};

use reqwest::blocking::Client;

use crate::{
  USER_AGENT_STR, USPTO_SEARCH_ENDPOINT, UsptoApiError,
  request::{construct_headers, construct_query_params},
  response::FileWrapperResponse,
};

/// Downloads the XML for the `patent_number` provided to the location `xml_path`.
///
/// **This function will block until the download is complete.**
///
/// This function will only work if an API key is provided. This API key can be obtained
/// from the USPTO and should be kept secret because it is not easy to change.
///
/// Additionally, a `user_agent` parameter should be provided to indicate to the USPTO what
/// application is making the request.
pub fn download_patent_xml(
  patent_number: &str,
  xml_path: &Path,
  api_key: &str,
) -> Result<(), UsptoApiError> {
  let headers = construct_headers(api_key)?;
  let client = Client::builder()
    .default_headers(headers)
    .user_agent(USER_AGENT_STR)
    .build()
    .map_err(UsptoApiError::ClientBuildError)?;

  // Send a request to get the JSON associated with the provided patent number
  let docs_json = client
    .get(USPTO_SEARCH_ENDPOINT)
    .query(&construct_query_params(patent_number))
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
