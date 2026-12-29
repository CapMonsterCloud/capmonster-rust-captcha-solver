# Changelog

All notable changes to this crate are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow [SemVer](https://semver.org/)
(while the major version is 0, a breaking change bumps the **minor** number).

## [0.3.3]

### Added
- Optional `chlOptScript` parameter of the Cloudflare Challenge (token) task (`TurnstileChallengeToken::with_chl_opt_script`).

## [0.3.2]

### Added
- Documentation and usage example for the `poizon_3x2` recognition module of `ComplexImageTask`.

## [0.3.1]

### Changed
- Crate description and keywords on crates.io now list the full range of supported captcha types.

## [0.3.0]

### Added
- `SolvedTask` (`solution` and optional `cost` in USD from `getTaskResult`).

### Changed
- `TaskStatus::Ready` now carries a `SolvedTask`, and `solve_captcha` returns `SolvedTask` instead of the bare solution `Value`.

## [0.2.0]

### Added
- `FengkongCloudRequest` (`CustomTask`, class `fengkongcloud`).
- `ArCaptchaRequest` (`ArCaptchaTask`).
- `HeyTapRequest` (`CustomTask`, class `heytap`).
- `ProtonRequest` (`CustomTask`, class `proton`, proxy required).

## [0.1.2]

### Added
- Optional `min_score` (`minScore`, `0.1..=0.9`) for `RecaptchaV2EnterpriseRequest`.

## [0.1.1]

### Changed
- Documentation: README rewritten (feature overview, FAQ, responsible-use note); no code changes.

## [0.1.0]

### Added
- Async client: `createTask`, `getTaskResult`, `getBalance`, and `solve_captcha` with a per-type polling schedule.
- Typed requests: reCAPTCHA v2 / v2 Enterprise / v3 / v3 Enterprise, reCAPTCHA click and Recognition ComplexImageTask,
  FunCaptcha, GeeTest v3/v4, Turnstile (standard, Cloudflare Challenge, Waiting Room), Amazon WAF, Binance, MTCaptcha,
  Yidun, Prosopo, ImageToText, and CustomTask: DataDome, Imperva, TSPD, HUNT, Basilisk, TenDI, Alibaba, Friendly Captcha, Altcha.
- Local validation of requests before sending; secrets are masked in `Debug` output.
