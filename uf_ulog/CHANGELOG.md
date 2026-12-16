# Changelog

All notable changes to this crate are documented in this file.

## [0.2.0](https://github.com/jettify/uf-ulog/compare/uf_ulog-v0.1.1...uf_ulog-v0.2.0) - 2026-12-16

### Added

- Idiomatic message type handling. ([#21](https://github.com/jettify/uf-ulog/issues/21))
- Add sync message support for async exporter. ([#18](https://github.com/jettify/uf-ulog/issues/18))
- Add sync message support.

### Fixed

- Fix double copy.
- Force no-std and cleanup types.
- Enforce mesaage wire wize. ([#17](https://github.com/jettify/uf-ulog/issues/17))

### Other

- Add example of manual extension
- Address lins and reduce index usage that can panic.
- More robust code, address clippy ([#20](https://github.com/jettify/uf-ulog/issues/20))
- Use timestamp in test instead of 0 ([#19](https://github.com/jettify/uf-ulog/issues/19))

## [0.1.1](https://github.com/jettify/uf-ulog/compare/uf_ulog-v0.1.0...uf_ulog-v0.1.1) - 2026-03-05

### Fixed

- Add missing changelog file to package.

## [0.1.0] - 2026-03-05

### Added
- Initial release of `uf_ulog`.
