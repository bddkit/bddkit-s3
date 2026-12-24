# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.2](https://github.com/bddkit/bddkit-s3/compare/v0.4.1...v0.4.2) - 2026-12-20

### Added

- *(steps)* describe every step in the manifest
- show what a failed assertion saw when the host keeps evidence

### Fixed

- *(deps)* update crates with RustSec advisories or yanked versions

### Other

- assert the status Garage answers for an expired presigned URL
- name failure classes, secret masking and per-scenario state
- add a runnable examples suite and run it in e2e
- check dependencies with cargo deny

## [0.4.1](https://github.com/bddkit/bddkit-s3/compare/v0.4.0...v0.4.1) - 2026-11-29

### Added

- mark the negative assertion step

### Other

- test against the released bddkit 0.6.1
- test against the released bddkit 0.6.0
- describe the plugin as of bddkit 0.5.0
- load the bddkit-api plugin in the e2e suite
- test against the released bddkit 0.5.0

## [0.4.0](https://github.com/bddkit/bddkit-s3/compare/v0.3.0...v0.4.0) - 2026-11-09

### Added

- [**breaking**] move to plugin ABI 4

### Other

- Merge pull request #22 from sergeym/fix/metadata-urls
- point the crate metadata at the bddkit organization
- fail the file size budget closed and tighten the SAFETY comments
- enforce the code health limits in Clippy and CI
- add CLAUDE.md for coding agents

## [0.3.0](https://github.com/bddkit/bddkit-s3/compare/v0.2.1...v0.3.0) - 2026-10-30

### Added

- [**breaking**] plugin ABI 3 (bddkit/bddkit#173)

## [0.2.1](https://github.com/bddkit/bddkit-s3/compare/v0.2.0...v0.2.1) - 2026-10-16

### Added

- publish bddkit-plugin.json with every release (bddkit/bddkit-s3#12)

## [0.2.0](https://github.com/bddkit/bddkit-s3/compare/v0.1.0...v0.2.0) - 2026-10-13

### Added

- [**breaking**] speak plugin ABI 2 (bddkit/bddkit#90)
- [**breaking**] describe the s3 config keys, and probe one live

### Other

- run e2e against Garage, MinIO images are no longer published ([#9](https://github.com/bddkit/bddkit-s3/pull/9))
- execute the probe's live branches, and document the contract
- drive the config contract through a real host
- run the end-to-end suite against a published bddkit
- streamline README
