# Changelog

## [0.1.0] - 2026-12-04

### Features

- add dual-platform Android/iOS adapters, BYOI Remote Mac Agent, MCP server, and PoC Control UI ([d976b67](https://github.com/ThanhNguyxnOrg/MobiTether/commit/d976b673c30b4b88b8463f44f15c456e9c47fbad))
- add Repro & PoC Lab (.zip bundles, poc-report.md, auto-redaction, CLI, MCP, and Desktop UI) ([d252822](https://github.com/ThanhNguyxnOrg/MobiTether/commit/d252822db65e095cdba54ef2a0ec77f3bed62bdb))
- add Network & Chaos Lab (mitmproxy sidecar, Honest TLS Pinning, 1-click Chaos presets, HAR 1.2 export, CLI/MCP/UI) ([7a215a9](https://github.com/ThanhNguyxnOrg/MobiTether/commit/7a215a94134cf43ffa48e57061bfb1f47bfb30cb))
- redesign desktop workbench UI/UX with IDE shell, device stage, command palette, and triage studio ([4b6d466](https://github.com/ThanhNguyxnOrg/MobiTether/commit/4b6d466c8c95bae191dd6be953babeb2c467369a))
- add QA Intelligence (mobitether-oracle deterministic assertions, WCAG/HIG a11y audit, Recipe Studio, CLI/MCP/UI) ([cd9b54c](https://github.com/ThanhNguyxnOrg/MobiTether/commit/cd9b54c97e75d4424ea0fda7795f53dd66d75951))
- add Local REST API, official brand mark integration, CI/Release workflows, and MCP/CLI integration docs ([32b9ecc](https://github.com/ThanhNguyxnOrg/MobiTether/commit/32b9ecc72b8eaa70c3541dda1a3760c246804e7d))
- adopt official Midnight-Cyan-Violet theme, logo.png in desktop app, and theme.png hero banner in README ([710cbdc](https://github.com/ThanhNguyxnOrg/MobiTether/commit/710cbdc3ae6b99f6ffeafa6b9e0a9f6ca44e8f83))
- add E2E CLI/MCP & mitmproxy tests, motion demo MP4/GIF, MIT LICENSE, and flagship README ([56a7ea2](https://github.com/ThanhNguyxnOrg/MobiTether/commit/56a7ea220c88ccd91a94fc87eb79867170936b06))
- Tauri 2 icons & CSP bundle config, 1-click Proxy/HAR/Run-Recipe UI, remote iOS logs, constant-time auth, zero clippy warnings ([750ef67](https://github.com/ThanhNguyxnOrg/MobiTether/commit/750ef67a3f5d37450e3326732329051b83698d6e))
- add 1-click ADB reverse proxy, MCP Privacy Mode & mcp-config, Remote Mac screenshot/slim/install, Doctor quick-install pills, and Tauri installer release job ([6bb11dc](https://github.com/ThanhNguyxnOrg/MobiTether/commit/6bb11dc7c89f74684a3117f8ad535da083c14872))

### Bug Fixes and Performance

- remove placeholder preview and correct export path ([2878e8e](https://github.com/ThanhNguyxnOrg/MobiTether/commit/2878e8e4c707aeb630c87630cc7170cac0be11c2))
- add tokio time dependency to src-tauri for recipe WaitMs step ([f1bb60a](https://github.com/ThanhNguyxnOrg/MobiTether/commit/f1bb60aef6f03f28346a9799765f49dfbfa2fe7e))

### Other changes

- assets(branding): add standalone MobiTether mark ([c605999](https://github.com/ThanhNguyxnOrg/MobiTether/commit/c60599976c5d7af2328e007dffb3fb35a933e130))
- assets(branding): refine standalone mark vector ([f87f696](https://github.com/ThanhNguyxnOrg/MobiTether/commit/f87f696bc2fd6dde4698fa3343d270610a6e033c))
- assets(branding): add social preview banner ([7bece0a](https://github.com/ThanhNguyxnOrg/MobiTether/commit/7bece0a18bad0a673245ed9d5b769022877bc8dc))
- assets(branding): add MobiTether standalone mark ([5053b59](https://github.com/ThanhNguyxnOrg/MobiTether/commit/5053b598ddd5a554b16a7af57665724bf289e48e))
- Delete assets/branding/mark directory ([d9aa324](https://github.com/ThanhNguyxnOrg/MobiTether/commit/d9aa324ddb68b053108241dffbefabf5c1d0f794))
- Add logo and theme ([0e374f1](https://github.com/ThanhNguyxnOrg/MobiTether/commit/0e374f15fa35cbfca1c40c6178a79e081a449fc4))
- Add files via upload ([694287d](https://github.com/ThanhNguyxnOrg/MobiTether/commit/694287d792b35df43ed469180f356e8e36078b29))
- Delete assets/branding/README.md ([a5deac4](https://github.com/ThanhNguyxnOrg/MobiTether/commit/a5deac4199ffa963aeb17b70d9aee55da273eac1))
- assets(demo): include HD mobitether-demo.mp4 walkthrough video ([eb073e4](https://github.com/ThanhNguyxnOrg/MobiTether/commit/eb073e43ab46bfc755ff1c28a9cf0128f9d95026))
- chore: onboard ThanhNguyxnAgent PR event workflow [skip ci] ([92fec9d](https://github.com/ThanhNguyxnOrg/MobiTether/commit/92fec9d852c4ef3d845f50967384d7a46f0385ee))
- chore: onboard ThanhNguyxnAgent PR event workflow [skip ci] ([8db5172](https://github.com/ThanhNguyxnOrg/MobiTether/commit/8db517225e8d5a9aa93f5b1503f7e864fb815859))
- test(core,sidecars): adopt Capability Matrix contract tests, non-blocking async mitmproxy delay, and expanded addon tests ([8855650](https://github.com/ThanhNguyxnOrg/MobiTether/commit/8855650fc3e92a00141bb0a4884454e2a8fe4cee))
- ci: build and stage MobiTether controller release assets ([17c4887](https://github.com/ThanhNguyxnOrg/MobiTether/commit/17c48875c4bb504ba71d26e1d7ab4f701ed9de11))
- chore: sync managed Dependabot configuration ([b5b1790](https://github.com/ThanhNguyxnOrg/MobiTether/commit/b5b179017512411dcad3a9ec16a90ae2b80163bb))
- chore(deps): bump the github-actions group with 4 updates (#5) ([6eb1973](https://github.com/ThanhNguyxnOrg/MobiTether/commit/6eb197323d0572870610a49b46285cc2c924644f))
- build(deps): update zip requirement from 2.2 to 9.9 (#7) ([8c36aa1](https://github.com/ThanhNguyxnOrg/MobiTether/commit/8c36aa118b063c780419ee95897c49554bb9730e))
- build(deps-dev): bump typescript from 5.9.3 to 7.0.2 in /apps/desktop (#6) ([631388e](https://github.com/ThanhNguyxnOrg/MobiTether/commit/631388ea5a58a52c74405ece0be0de1159eb6238))
- chore: sync centrally managed CODEOWNERS ([27a1506](https://github.com/ThanhNguyxnOrg/MobiTether/commit/27a1506708d8ea7f56d4f292fdbf9f9c86a5cf07))

