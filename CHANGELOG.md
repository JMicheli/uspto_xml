# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased] - 2025-12-22

### Changed

- Renamed `download_patent_xml` to `download_patent_xml_to_file` and instead
  implemented `download_patent_xml` to return a `String`.
- Same revisions with respect to `download_application_xml` and
  `download_application_xml_to_file`.

## [0.1.1] - 2025-12-15

### Changed

- Update `reqwest` to version `0.12.26`.

### Fixed

- Fix incorrect github repository.

## [0.1.0] - 2025-12-09

### Added

- Add documentation and README.md.
- Set up crates.io fields.

## [Pre-release]

### Added

- Support for async client.
- Support for blocking client.
