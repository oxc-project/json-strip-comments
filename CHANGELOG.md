# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [3.1.4](https://github.com/oxc-project/json-strip-comments/compare/json-strip-comments-v3.1.3...json-strip-comments-v3.1.4) - 2027-01-02

### Other

- scan JSON outside of comments 64 bytes at a time ([#247](https://github.com/oxc-project/json-strip-comments/pull/247))
- add copyright information to LICENSE ([#246](https://github.com/oxc-project/json-strip-comments/pull/246))
- *(benchmark)* replace CodSpeed with Seabed's Valgrind cycle estimates ([#238](https://github.com/oxc-project/json-strip-comments/pull/238))
- *(benchmark)* count instructions with Seabed ([#235](https://github.com/oxc-project/json-strip-comments/pull/235))

## [3.1.3](https://github.com/oxc-project/json-strip-comments/compare/json-strip-comments-v3.1.2...json-strip-comments-v3.1.3) - 2026-11-14

### Other

- scan runs instead of dispatching on state per byte ([#232](https://github.com/oxc-project/json-strip-comments/pull/232))
- run tests in CI and tidy up docs ([#231](https://github.com/oxc-project/json-strip-comments/pull/231))
- *(deps)* update rust crates ([#229](https://github.com/oxc-project/json-strip-comments/pull/229))
- *(deps)* update rust crates ([#226](https://github.com/oxc-project/json-strip-comments/pull/226))
- reduce Rust dev debug info ([#217](https://github.com/oxc-project/json-strip-comments/pull/217))

## [3.1.2](https://github.com/oxc-project/json-strip-comments/compare/json-strip-comments-v3.1.1...json-strip-comments-v3.1.2) - 2026-07-27

### Other

- *(json-strip-comments)* exclude extraneous files from published package ([#209](https://github.com/oxc-project/json-strip-comments/pull/209))
- *(deps)* update rust crates ([#210](https://github.com/oxc-project/json-strip-comments/pull/210))
- *(deps)* update semgrep/semgrep docker tag to v1.171.0 ([#211](https://github.com/oxc-project/json-strip-comments/pull/211))
- *(semgrep)* add scan workflow ([#208](https://github.com/oxc-project/json-strip-comments/pull/208))
- *(deps)* update actions/setup-node action to v7 ([#207](https://github.com/oxc-project/json-strip-comments/pull/207))
- *(deps)* update actions/setup-node action to v6.5.0 ([#206](https://github.com/oxc-project/json-strip-comments/pull/206))
- *(deps)* update dependency rust to v1.97.1 ([#205](https://github.com/oxc-project/json-strip-comments/pull/205))
- update sponsor section
- *(deps)* update rust crates ([#203](https://github.com/oxc-project/json-strip-comments/pull/203))
- *(deps)* update codspeedhq/action action to v4.18.5 ([#202](https://github.com/oxc-project/json-strip-comments/pull/202))
- *(deps)* update dependency rust to v1.97.0 ([#201](https://github.com/oxc-project/json-strip-comments/pull/201))
- restore original Apache-2.0 license ([#200](https://github.com/oxc-project/json-strip-comments/pull/200))
- *(deps)* update rust to v1.96.1 ([#199](https://github.com/oxc-project/json-strip-comments/pull/199))
- standardize rustfmt config
- normalize README sponsor section
- configure clippy exported api lint ([#196](https://github.com/oxc-project/json-strip-comments/pull/196))
- add crates environment to release workflow
- *(deps)* update github actions ([#193](https://github.com/oxc-project/json-strip-comments/pull/193))
- use codspeed simulation mode ([#192](https://github.com/oxc-project/json-strip-comments/pull/192))
- use codspeed mode input ([#191](https://github.com/oxc-project/json-strip-comments/pull/191))
- enable codspeed simulation ([#190](https://github.com/oxc-project/json-strip-comments/pull/190))
- *(deps)* update rust crates ([#189](https://github.com/oxc-project/json-strip-comments/pull/189))
- *(deps)* update github actions ([#188](https://github.com/oxc-project/json-strip-comments/pull/188))
- *(deps)* update rust crates ([#187](https://github.com/oxc-project/json-strip-comments/pull/187))
- *(deps)* update github actions to v4.17.5 ([#186](https://github.com/oxc-project/json-strip-comments/pull/186))
- *(deps)* update github actions to v4.17.0 ([#185](https://github.com/oxc-project/json-strip-comments/pull/185))
- *(deps)* update rust crates ([#183](https://github.com/oxc-project/json-strip-comments/pull/183))
- *(deps)* update github actions ([#182](https://github.com/oxc-project/json-strip-comments/pull/182))
- *(deps)* update dependency rust to v1.96.0 ([#181](https://github.com/oxc-project/json-strip-comments/pull/181))
- *(deps)* update rust crates ([#180](https://github.com/oxc-project/json-strip-comments/pull/180))
- *(deps)* update github actions ([#179](https://github.com/oxc-project/json-strip-comments/pull/179))
- switch security workflow to ubuntu-latest ([#178](https://github.com/oxc-project/json-strip-comments/pull/178))
- update packageManager to pnpm 11.0.4 ([#177](https://github.com/oxc-project/json-strip-comments/pull/177))
- *(deps)* update github actions ([#176](https://github.com/oxc-project/json-strip-comments/pull/176))
- *(deps)* update pnpm/action-setup action to v6.0.4 ([#175](https://github.com/oxc-project/json-strip-comments/pull/175))
- *(deps)* update github actions ([#174](https://github.com/oxc-project/json-strip-comments/pull/174))
- *(deps)* update github-actions ([#172](https://github.com/oxc-project/json-strip-comments/pull/172))

## [3.1.0](https://github.com/oxc-project/json-strip-comments/compare/json-strip-comments-v3.0.1...json-strip-comments-v3.1.0) - 2025-11-21

### Added

- add `strip_slice` api ([#116](https://github.com/oxc-project/json-strip-comments/pull/116))

### Other

- *(deps)* update github-actions ([#114](https://github.com/oxc-project/json-strip-comments/pull/114))
- *(deps)* update dependency rust to v1.91.1 ([#113](https://github.com/oxc-project/json-strip-comments/pull/113))
- *(deps)* lock file maintenance ([#111](https://github.com/oxc-project/json-strip-comments/pull/111))
- *(deps)* update codspeedhq/action action to v4.3.3 ([#110](https://github.com/oxc-project/json-strip-comments/pull/110))
- *(deps)* lock file maintenance rust crates ([#109](https://github.com/oxc-project/json-strip-comments/pull/109))
- *(deps)* update oxc-project/setup-rust action to v1.0.8 ([#107](https://github.com/oxc-project/json-strip-comments/pull/107))
- *(deps)* update dependency rust to v1.91.0 ([#106](https://github.com/oxc-project/json-strip-comments/pull/106))
- *(deps)* lock file maintenance ([#103](https://github.com/oxc-project/json-strip-comments/pull/103))
- *(deps)* update codspeedhq/action action to v4.3.1 ([#102](https://github.com/oxc-project/json-strip-comments/pull/102))
- *(deps)* lock file maintenance rust crates ([#101](https://github.com/oxc-project/json-strip-comments/pull/101))
- *(deps)* update actions/setup-node action to v6 ([#99](https://github.com/oxc-project/json-strip-comments/pull/99))
- *(deps)* update codspeedhq/action action to v4.2.1 ([#98](https://github.com/oxc-project/json-strip-comments/pull/98))
- *(deps)* lock file maintenance rust crates ([#97](https://github.com/oxc-project/json-strip-comments/pull/97))
- *(deps)* update github-actions ([#95](https://github.com/oxc-project/json-strip-comments/pull/95))
- *(deps)* update github-actions ([#91](https://github.com/oxc-project/json-strip-comments/pull/91))
- *(deps)* update oxc-project/setup-rust action to v1.0.6 ([#89](https://github.com/oxc-project/json-strip-comments/pull/89))
- fix benchmark
- *(deps)* lock file maintenance rust crates ([#86](https://github.com/oxc-project/json-strip-comments/pull/86))
- *(deps)* update github-actions ([#84](https://github.com/oxc-project/json-strip-comments/pull/84))
- *(deps)* update dependency rust to v1.90.0 ([#83](https://github.com/oxc-project/json-strip-comments/pull/83))

## [3.0.1](https://github.com/oxc-project/json-strip-comments/compare/json-strip-comments-v3.0.0...json-strip-comments-v3.0.1) - 2025-09-15

### Other

- move tests
- more tests

## [3.0.0](https://github.com/oxc-project/json-strip-comments/compare/json-strip-comments-v2.0.0...json-strip-comments-v2.0.1) - 2025-09-15
