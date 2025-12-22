use once_cell::sync::Lazy;
use std::{
  env, fs,
  sync::Mutex,
  time::{Duration, Instant},
};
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

/// Time to wait in between tests.
const TEST_GAP: Duration = Duration::from_secs(3);

/// Stores the time of the last blocking network call to avoid hammering the USPTO API.
static LAST_NETWORK_CALL_BLOCKING: Lazy<Mutex<Instant>> =
  Lazy::new(|| Mutex::new(Instant::now() - Duration::from_secs(10)));

/// Helper function to prevent hammering the USPTO API.
fn spaced_network_call_blocking() -> std::sync::MutexGuard<'static, Instant> {
  let mut last = LAST_NETWORK_CALL_BLOCKING.lock().unwrap();
  let elapsed = last.elapsed();
  if elapsed < TEST_GAP {
    std::thread::sleep(TEST_GAP - elapsed);
  }
  *last = Instant::now();
  last
}

#[test]
#[cfg(feature = "blocking")]
fn test_blocking_patent_download() {
  let api_key = setup_api_key();

  let _guard = spaced_network_call_blocking();
  let xml_text = uspto_xml::blocking::download_patent_xml(TEST_PATENT, &api_key).unwrap();

  assert!(!xml_text.is_empty())
}

#[test]
#[cfg(feature = "blocking")]
fn test_blocking_patent_download_to_file() {
  let api_key = setup_api_key();
  let temp_dir = tempdir().unwrap();
  let file_path = temp_dir.path().join("blocking_patent.xml");

  let _guard = spaced_network_call_blocking();
  uspto_xml::blocking::download_patent_xml_to_file(TEST_PATENT, &file_path, &api_key).unwrap();

  assert!(file_path.exists(), "File was not created");
  assert!(fs::metadata(file_path).unwrap().len() > 0, "File is empty");
}

#[test]
#[cfg(feature = "blocking")]
fn test_blocking_application_download() {
  let api_key = setup_api_key();

  let _guard = spaced_network_call_blocking();
  let xml_text = uspto_xml::blocking::download_application_xml(TEST_APPLICATION, &api_key).unwrap();

  assert!(!xml_text.is_empty())
}

#[test]
#[cfg(feature = "blocking")]
fn test_blocking_application_download_to_file() {
  let api_key = setup_api_key();
  let temp_dir = tempdir().unwrap();
  let file_path = temp_dir.path().join("blocking_application.xml");

  let _guard = spaced_network_call_blocking();
  uspto_xml::blocking::download_application_xml_to_file(TEST_APPLICATION, &file_path, &api_key)
    .unwrap();

  assert!(file_path.exists(), "File was not created");
  assert!(fs::metadata(file_path).unwrap().len() > 0, "File is empty");
}
