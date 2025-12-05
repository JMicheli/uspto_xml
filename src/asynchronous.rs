use std::{fs, path::Path};

use reqwest::Client as ReqwestClient;

use crate::{
  USER_AGENT_STR, USPTO_SEARCH_ENDPOINT, UsptoApiError, get_application_endpoint,
  uspto_data::{FileWrapperResponse, construct_headers, construct_query_params},
};

/// A wrapper for [`reqwest::Client`] which allows patent XML to be downloaded
/// from the USPTO's API given an API key and a target patent number.
///
/// To create a client, an API key must be provided, without which it is not
/// possible to make requests to the USPTO's API.
pub struct UsptoClient {
  client: ReqwestClient,
}

impl UsptoClient {
  pub fn new(api_key: &str) -> Result<Self, UsptoApiError> {
    let headers = construct_headers(api_key)?;
    let client = ReqwestClient::builder()
      .default_headers(headers)
      .user_agent(USER_AGENT_STR)
      .build()
      .map_err(UsptoApiError::ClientBuildError)?;

    Ok(Self { client })
  }

  /// Downloads the XML for the `patent_number` provided to the location `xml_path`. The
  /// `patent_number` should be a U.S. patent number without the country code or any
  /// punctuation.
  pub async fn download_patent_xml<T: AsRef<Path>>(
    &self,
    patent_number: &str,
    xml_path: T,
  ) -> Result<(), UsptoApiError> {
    // Send a request to get the JSON associated with the provided patent number
    let docs_json = self
      .client
      .get(USPTO_SEARCH_ENDPOINT)
      .query(&construct_query_params(patent_number))
      .send()
      .await
      .map_err(UsptoApiError::SendError)?
      .error_for_status()
      .map_err(UsptoApiError::HttpError)?
      .text()
      .await
      .map_err(UsptoApiError::ResponseReadFailed)?;

    self
      .download_xml_from_json(xml_path, &docs_json, patent_number)
      .await
  }

  /// Downloads the XML for the `application_number` provided to the location `xml_path`. The
  /// `application_number` should be a U.S. application number (not publication number) without
  /// any punctuation.
  pub async fn download_application_xml<T: AsRef<Path>>(
    &self,
    application_number: &str,
    xml_path: T,
  ) -> Result<(), UsptoApiError> {
    // Send a request to get the JSON associated with the provided application number
    let docs_json = self
      .client
      .get(get_application_endpoint(application_number))
      .send()
      .await
      .map_err(UsptoApiError::SendError)?
      .error_for_status()
      .map_err(UsptoApiError::HttpError)?
      .text()
      .await
      .map_err(UsptoApiError::ResponseReadFailed)?;

    self
      .download_xml_from_json(xml_path, &docs_json, application_number)
      .await
  }

  /// Internal helper function that parses `docs_json`, extracts the XML URI, and downloads it to
  /// the provided `xml_path`. Returns [`Err`] if the parsed response contains no results or if any
  /// of the download operations fail. Returns [`Ok`] if the download succeeeds.
  async fn download_xml_from_json<T: AsRef<Path>>(
    &self,
    xml_path: T,
    docs_json: &str,
    search_input: &str,
  ) -> Result<(), UsptoApiError> {
    // Parse the received JSON and check that it included results
    let parsed: FileWrapperResponse = serde_json::from_str(docs_json)?;
    if parsed.is_empty() {
      return Err(UsptoApiError::NoSearchResults(search_input.to_string()));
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
    let xml_text = self
      .client
      .get(&file_location_uri)
      .send()
      .await
      .map_err(UsptoApiError::SendError)?
      .error_for_status()
      .map_err(UsptoApiError::HttpError)?
      .text()
      .await
      .map_err(UsptoApiError::ResponseReadFailed)?;

    fs::write(xml_path, xml_text)?;

    Ok(())
  }
}

/// Downloads the XML for the `patent_number` provided to the location `xml_path`. The
/// `patent_number` should be a U.S. patent number without the country code or any
/// punctuation.
///
/// This function will only work if an API key is provided. This API key can be obtained
/// from the USPTO and should be kept secret because it is not easy to change.
///
/// This function will create a [`UsptoClient`] and use it to complete a single download. If
/// multiple downloads are desired, it is better practice to create a single [`UsptoClient`]
/// and only drop it when you have finished downloading.
pub async fn download_patent_xml<T: AsRef<Path>>(
  patent_number: &str,
  xml_path: T,
  api_key: &str,
) -> Result<(), UsptoApiError> {
  UsptoClient::new(api_key)?
    .download_patent_xml(patent_number, xml_path)
    .await
}

/// Downloads the XML for the `application_number` provided to the location `xml_path`. The
/// `application_number` should be a U.S. application number (not publication number) without
/// any punctuation.
///
/// This function will only work if an API key is provided. This API key can be obtained
/// from the USPTO and should be kept secret because it is not easy to change.
///
/// This function will create a [`UsptoClient`] and use it to complete a single download. If
/// multiple downloads are desired, it is better practice to create a single [`UsptoClient`]
/// and only drop it when you have finished downloading.
pub async fn download_application_xml<T: AsRef<Path>>(
  application_number: &str,
  xml_path: T,
  api_key: &str,
) -> Result<(), UsptoApiError> {
  UsptoClient::new(api_key)?
    .download_application_xml(application_number, xml_path)
    .await
}
