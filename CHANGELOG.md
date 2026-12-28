# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.4](https://github.com/srnnkls/linea/compare/v0.2.3...v0.2.4) - 2026-12-28

### Documentation

- Link the Rust guide where loqui keeps it

### Miscellaneous Tasks

- Lint the pages agents read with loqui.agents
- Take loqui 0.6 by version range


## [0.2.3](https://github.com/srnnkls/linea/compare/v0.2.2...v0.2.3) - 2026-12-27

### Bug Fixes

- Take zbus 6.9, which no longer drops off D-Bus ([#25](https://github.com/srnnkls/linea/pull/25))


## [0.2.2](https://github.com/srnnkls/linea/compare/v0.2.1...v0.2.2) - 2026-12-27

### Miscellaneous Tasks

- Take loqui 9a84025, with the gate's steps at hk's own hooks ([#23](https://github.com/srnnkls/linea/pull/23))
- Build the macOS releases on the mini ([#21](https://github.com/srnnkls/linea/pull/21))


## [0.2.1](https://github.com/srnnkls/linea/compare/v0.2.0...v0.2.1) - 2026-12-23

### Bug Fixes

- Show the hc terminal labelled with a background session ([#17](https://github.com/srnnkls/linea/pull/17))

### Miscellaneous Tasks

- Run the macOS gate on the mini ([#18](https://github.com/srnnkls/linea/pull/18))
- Take the gate, CI and scrut shell from loqui through gens ([#15](https://github.com/srnnkls/linea/pull/15))
- *(release)* Open release PRs with the release App's token ([#13](https://github.com/srnnkls/linea/pull/13))


## [0.2.0](https://github.com/srnnkls/linea/compare/v0.1.3...v0.2.0) - 2026-12-08

### Features

- [**breaking**] Show the hc terminal in place of the herdr pane

[0.2.0]: https://github.com/srnnkls/linea/compare/0.1.3..0.2.0


## [0.1.3](https://github.com/srnnkls/linea/compare/v0.1.2...v0.1.3) - 2026-11-03

### Features

- Name section templates template, and leave a failing one out
- Template section text over the status JSON
- Configure linea through linea.toml, with hook sections

### Bug Fixes

- Leave events off by default

### Refactor

- Resolve config and cache paths through dirs, as phora does
- Rebuild linea around a pure core and validated domain types ([#6](https://github.com/srnnkls/linea/pull/6))
- Call section glyphs icons
- Move the default config to assets/config

### Documentation

- Show linea and its configuration in the README

### Testing

- Write scrut fixtures inline in each document
- Run linea end to end with scrut

### Miscellaneous Tasks

- Build aarch64 macOS on macos-15

[0.1.3]: https://github.com/srnnkls/linea/compare/0.1.2..0.1.3


## [0.1.2](https://github.com/srnnkls/linea/compare/v0.1.1...v0.1.2) - 2026-11-01

### Features

- Show the herdr pane after the branch

[0.1.2]: https://github.com/srnnkls/linea/compare/0.1.1..0.1.2


## [0.1.1](https://github.com/srnnkls/linea/compare/v0.1.0...v0.1.1) - 2026-10-31

### Bug Fixes

- *(dist)* Define the dist build profile

[0.1.1]: https://github.com/srnnkls/linea/compare/0.1.0..0.1.1

