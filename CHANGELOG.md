# Changelog

## [2.0.3](https://github.com/vaam-apps/fyi/compare/v2.0.2...v2.0.3) (2026-12-29)


### Bug Fixes

* sign the images and take the versions without known vulnerabilities ([#225](https://github.com/vaam-apps/fyi/issues/225)) ([d521f59](https://github.com/vaam-apps/fyi/commit/d521f5945b8ce4d7e767cb3ddac5a223773faf7d))

## [2.0.2](https://github.com/vaam-apps/fyi/compare/v2.0.1...v2.0.2) (2026-12-05)


### Bug Fixes

* **charts:** match the pods' name label to the selector and name the volume in lower case ([#207](https://github.com/vaam-apps/fyi/issues/207)) ([206654c](https://github.com/vaam-apps/fyi/commit/206654ca86ff2d10d9b600637a9505a26b50412a))
* **charts:** match the pods' name label to the selector, name the volume in lower case, and check both in CI ([206654c](https://github.com/vaam-apps/fyi/commit/206654ca86ff2d10d9b600637a9505a26b50412a))

## [2.0.1](https://github.com/vaam-apps/fyi/compare/v2.0.0...v2.0.1) (2026-12-05)


### Bug Fixes

* **ci:** tag the release images with their version ([#205](https://github.com/vaam-apps/fyi/issues/205)) ([abb6ad3](https://github.com/vaam-apps/fyi/commit/abb6ad3f8a9e393501c7a450a6dfb48f1050077b))

## [2.0.0](https://github.com/vaam-apps/fyi/compare/v1.0.3...v2.0.0) (2026-12-05)


### ⚠ BREAKING CHANGES

* **client:** generate the Rust and TypeScript clients from the schema, and remove the Node binding ([#201](https://github.com/vaam-apps/fyi/issues/201))
* **crud:** serve the CRUD API with CrateStack from schema.cstack ([#200](https://github.com/vaam-apps/fyi/issues/200))

### Features

* **client:** generate the Rust and TypeScript clients from the schema, and remove the Node binding ([#201](https://github.com/vaam-apps/fyi/issues/201)) ([5e45481](https://github.com/vaam-apps/fyi/commit/5e45481157a1700353eefb0b7788da5c4f36156b))
* **crud:** expiry on create, update and delete of a link, and a caller-supplied tag to filter by ([#199](https://github.com/vaam-apps/fyi/issues/199)) ([6624a3e](https://github.com/vaam-apps/fyi/commit/6624a3e3310a42e5fa6762a862ef3b588bdc8e08))
* **crud:** serve the CRUD API with CrateStack from schema.cstack ([#200](https://github.com/vaam-apps/fyi/issues/200)) ([919791d](https://github.com/vaam-apps/fyi/commit/919791de19e3298f587d6364b1e0c24a1d9c457e))


### Bug Fixes

* **charts:** follow the release version in Chart.yaml ([#204](https://github.com/vaam-apps/fyi/issues/204)) ([fdf8a6c](https://github.com/vaam-apps/fyi/commit/fdf8a6c57808dd3eb1f14b3241a53a62009ca442))
* **crud:** refuse a past expiresAt and a bad tag, and answer JSON by default ([#202](https://github.com/vaam-apps/fyi/issues/202)) ([a443b67](https://github.com/vaam-apps/fyi/commit/a443b67656bcbc3d436fbfdabafee60fc59499cf))

## [1.0.3](https://github.com/vaam-apps/fyi/compare/v1.0.2...v1.0.3) (2026-12-05)


### Bug Fixes

* **deps:** bump webpki-roots, rustls and rustls-webpki for RustSec advisories ([#188](https://github.com/vaam-apps/fyi/issues/188)) ([09765ee](https://github.com/vaam-apps/fyi/commit/09765eeffce972c003e4b2f47933024616993230))
* make the main checks pass ([#191](https://github.com/vaam-apps/fyi/issues/191)) ([8229773](https://github.com/vaam-apps/fyi/commit/822977314fb5a47fd9c6fee79c235735ebd9fe3a))
* **release:** give `gh release upload` a repository to attach to ([#161](https://github.com/vaam-apps/fyi/issues/161)) ([1b384ad](https://github.com/vaam-apps/fyi/commit/1b384ad04f85a1568a1a9c8c060167cdabf08793))


### Documentation

* bring the roadmap back to the repository as ROADMAP.md ([#190](https://github.com/vaam-apps/fyi/issues/190)) ([1e7734f](https://github.com/vaam-apps/fyi/commit/1e7734f76e3c271f29357e3bf53989e0dcf14226))
* move the docs site from MkDocs to VitePress with the vaam-apps MD3 theme ([#187](https://github.com/vaam-apps/fyi/issues/187)) ([23f4534](https://github.com/vaam-apps/fyi/commit/23f45343ed2a489fbb6e1bcdc8fc0dd9cc81f1dd))
* split the developer guide, give the arc42 one file per section and trim the agent guide ([#189](https://github.com/vaam-apps/fyi/issues/189)) ([8b14e3f](https://github.com/vaam-apps/fyi/commit/8b14e3fb7a8b2558c399a6eea5426cacb37c905b))


### Chores

* **ci:** bump the vaam-apps/.github workflow pin to pick up the lint fix ([#163](https://github.com/vaam-apps/fyi/issues/163)) ([3e85717](https://github.com/vaam-apps/fyi/commit/3e85717ee677aaddbafb9d08118bb5313f2caeb8))
* **deps:** bump actions/setup-node from 7.0.0 to 7.1.0 ([#186](https://github.com/vaam-apps/fyi/issues/186)) ([282d4ca](https://github.com/vaam-apps/fyi/commit/282d4cafb4601c1bd4b1883d33e11c4a773cc7df))
* **deps:** bump actions/upload-artifact from 7.0.1 to 7.0.2 ([#185](https://github.com/vaam-apps/fyi/issues/185)) ([547c319](https://github.com/vaam-apps/fyi/commit/547c319c7518dc0fe784f5315057d14181bf1521))
* **deps:** bump docker/build-push-action from 7.3.0 to 7.4.0 ([#170](https://github.com/vaam-apps/fyi/issues/170)) ([e517229](https://github.com/vaam-apps/fyi/commit/e5172290b97a7f952ee59cc8a5aa96e79ca0e6b9))
* **deps:** bump docker/setup-buildx-action from 4.3.0 to 4.4.1 ([#169](https://github.com/vaam-apps/fyi/issues/169)) ([e2893a6](https://github.com/vaam-apps/fyi/commit/e2893a67f8b243d1594e3f06cac21bb1de9454eb))
* **deps:** bump docker/setup-qemu-action from 4.3.0 to 4.4.0 ([#166](https://github.com/vaam-apps/fyi/issues/166)) ([fe4140e](https://github.com/vaam-apps/fyi/commit/fe4140e66763bd93f5c1e1a42598d5ec71e137d4))
* **deps:** bump env_logger from 0.11.9 to 0.11.12 ([#192](https://github.com/vaam-apps/fyi/issues/192)) ([1257f57](https://github.com/vaam-apps/fyi/commit/1257f57a3da2bece9ec7d9d3852c23c9db85d861))
* **deps:** bump napi from 3.12.2 to 3.14.0 ([#183](https://github.com/vaam-apps/fyi/issues/183)) ([7f0d191](https://github.com/vaam-apps/fyi/commit/7f0d1915d4f6de6718f731b1bc425a5bc0bd4867))
* **deps:** bump napi-derive from 3.6.5 to 3.7.2 ([#195](https://github.com/vaam-apps/fyi/issues/195)) ([105994d](https://github.com/vaam-apps/fyi/commit/105994d20f709f186b6bc421d8e1130cde7ef2a2))
* **deps:** bump rand from 0.10.2 to 0.10.4 ([#197](https://github.com/vaam-apps/fyi/issues/197)) ([bfcca8b](https://github.com/vaam-apps/fyi/commit/bfcca8bde40daeb6fd2b0c40bbb0a3999caa4239))
* **deps:** bump super-linter/super-linter from 8.7.0 to 9.0.0 ([#184](https://github.com/vaam-apps/fyi/issues/184)) ([14e9f8b](https://github.com/vaam-apps/fyi/commit/14e9f8bcb518aa8e69399257eadcc97aa015ac32))
* **deps:** bump tempfile from 3.23.0 to 3.27.0 ([#140](https://github.com/vaam-apps/fyi/issues/140)) ([8b876e6](https://github.com/vaam-apps/fyi/commit/8b876e659482281b88bfd97ae4f481df73b1f078))
* **deps:** bump thiserror from 2.0.20 to 2.0.21 ([#171](https://github.com/vaam-apps/fyi/issues/171)) ([732b2a6](https://github.com/vaam-apps/fyi/commit/732b2a6784fbc50436f9a3237edefc4743c142e0))
* **deps:** bump tokio from 1.53.1 to 1.54.1 ([#196](https://github.com/vaam-apps/fyi/issues/196)) ([be23c92](https://github.com/vaam-apps/fyi/commit/be23c92909d2aadde07568e6fd694b2d9dac55d9))
* **deps:** bump tower-http from 0.7.0 to 0.7.1 ([#144](https://github.com/vaam-apps/fyi/issues/144)) ([5b17ffc](https://github.com/vaam-apps/fyi/commit/5b17ffcdcdf69ed835a2473a365965321b7f9437))
* **deps:** bump uuid from 1.26.0 to 1.29.3 ([#194](https://github.com/vaam-apps/fyi/issues/194)) ([7c987ff](https://github.com/vaam-apps/fyi/commit/7c987ff3b3824d013053a126e2073d59808fa8a8))
* **deps:** bump vaam-apps/.github/.github/workflows/issue-governance.yml ([3c06810](https://github.com/vaam-apps/fyi/commit/3c068103e3d332e79232aaa7bc609ff2df384c41))
* **deps:** bump vaam-apps/.github/.github/workflows/issue-governance.yml from 01d7a15ee827152447d3b3b7031fdc8a02d98dd7 to 613f114e54197f20f70676d1d6334f71c98362aa ([#177](https://github.com/vaam-apps/fyi/issues/177)) ([3c06810](https://github.com/vaam-apps/fyi/commit/3c068103e3d332e79232aaa7bc609ff2df384c41))
* **deps:** bump vaam-apps/.github/.github/workflows/lint.yml ([74eb376](https://github.com/vaam-apps/fyi/commit/74eb3769ffc0a31e55f243f8859b13b77be3e71b))
* **deps:** bump vaam-apps/.github/.github/workflows/lint.yml from 01d7a15ee827152447d3b3b7031fdc8a02d98dd7 to 613f114e54197f20f70676d1d6334f71c98362aa ([#178](https://github.com/vaam-apps/fyi/issues/178)) ([74eb376](https://github.com/vaam-apps/fyi/commit/74eb3769ffc0a31e55f243f8859b13b77be3e71b))
* **deps:** bump vaam-apps/.github/.github/workflows/sast.yml ([ad35249](https://github.com/vaam-apps/fyi/commit/ad35249989e3167a953170e381575455c040b4b0))
* **deps:** bump vaam-apps/.github/.github/workflows/sast.yml from 01d7a15ee827152447d3b3b7031fdc8a02d98dd7 to 613f114e54197f20f70676d1d6334f71c98362aa ([#175](https://github.com/vaam-apps/fyi/issues/175)) ([ad35249](https://github.com/vaam-apps/fyi/commit/ad35249989e3167a953170e381575455c040b4b0))
* **deps:** bump vaam-apps/.github/.github/workflows/trivy.yml ([17c1872](https://github.com/vaam-apps/fyi/commit/17c1872d52b610611de32ed10a321e90e188386c))
* **deps:** bump vaam-apps/.github/.github/workflows/trivy.yml from 01d7a15ee827152447d3b3b7031fdc8a02d98dd7 to 613f114e54197f20f70676d1d6334f71c98362aa ([#172](https://github.com/vaam-apps/fyi/issues/172)) ([17c1872](https://github.com/vaam-apps/fyi/commit/17c1872d52b610611de32ed10a321e90e188386c))

## [1.0.2](https://github.com/vaam-apps/fyi/compare/v1.0.1...v1.0.2) (2026-09-21)


### Bug Fixes

* **charts:** point both charts at the vaam-apps image packages ([#160](https://github.com/vaam-apps/fyi/issues/160)) ([42509ee](https://github.com/vaam-apps/fyi/commit/42509eecba01e28189a78ee402f06970cf45627b))
* **ci:** publish Helm charts to GHCR via OCI ([#159](https://github.com/vaam-apps/fyi/issues/159)) ([1ad9bd7](https://github.com/vaam-apps/fyi/commit/1ad9bd775a3ec11776f6489949b504825d880373))
* **ci:** scan the default branch on push, not just pull_request ([#157](https://github.com/vaam-apps/fyi/issues/157)) ([b93defd](https://github.com/vaam-apps/fyi/commit/b93defd65dededdb12abe04063f887f6bd844564))

## [1.0.1](https://github.com/vaam-apps/fyi/compare/v1.0.0...v1.0.1) (2026-09-19)


### Bug Fixes

* **ci:** stop pushing container images to the stale vymalo namespace ([#152](https://github.com/vaam-apps/fyi/issues/152)) ([7dba545](https://github.com/vaam-apps/fyi/commit/7dba545c06f1993ea2e920bb7b07d975ac369f23))
* **deps:** bump quinn-proto to 0.11.14 for CVE-2026-31812 ([#148](https://github.com/vaam-apps/fyi/issues/148)) ([914411f](https://github.com/vaam-apps/fyi/commit/914411fc3530dffcc58405409160861836c45bf1))
* **deps:** bump quinn-proto to 0.11.15 for GHSA-4w2j-m93h-cj5j ([#153](https://github.com/vaam-apps/fyi/issues/153)) ([8c6db44](https://github.com/vaam-apps/fyi/commit/8c6db44357442f06bdeb6fc84c5e145ef6682f33))
* **deps:** clear cargo-deny advisories backlog (7 vulnerabilities) ([#150](https://github.com/vaam-apps/fyi/issues/150)) ([e0ade72](https://github.com/vaam-apps/fyi/commit/e0ade7210e90d1d0affe326bf870fda47182a533))
* **release:** skip-github-release meant no tag would ever be created ([#156](https://github.com/vaam-apps/fyi/issues/156)) ([bac9bef](https://github.com/vaam-apps/fyi/commit/bac9bef9b89feb8d3bc0849bdc16ce8845d31f4c))
* unbreak main — rand 0.10 API move and napi runtime/derive skew ([#149](https://github.com/vaam-apps/fyi/issues/149)) ([3a8a671](https://github.com/vaam-apps/fyi/commit/3a8a6716d998789bce2254a56adfa766c5b2137f))


### Documentation

* add CLAUDE.md with build commands and architecture guide ([1bec928](https://github.com/vaam-apps/fyi/commit/1bec928e51f179285e438d0f292b78399b4fbd2b))
* make AGENTS.md a symlink to CLAUDE.md ([6496480](https://github.com/vaam-apps/fyi/commit/6496480b13710d7c45f9bf897082148332c21f8f))


### Continuous Integration

* adopt org-wide SAST, lint, Trivy and issue governance ([#147](https://github.com/vaam-apps/fyi/issues/147)) ([4df48e4](https://github.com/vaam-apps/fyi/commit/4df48e4949c7dc4f695cab99e312757c1e648ba4))
* adopt release-please for automated version bumps and releases ([#154](https://github.com/vaam-apps/fyi/issues/154)) ([54b003b](https://github.com/vaam-apps/fyi/commit/54b003bec4f72c16d72afcddd4ac3304c59421ef))
* pin unpinned GitHub Actions and fix stale version comments ([#151](https://github.com/vaam-apps/fyi/issues/151)) ([e94886f](https://github.com/vaam-apps/fyi/commit/e94886f78bc8e74ec698a3d6dbd1431ba5e615bf))
* re-pin org reusable workflows for the MD024 changelog fix ([abe5f3b](https://github.com/vaam-apps/fyi/commit/abe5f3b1ce43ff832e1cbb93ae84f3387a6f25e1))
* re-pin org reusable workflows for the MD024 changelog fix ([3e7d6e1](https://github.com/vaam-apps/fyi/commit/3e7d6e149f410658e4ea7b02e30da9aa9eda4e22))


### Chores

* **deps:** bump actions-rust-lang/setup-rust-toolchain ([#127](https://github.com/vaam-apps/fyi/issues/127)) ([69fe292](https://github.com/vaam-apps/fyi/commit/69fe292d9d7d3c5d765cc6de885145dd5608b6d0))
* **deps:** bump actions-rust-lang/setup-rust-toolchain ([#69](https://github.com/vaam-apps/fyi/issues/69)) ([d177b98](https://github.com/vaam-apps/fyi/commit/d177b981fb5ae5c97d7d9ee84cd47430dda465bc))
* **deps:** bump actions-rust-lang/setup-rust-toolchain ([#95](https://github.com/vaam-apps/fyi/issues/95)) ([267fd58](https://github.com/vaam-apps/fyi/commit/267fd58f10ee9e162ef91a4da36a963e1c50f2f7))
* **deps:** bump actions/checkout from 5.0.0 to 6.0.1 ([#5](https://github.com/vaam-apps/fyi/issues/5)) ([86980f1](https://github.com/vaam-apps/fyi/commit/86980f1c184b8b8f79ec88b4c6e6b203836ea934))
* **deps:** bump actions/checkout from 6.0.1 to 6.0.2 ([#41](https://github.com/vaam-apps/fyi/issues/41)) ([d2b7dc5](https://github.com/vaam-apps/fyi/commit/d2b7dc562aa36742211bdd0a060fb6b0d2c3cc61))
* **deps:** bump actions/checkout from 6.0.2 to 7.0.1 ([#119](https://github.com/vaam-apps/fyi/issues/119)) ([9f6eccb](https://github.com/vaam-apps/fyi/commit/9f6eccb2a68cc3e29ed62f4ae7307efe6a31a5fa))
* **deps:** bump actions/download-artifact from 6.0.0 to 7.0.0 ([#21](https://github.com/vaam-apps/fyi/issues/21)) ([88f9cdc](https://github.com/vaam-apps/fyi/commit/88f9cdc034ba77358a60a1f6e3030288bff98443))
* **deps:** bump actions/download-artifact from 7.0.0 to 8.0.1 ([#68](https://github.com/vaam-apps/fyi/issues/68)) ([2ebec4f](https://github.com/vaam-apps/fyi/commit/2ebec4f0463060edb8e3975cfb60ec2bbf0ce811))
* **deps:** bump actions/setup-python from 5 to 6 ([#4](https://github.com/vaam-apps/fyi/issues/4)) ([11040a4](https://github.com/vaam-apps/fyi/commit/11040a4f74442846b412cec6ed26ae966c1938d8))
* **deps:** bump actions/setup-python from 6 to 7 ([#109](https://github.com/vaam-apps/fyi/issues/109)) ([304b58e](https://github.com/vaam-apps/fyi/commit/304b58ebbf9011f0db1f3b58b525c7a184003219))
* **deps:** bump actions/upload-artifact from 5.0.0 to 6.0.0 ([#20](https://github.com/vaam-apps/fyi/issues/20)) ([645e896](https://github.com/vaam-apps/fyi/commit/645e8963cb24d46ad14214d7977f338eb9600f98))
* **deps:** bump actions/upload-artifact from 6.0.0 to 7.0.0 ([#60](https://github.com/vaam-apps/fyi/issues/60)) ([c0264a2](https://github.com/vaam-apps/fyi/commit/c0264a2e76e159b4bf53a58ee08548bfd1a06549))
* **deps:** bump actions/upload-artifact from 7.0.0 to 7.0.1 ([#120](https://github.com/vaam-apps/fyi/issues/120)) ([a52c529](https://github.com/vaam-apps/fyi/commit/a52c5297744fe91021378b322ed4ec97bf861ac0))
* **deps:** bump aquasecurity/trivy-action from 0.33.1 to 0.35.0 ([#65](https://github.com/vaam-apps/fyi/issues/65)) ([89c292a](https://github.com/vaam-apps/fyi/commit/89c292a3434b7aa6843e02cabbbe07f6ec5f76f8))
* **deps:** bump aquasecurity/trivy-action from 0.35.0 to 0.36.0 ([#76](https://github.com/vaam-apps/fyi/issues/76)) ([256aa82](https://github.com/vaam-apps/fyi/commit/256aa82d5cdbf17b388c46e9a3878aa7b8c257bd))
* **deps:** bump async-trait from 0.1.89 to 0.1.92 ([#114](https://github.com/vaam-apps/fyi/issues/114)) ([c19629b](https://github.com/vaam-apps/fyi/commit/c19629b013b55d783c88e6574d75ef1f2db54c07))
* **deps:** bump AsZc/change-string-case-action from 6 to 8 ([#84](https://github.com/vaam-apps/fyi/issues/84)) ([e46490b](https://github.com/vaam-apps/fyi/commit/e46490b831ae45479a47240792691e7a7d781968))
* **deps:** bump axum from 0.8.7 to 0.8.8 ([#28](https://github.com/vaam-apps/fyi/issues/28)) ([cfcfc25](https://github.com/vaam-apps/fyi/commit/cfcfc25a0194b414b05ab79ccf6266f2b2ea1ed6))
* **deps:** bump axum from 0.8.8 to 0.8.9 ([#111](https://github.com/vaam-apps/fyi/issues/111)) ([548c349](https://github.com/vaam-apps/fyi/commit/548c349f73d530b5fb52fd78bcfcb00fe2aedec4))
* **deps:** bump axum-prometheus from 0.10.0 to 0.10.1 ([#121](https://github.com/vaam-apps/fyi/issues/121)) ([8a8ee02](https://github.com/vaam-apps/fyi/commit/8a8ee0267e6ae26497758d7f27f67cfc3425a759))
* **deps:** bump axum-prometheus from 0.9.0 to 0.10.0 ([#31](https://github.com/vaam-apps/fyi/issues/31)) ([1659ebf](https://github.com/vaam-apps/fyi/commit/1659ebffb4e37cac1924219e4e243d5f657fa059))
* **deps:** bump azure/setup-helm from 4.3.1 to 5.0.1 ([#93](https://github.com/vaam-apps/fyi/issues/93)) ([af6ce62](https://github.com/vaam-apps/fyi/commit/af6ce62c450a5e8765391867d5b8026e415ea8c4))
* **deps:** bump chrono from 0.4.41 to 0.4.42 ([#11](https://github.com/vaam-apps/fyi/issues/11)) ([f368185](https://github.com/vaam-apps/fyi/commit/f3681859ad0306d1a84c46b194990e62b04bbff8))
* **deps:** bump chrono from 0.4.42 to 0.4.45 ([#96](https://github.com/vaam-apps/fyi/issues/96)) ([8c33360](https://github.com/vaam-apps/fyi/commit/8c33360078573c7e97923b9abe994a20b94a049c))
* **deps:** bump clap from 4.5.47 to 4.5.53 ([#16](https://github.com/vaam-apps/fyi/issues/16)) ([7627181](https://github.com/vaam-apps/fyi/commit/76271817810640458e1a1f22271b82e03d933c60))
* **deps:** bump clap from 4.5.53 to 4.5.54 ([#34](https://github.com/vaam-apps/fyi/issues/34)) ([38f4602](https://github.com/vaam-apps/fyi/commit/38f460266e3c52d6640240c9b1ac9c4a8b69c2c4))
* **deps:** bump clap from 4.5.54 to 4.5.58 ([#54](https://github.com/vaam-apps/fyi/issues/54)) ([6506c56](https://github.com/vaam-apps/fyi/commit/6506c5614d74456da4135aae109e21428be8d18d))
* **deps:** bump clap from 4.5.58 to 4.5.60 ([#102](https://github.com/vaam-apps/fyi/issues/102)) ([961703f](https://github.com/vaam-apps/fyi/commit/961703f99c89de91b93bcd0875ccf4659c0de84b))
* **deps:** bump docker/build-push-action from 6.18.0 to 7.0.0 ([#66](https://github.com/vaam-apps/fyi/issues/66)) ([71fc027](https://github.com/vaam-apps/fyi/commit/71fc027ce7ef766c2d4fe2180741ac4c1d2c14c9))
* **deps:** bump docker/build-push-action from 7.0.0 to 7.3.0 ([#97](https://github.com/vaam-apps/fyi/issues/97)) ([e94ea48](https://github.com/vaam-apps/fyi/commit/e94ea48be744ecb545ff219620496a0323e0bcf8))
* **deps:** bump docker/login-action from 3.6.0 to 3.7.0 ([#43](https://github.com/vaam-apps/fyi/issues/43)) ([d592ad3](https://github.com/vaam-apps/fyi/commit/d592ad3c23b93b184cc17b62a8e9a8b2b6c1cab0))
* **deps:** bump docker/login-action from 3.7.0 to 4.0.0 ([#63](https://github.com/vaam-apps/fyi/issues/63)) ([efb59aa](https://github.com/vaam-apps/fyi/commit/efb59aa077f11d66c39d5568201149c556e84de9))
* **deps:** bump docker/login-action from 4.0.0 to 4.6.0 ([#101](https://github.com/vaam-apps/fyi/issues/101)) ([f8a579a](https://github.com/vaam-apps/fyi/commit/f8a579a9dd4833836b9caed4d5e49e1717953874))
* **deps:** bump docker/metadata-action from 5.10.0 to 6.0.0 ([#64](https://github.com/vaam-apps/fyi/issues/64)) ([5d90643](https://github.com/vaam-apps/fyi/commit/5d90643e09c3c269f78576fc65de8f293e5f7f5b))
* **deps:** bump docker/metadata-action from 5.9.0 to 5.10.0 ([#8](https://github.com/vaam-apps/fyi/issues/8)) ([f756549](https://github.com/vaam-apps/fyi/commit/f7565499151051382230d64398693eab638f8f21))
* **deps:** bump docker/metadata-action from 6.0.0 to 6.2.0 ([#112](https://github.com/vaam-apps/fyi/issues/112)) ([d9b112d](https://github.com/vaam-apps/fyi/commit/d9b112d0af0a1f41ab15c3e917e4bb6034249a3c))
* **deps:** bump docker/setup-buildx-action from 3.11.1 to 3.12.0 ([#26](https://github.com/vaam-apps/fyi/issues/26)) ([3c56420](https://github.com/vaam-apps/fyi/commit/3c5642081b45ec95a22c2ad8be3749acadbae1e3))
* **deps:** bump docker/setup-buildx-action from 3.12.0 to 4.0.0 ([#62](https://github.com/vaam-apps/fyi/issues/62)) ([8ef9b89](https://github.com/vaam-apps/fyi/commit/8ef9b89a8a5d6aa1d11fe4b6fa008d7b38ca653a))
* **deps:** bump docker/setup-buildx-action from 4.0.0 to 4.3.0 ([#113](https://github.com/vaam-apps/fyi/issues/113)) ([cdbdd79](https://github.com/vaam-apps/fyi/commit/cdbdd796952523263b06969a9cf6c3faf7729f0e))
* **deps:** bump docker/setup-qemu-action from 3.7.0 to 4.0.0 ([#61](https://github.com/vaam-apps/fyi/issues/61)) ([6ad5d43](https://github.com/vaam-apps/fyi/commit/6ad5d4329478ee491791e91fb8a85af786f54341))
* **deps:** bump docker/setup-qemu-action from 4.0.0 to 4.2.0 ([#100](https://github.com/vaam-apps/fyi/issues/100)) ([fab677a](https://github.com/vaam-apps/fyi/commit/fab677af1ca97847c550bcc4bc59191f201d367d))
* **deps:** bump docker/setup-qemu-action from 4.2.0 to 4.3.0 ([#126](https://github.com/vaam-apps/fyi/issues/126)) ([38aba18](https://github.com/vaam-apps/fyi/commit/38aba185acaf1eb3bdb166a4a1241587269da0a2))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.13 to 2.0.14 ([#7](https://github.com/vaam-apps/fyi/issues/7)) ([e76db0c](https://github.com/vaam-apps/fyi/commit/e76db0c33acf6a3fb3cab265f50c0f4116dbead1))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.14 to 2.0.15 ([#36](https://github.com/vaam-apps/fyi/issues/36)) ([df0cc1e](https://github.com/vaam-apps/fyi/commit/df0cc1ece7bf4846397061f7c5ffa5d0cd8df883))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.15 to 2.1.1 ([#116](https://github.com/vaam-apps/fyi/issues/116)) ([bdd5688](https://github.com/vaam-apps/fyi/commit/bdd5688a7ff165c01979d02a525ad5778e4e1ce4))
* **deps:** bump env_logger from 0.11.8 to 0.11.9 ([#49](https://github.com/vaam-apps/fyi/issues/49)) ([0bab2ee](https://github.com/vaam-apps/fyi/commit/0bab2eeb550e37e697a5f62a8fb473fc7cab51e8))
* **deps:** bump houseabsolute/actions-rust-cross ([#24](https://github.com/vaam-apps/fyi/issues/24)) ([07f6990](https://github.com/vaam-apps/fyi/commit/07f69908752b5e39c6d27f5ac82685ce70620071))
* **deps:** bump houseabsolute/actions-rust-cross ([#67](https://github.com/vaam-apps/fyi/issues/67)) ([f1a3ddc](https://github.com/vaam-apps/fyi/commit/f1a3ddcfe929c919f0d3ea1b8c53ab722a312e4b))
* **deps:** bump houseabsolute/actions-rust-cross ([#94](https://github.com/vaam-apps/fyi/issues/94)) ([35c6094](https://github.com/vaam-apps/fyi/commit/35c609400f22e3c7799c70584027c71ffdf05400))
* **deps:** bump log from 0.4.28 to 0.4.29 ([#15](https://github.com/vaam-apps/fyi/issues/15)) ([4130750](https://github.com/vaam-apps/fyi/commit/41307506606b5e8037b2e849a3832d502d55eead))
* **deps:** bump log from 0.4.29 to 0.4.34 ([#108](https://github.com/vaam-apps/fyi/issues/108)) ([3ab17e6](https://github.com/vaam-apps/fyi/commit/3ab17e69be5de2385817aea6d9a9c82ff2e9da29))
* **deps:** bump metrics from 0.24.3 to 0.24.6 ([#78](https://github.com/vaam-apps/fyi/issues/78)) ([86a874e](https://github.com/vaam-apps/fyi/commit/86a874ec14d0ac5fb2e286f6021fc7dfb2abb994))
* **deps:** bump mimalloc from 0.1.48 to 0.1.52 ([#98](https://github.com/vaam-apps/fyi/issues/98)) ([00e824e](https://github.com/vaam-apps/fyi/commit/00e824e2ca7ae299d434d482928e219942fd00cf))
* **deps:** bump napi from 3.6.1 to 3.8.2 ([#37](https://github.com/vaam-apps/fyi/issues/37)) ([531afa1](https://github.com/vaam-apps/fyi/commit/531afa18c8642c84368f005cc0921600e5e14321))
* **deps:** bump napi from 3.8.2 to 3.8.3 ([#46](https://github.com/vaam-apps/fyi/issues/46)) ([ea5739c](https://github.com/vaam-apps/fyi/commit/ea5739c2f8188c1678847cde56d4e9fbba726e2b))
* **deps:** bump napi from 3.8.3 to 3.8.6 ([#90](https://github.com/vaam-apps/fyi/issues/90)) ([a12b52f](https://github.com/vaam-apps/fyi/commit/a12b52f42c810e1e2117578b042e0c02a80a5201))
* **deps:** bump napi-build from 2.3.1 to 2.4.1 ([#117](https://github.com/vaam-apps/fyi/issues/117)) ([d695eb7](https://github.com/vaam-apps/fyi/commit/d695eb7b5e468bd8d2b2caff68456ffc80bd646c))
* **deps:** bump napi-derive from 3.4.0 to 3.5.1 ([#38](https://github.com/vaam-apps/fyi/issues/38)) ([5d0316a](https://github.com/vaam-apps/fyi/commit/5d0316a7cbcb9ce904e17d50910f4c1116abe064))
* **deps:** bump napi-derive from 3.5.1 to 3.5.2 ([#53](https://github.com/vaam-apps/fyi/issues/53)) ([3983dfd](https://github.com/vaam-apps/fyi/commit/3983dfd03b367bd0d6e031c9777d7e624f26c298))
* **deps:** bump napi-derive from 3.5.2 to 3.6.4 ([#115](https://github.com/vaam-apps/fyi/issues/115)) ([f8fbb8b](https://github.com/vaam-apps/fyi/commit/f8fbb8b71c5bb7bcd71c8b38e8efcbd0b4e34abb))
* **deps:** bump once_cell from 1.21.3 to 1.21.4 ([#89](https://github.com/vaam-apps/fyi/issues/89)) ([e8a7f19](https://github.com/vaam-apps/fyi/commit/e8a7f199161ac22f9dd8b061260098e78da49ead))
* **deps:** bump rand from 0.10.0 to 0.10.2 ([#105](https://github.com/vaam-apps/fyi/issues/105)) ([265b458](https://github.com/vaam-apps/fyi/commit/265b458d3757f20d3d4e38f25e2232ef4923c01b))
* **deps:** bump rand from 0.9.2 to 0.10.0 ([#48](https://github.com/vaam-apps/fyi/issues/48)) ([4916c8a](https://github.com/vaam-apps/fyi/commit/4916c8ad9d35a6b4de0e40e231048b3bd54cffd2))
* **deps:** bump reqwest from 0.12.23 to 0.12.24 ([#13](https://github.com/vaam-apps/fyi/issues/13)) ([5bcc1ff](https://github.com/vaam-apps/fyi/commit/5bcc1ff518e7108974afdffd5a26a64cd11060df))
* **deps:** bump reqwest from 0.12.24 to 0.12.28 ([#56](https://github.com/vaam-apps/fyi/issues/56)) ([b1d440b](https://github.com/vaam-apps/fyi/commit/b1d440be13975bcdb3695a52acffe3ce72fa8e1a))
* **deps:** bump serde from 1.0.228 to 1.0.229 ([#125](https://github.com/vaam-apps/fyi/issues/125)) ([2df4ab6](https://github.com/vaam-apps/fyi/commit/2df4ab65ccae3f01b459dca8a2b52f1289278f0e))
* **deps:** bump serde_json from 1.0.145 to 1.0.149 ([#39](https://github.com/vaam-apps/fyi/issues/39)) ([ed8b4f0](https://github.com/vaam-apps/fyi/commit/ed8b4f00d960eddd86405e7f8bb3046052a56a53))
* **deps:** bump serde_json from 1.0.149 to 1.0.151 ([#104](https://github.com/vaam-apps/fyi/issues/104)) ([89d00d4](https://github.com/vaam-apps/fyi/commit/89d00d400c6957161acef1b9e833753dbd2043e9))
* **deps:** bump sigstore/cosign-installer from 4.0.0 to 4.1.2 ([#107](https://github.com/vaam-apps/fyi/issues/107)) ([905cae8](https://github.com/vaam-apps/fyi/commit/905cae8fbf6158dc9d0b0187333715434159d9b5))
* **deps:** bump softprops/action-gh-release from 2.4.2 to 2.5.0 ([#6](https://github.com/vaam-apps/fyi/issues/6)) ([e16a066](https://github.com/vaam-apps/fyi/commit/e16a0664c114d4569f1808e0f30fcf90a97f061a))
* **deps:** bump softprops/action-gh-release from 2.5.0 to 3.0.2 ([#99](https://github.com/vaam-apps/fyi/issues/99)) ([fca6c6e](https://github.com/vaam-apps/fyi/commit/fca6c6e86c1cc9be92388c8bde84a7b1cb793597))
* **deps:** bump softprops/action-gh-release from 3.0.2 to 3.0.3 ([#124](https://github.com/vaam-apps/fyi/issues/124)) ([c529b3f](https://github.com/vaam-apps/fyi/commit/c529b3f7f872d31ee8dede95b5ffa2b70cf053ba))
* **deps:** bump super-linter/super-linter from 8.2.1 to 8.3.0 ([#10](https://github.com/vaam-apps/fyi/issues/10)) ([46ff587](https://github.com/vaam-apps/fyi/commit/46ff5871d7e6df3d82e1dc82c697f11466faa2cb))
* **deps:** bump super-linter/super-linter from 8.3.0 to 8.5.0 ([#44](https://github.com/vaam-apps/fyi/issues/44)) ([8ef8977](https://github.com/vaam-apps/fyi/commit/8ef8977d0f1dfbd531ddd4123ecf220f998a9b51))
* **deps:** bump super-linter/super-linter from 8.5.0 to 8.7.0 ([#103](https://github.com/vaam-apps/fyi/issues/103)) ([f40f080](https://github.com/vaam-apps/fyi/commit/f40f08027afcec48d62240f40eb90170ba6b10cc))
* **deps:** bump thiserror from 2.0.17 to 2.0.18 ([#40](https://github.com/vaam-apps/fyi/issues/40)) ([01b2ecc](https://github.com/vaam-apps/fyi/commit/01b2ecc26fc369309d7468af1de48d644982957a))
* **deps:** bump thiserror from 2.0.18 to 2.0.20 ([#118](https://github.com/vaam-apps/fyi/issues/118)) ([9e8c6ab](https://github.com/vaam-apps/fyi/commit/9e8c6ab0dc6ab045a657741243da2a2dffa78663))
* **deps:** bump tokio from 1.47.1 to 1.48.0 ([#12](https://github.com/vaam-apps/fyi/issues/12)) ([7fbfa51](https://github.com/vaam-apps/fyi/commit/7fbfa515f26360b5b0c1fb25bbd2ad29e2487ec7))
* **deps:** bump tokio from 1.48.0 to 1.49.0 ([#32](https://github.com/vaam-apps/fyi/issues/32)) ([44386ce](https://github.com/vaam-apps/fyi/commit/44386ce9119a531bc06c581da40de36181fba1db))
* **deps:** bump tokio from 1.49.0 to 1.50.0 ([#122](https://github.com/vaam-apps/fyi/issues/122)) ([12a7e32](https://github.com/vaam-apps/fyi/commit/12a7e32064242e98195b1792d05f38c4d1e2ffba))
* **deps:** bump tower from 0.5.2 to 0.5.3 ([#51](https://github.com/vaam-apps/fyi/issues/51)) ([d21ee21](https://github.com/vaam-apps/fyi/commit/d21ee211e5639db7758a3e17b6d7b93093de2f9c))
* **deps:** bump tower-http from 0.6.6 to 0.6.8 ([#19](https://github.com/vaam-apps/fyi/issues/19)) ([00576eb](https://github.com/vaam-apps/fyi/commit/00576eb2eaaba3a51851a1f596df8040e1eb04e0))
* **deps:** bump tower-http from 0.6.8 to 0.7.0 ([#106](https://github.com/vaam-apps/fyi/issues/106)) ([e03ab41](https://github.com/vaam-apps/fyi/commit/e03ab41efcf72ed97d25c94faee7f98b2109fcd6))
* **deps:** bump tracing from 0.1.41 to 0.1.44 ([#22](https://github.com/vaam-apps/fyi/issues/22)) ([53b86c3](https://github.com/vaam-apps/fyi/commit/53b86c3f4162c2c9c1321d719b1447cf31bf56bc))
* **deps:** bump tracing-subscriber from 0.3.20 to 0.3.23 ([#91](https://github.com/vaam-apps/fyi/issues/91)) ([f4556e8](https://github.com/vaam-apps/fyi/commit/f4556e8bb79969cccb83048dce552b7bf9d35ae3))
* **deps:** bump uuid from 1.19.0 to 1.23.2 ([#92](https://github.com/vaam-apps/fyi/issues/92)) ([18c21ef](https://github.com/vaam-apps/fyi/commit/18c21ef1e89005cc1bc24febba0e95fea87dc805))
* **deps:** bump uuid from 1.23.2 to 1.26.0 ([#123](https://github.com/vaam-apps/fyi/issues/123)) ([2387d54](https://github.com/vaam-apps/fyi/commit/2387d543bb28013c63059392568ed013c3ccb5f5))
* dual app ([#3](https://github.com/vaam-apps/fyi/issues/3)) ([57e573d](https://github.com/vaam-apps/fyi/commit/57e573d3a90daaf9e763cd72dbe52c3baf1a8134))
* scaffold turborepo workspace ([10d2669](https://github.com/vaam-apps/fyi/commit/10d26690559c6d960da09f20e997e7540d91be7c))
* scaffold turborepo workspace ([f57cda5](https://github.com/vaam-apps/fyi/commit/f57cda52f11433ada5c8eeae475ba71b5c755202))
