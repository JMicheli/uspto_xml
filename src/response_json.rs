use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct FileWrapperResponse {
  pub count: u32,
  #[serde(rename = "patentFileWrapperDataBag")]
  pub patent_file_wrapper_data_bag: Vec<FileWrapperBag>,
}

#[derive(Debug, Deserialize)]
pub struct FileWrapperBag {
  #[serde(rename = "grantDocumentMetaData")]
  pub grant_document_meta_data: Option<GrantDocMeta>,
}

#[derive(Debug, Deserialize)]
pub struct GrantDocMeta {
  #[serde(rename = "fileLocationURI")]
  pub file_location_uri: String,
}
