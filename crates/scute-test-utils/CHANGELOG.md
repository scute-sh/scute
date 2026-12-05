# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.10](https://github.com/scute-sh/scute/compare/scute-test-utils-v0.0.9...scute-test-utils-v0.0.10) - 2026-12-05

### Other

- *(harness)* find the scute binary wherever Cargo builds it ([#185](https://github.com/scute-sh/scute/pull/185))

## [0.0.9](https://github.com/scute-sh/scute/compare/scute-test-utils-v0.0.8...scute-test-utils-v0.0.9) - 2026-11-10

### Added

- name each code check's languages in its help and tool description ([#166](https://github.com/scute-sh/scute/pull/166))

## [0.0.8](https://github.com/scute-sh/scute/compare/scute-test-utils-v0.0.7...scute-test-utils-v0.0.8) - 2026-11-09

### Fixed

- *(mcp)* check nothing when an agent sends an empty list ([#161](https://github.com/scute-sh/scute/pull/161))
- *(core)* report a missing path as an error next to the other results ([#160](https://github.com/scute-sh/scute/pull/160))
- *(core)* report nothing checked instead of a made-up pass ([#157](https://github.com/scute-sh/scute/pull/157))

### Other

- *(harness)* let each test pick its package manager ([#158](https://github.com/scute-sh/scute/pull/158))
- *(harness)* run each input scenario exactly as given ([#151](https://github.com/scute-sh/scute/pull/151))

## [0.0.7](https://github.com/scute-sh/scute/compare/scute-test-utils-v0.0.6...scute-test-utils-v0.0.7) - 2026-11-08

### Added

- *(mcp)* require project_root on every tool ([#146](https://github.com/scute-sh/scute/pull/146))

## [0.0.6](https://github.com/scute-sh/scute/compare/scute-test-utils-v0.0.5...scute-test-utils-v0.0.6) - 2026-11-06

### Other

- update Cargo.toml dependencies

## [0.0.5](https://github.com/scute-sh/scute/compare/scute-test-utils-v0.0.4...scute-test-utils-v0.0.5) - 2026-03-20

### Fixed

- *(test-utils)* per-check stdin handling in CliStdin backend ([#99](https://github.com/scute-sh/scute/pull/99))

### Other

- *(test-utils)* typed DSL for all checks, remove string-based API ([#97](https://github.com/scute-sh/scute/pull/97))

## [0.0.4](https://github.com/scute-sh/scute/compare/scute-test-utils-v0.0.3...scute-test-utils-v0.0.4) - 2026-03-20

### Other

- *(test-utils)* typed DSL for commit-message check ([#96](https://github.com/scute-sh/scute/pull/96))

## [0.0.3](https://github.com/scute-sh/scute/compare/scute-test-utils-v0.0.2...scute-test-utils-v0.0.3) - 2026-03-15

### Other

- *(test-utils)* add TestDir::source_file ([#72](https://github.com/scute-sh/scute/pull/72))
- eliminate all remaining complexity warnings ([#71](https://github.com/scute-sh/scute/pull/71))
- *(test-utils)* extract write_source_files from setup_at ([#66](https://github.com/scute-sh/scute/pull/66))

## [0.0.2](https://github.com/scute-sh/scute/compare/scute-test-utils-v0.0.1...scute-test-utils-v0.0.2) - 2026-03-14

### Added

- *(code-complexity)* actionable evidence with cognitive drivers ([#52](https://github.com/scute-sh/scute/pull/52))
- *(code-complexity)* check for cognitive complexity in Rust functions ([#50](https://github.com/scute-sh/scute/pull/50))

### Fixed

- *(code-complexity)* accept paths directly instead of source-dir + focus files ([#59](https://github.com/scute-sh/scute/pull/59))

## [0.0.1](https://github.com/scute-sh/scute/compare/scute-test-utils-v0.0.0...scute-test-utils-v0.0.1) - 2026-03-11

### Added

- *(dependency-freshness)* polyglot monorepo support ([#36](https://github.com/scute-sh/scute/pull/36))
- *(dependency-freshness)* add npm workspace support ([#35](https://github.com/scute-sh/scute/pull/35))
- *(dependency-freshness)* add npm support for single projects ([#32](https://github.com/scute-sh/scute/pull/32))

### Other

- *(dependency-freshness)* hardening pass ([#39](https://github.com/scute-sh/scute/pull/39))
