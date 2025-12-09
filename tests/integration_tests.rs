use std::{env, fs};
use tempfile::tempdir;

/// The test patent to download (a square-wheeled tricycle)
const TEST_PATENT: &str = "9472120";
/// The test application to download (a method for signaling an offset in video coding)
const TEST_APPLICATION: &str = "16554391";

/// Loads environment variables from a .env file and pulls in the
/// `USPTO_API_KEY` variable. Panics if it's not set.
///
/// During Github Actions testing this gets set using a secret since there's no default
/// .env file.
pub fn setup_api_key() -> String {
  dotenv::dotenv().ok();
  env::var("USPTO_API_KEY").expect("USPTO_API_KEY must be set")
}

#[tokio::test]
async fn test_async_patent_download() {
  let api_key = setup_api_key();
  let temp_dir = tempdir().unwrap();
  let file_path = temp_dir.path().join("async_patent.xml");

  uspto_xml::download_patent_xml(TEST_PATENT, &file_path, &api_key)
    .await
    .unwrap();

  assert!(file_path.exists(), "File was not created");
  assert!(fs::metadata(file_path).unwrap().len() > 0, "File is empty");
}

#[tokio::test]
async fn test_async_application_download() {
  let api_key = setup_api_key();
  let temp_dir = tempdir().unwrap();
  let file_path = temp_dir.path().join("async_application.xml");

  uspto_xml::download_application_xml(TEST_APPLICATION, &file_path, &api_key)
    .await
    .unwrap();

  assert!(file_path.exists(), "File was not created");
  assert!(fs::metadata(file_path).unwrap().len() > 0, "File is empty");
}

#[test]
#[cfg(feature = "blocking")]
fn test_blocking_patent_download() {
  let api_key = setup_api_key();
  let temp_dir = tempdir().unwrap();
  let file_path = temp_dir.path().join("blocking_patent.xml");

  uspto_xml::blocking::download_patent_xml(TEST_PATENT, &file_path, &api_key).unwrap();

  assert!(file_path.exists(), "File was not created");
  assert!(fs::metadata(file_path).unwrap().len() > 0, "File is empty");
}

#[test]
#[cfg(feature = "blocking")]
fn test_blocking_application_download() {
  let api_key = setup_api_key();
  let temp_dir = tempdir().unwrap();
  let file_path = temp_dir.path().join("blocking_application.xml");

  uspto_xml::blocking::download_application_xml(TEST_APPLICATION, &file_path, &api_key).unwrap();

  assert!(file_path.exists(), "File was not created");
  assert!(fs::metadata(file_path).unwrap().len() > 0, "File is empty");
}
