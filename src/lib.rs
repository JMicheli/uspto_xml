#![warn(clippy::pedantic)]
#![warn(clippy::nursery)]
#![allow(clippy::must_use_candidate, clippy::missing_errors_doc)]

mod asynchronous;
#[cfg(feature = "blocking")]
pub mod blocking;
mod error;
mod uspto_data;

pub use crate::{
  asynchronous::{UsptoClient, download_application_xml, download_patent_xml},
  error::UsptoApiError,
};

/// The user agent indicated to the USPTO when making a request.
const USER_AGENT_STR: &str = "rust_uspto_api/0.1.0";

/// The USPTO API endpoint that we use to search for patent numbers.
const USPTO_SEARCH_ENDPOINT: &str = "https://api.uspto.gov/api/v1/patent/applications/search";

/// Formats a URL for accessing an application directly.
fn get_application_endpoint(application_number: &str) -> String {
  format!(
    "https://api.uspto.gov/api/v1/patent/applications/{application_number}/associated-documents"
  )
}
