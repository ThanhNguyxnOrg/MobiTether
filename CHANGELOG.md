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

## [0.2.0] - 2026-12-05

### Other changes

- Fix tag release builds and track Cargo lockfiles ([5d5e505](https://github.com/ThanhNguyxnOrg/MobiTether/commit/5d5e5053b7914992396add41b220f18d67b8b22d))
- Redesign the desktop workbench and harden evidence exports ([5c7278c](https://github.com/ThanhNguyxnOrg/MobiTether/commit/5c7278c904d046729971722acf31c885e773bcd8))
- Redact OAuth client secrets in captured evidence ([78e07fa](https://github.com/ThanhNguyxnOrg/MobiTether/commit/78e07fa2ac2ecbb1380248ac2361a89bfeec4d78))
- Mask complete credential values while preserving report delimiters ([340a219](https://github.com/ThanhNguyxnOrg/MobiTether/commit/340a2197e773986a4bd3bfb2e3e1844dbd3f2cbc))
- Keep masked numeric JSON values parseable ([d4b5500](https://github.com/ThanhNguyxnOrg/MobiTether/commit/d4b5500d0364cfb3f4530da39eecdf09cf47d6f5))
- Preserve partially completed reproduction evidence in exports ([ecdbac7](https://github.com/ThanhNguyxnOrg/MobiTether/commit/ecdbac78d68a6a28846dffe599897fb3395f7723))
- Keep workspace navigation scrollable on short screens ([da5d547](https://github.com/ThanhNguyxnOrg/MobiTether/commit/da5d54738292661ed964e1dd62d25a0b07950822))
- Distinguish browser report drafts from real ZIP exports ([a78b2cd](https://github.com/ThanhNguyxnOrg/MobiTether/commit/a78b2cd33df0a754c22ccac0912186c14d61d9d3))
- Separate raw credential redaction from Markdown rendering ([01c3f08](https://github.com/ThanhNguyxnOrg/MobiTether/commit/01c3f08a47459860fb84a216a7742499b28970e7))
- Redact structured log messages without corrupting JSON escapes ([38c38e5](https://github.com/ThanhNguyxnOrg/MobiTether/commit/38c38e5b68644cdc4c835258fb3b54d6c3e10169))
- Mask report credentials before escaping prose formatting ([c6f2ce0](https://github.com/ThanhNguyxnOrg/MobiTether/commit/c6f2ce0d4bde43d326492efe49071e06f2d2ff02))
- Preserve JSON evidence verbatim outside masked credential spans ([45d3281](https://github.com/ThanhNguyxnOrg/MobiTether/commit/45d3281a13f3e741cd9328b41c58b0cc821881cd))
- Label browser command-palette report previews accurately ([ae8f574](https://github.com/ThanhNguyxnOrg/MobiTether/commit/ae8f574663a6de7356cedaa13d1fc8feea1cd7fd))
- Scrub credential prefixes before masked inline headers ([c9e126e](https://github.com/ThanhNguyxnOrg/MobiTether/commit/c9e126edda90966c9e749dcaeb70c3d1904195de))
- Keep multi-line reproduction steps inside their timeline cells ([c444a25](https://github.com/ThanhNguyxnOrg/MobiTether/commit/c444a2513d1ac6e545f00aaf0fef3cf2370ff74f))
- Render timeline cells without Markdown escape ambiguity ([d13e944](https://github.com/ThanhNguyxnOrg/MobiTether/commit/d13e9442e9b7b42b6432029186c28f6c0b92b4a2))
- Keep narrow-screen controls and workspace navigation reachable ([e293894](https://github.com/ThanhNguyxnOrg/MobiTether/commit/e2938940db1a040f7cf8ca75962829858c854d75))
- Keep command wildcards literal in rendered timeline steps ([61cf8b6](https://github.com/ThanhNguyxnOrg/MobiTether/commit/61cf8b6e1e98c1b1243af1da72ef9c66e494d1f1))
- Keep credential fixture values out of assertion diagnostics ([6de6f3d](https://github.com/ThanhNguyxnOrg/MobiTether/commit/6de6f3df6500d4d7301433aaeb727634006e3022))
- docs: refresh README demo for the redesigned workbench ([223ea0c](https://github.com/ThanhNguyxnOrg/MobiTether/commit/223ea0c9d75c96887e23a78d7500b93c6cec0e4a))
- docs: show the Workbench preview at the top of the README ([d93e902](https://github.com/ThanhNguyxnOrg/MobiTether/commit/d93e9026db67a851393c3e758a8ef3cf13843ed7))

## [0.2.1] - 2026-12-07

### Bug Fixes and Performance

- fail closed on incomplete oracle evidence and clarify MCP contracts ([2a08bc4](https://github.com/ThanhNguyxnOrg/MobiTether/commit/2a08bc47fb96fe9ee3669f863c6b2bba0ad48456))
- align desktop oracle verdicts and tighten CI and evidence documentation ([568a600](https://github.com/ThanhNguyxnOrg/MobiTether/commit/568a6004b77000a7bae75efe2c984d93adc7d740))
- align TrafficUrlSeen matching, inconclusive UI, null MCP logs, and CI docs ([122a69d](https://github.com/ThanhNguyxnOrg/MobiTether/commit/122a69d3c9ecfd17792b9a61569207894b207b70))

## [0.2.2] - 2026-12-10

### Other changes

- build(deps): bump serde_json from 1.0.154 to 1.0.156 (#18) ([c85f906](https://github.com/ThanhNguyxnOrg/MobiTether/commit/c85f906bc1b390841bac1c48c563d0211648bb16))
- build(deps): bump serde_json in /apps/desktop/src-tauri (#19) ([3c8e03e](https://github.com/ThanhNguyxnOrg/MobiTether/commit/3c8e03e56936e94a7bf90af02947e0501d053a9d))
- build(deps): bump lucide-react from 0.475.0 to 1.88.0 in /apps/desktop (#20) ([0020474](https://github.com/ThanhNguyxnOrg/MobiTether/commit/002047417aff9455d377f5037f75a4bee3c3dc2a))

## [0.2.3] - 2026-12-17

### Other changes

- build(deps): bump serde from 1.0.229 to 1.0.230 (#22) ([8e7f29d](https://github.com/ThanhNguyxnOrg/MobiTether/commit/8e7f29dbb3cc928e6d04b59bc1c8fefb6abb9f36))
- build(deps-dev): bump @vitejs/plugin-react in /apps/desktop (#23) ([a816ceb](https://github.com/ThanhNguyxnOrg/MobiTether/commit/a816ceb9eaab89c4d16fb75cbd96db24345898b8))
- build(deps): bump serde in /apps/desktop/src-tauri (#24) ([ae4c2be](https://github.com/ThanhNguyxnOrg/MobiTether/commit/ae4c2befdddb189c8fb6240ada788a2c114c78be))

## [0.2.4] - 2026-12-24

### Other changes

- build(deps): bump tokio from 1.54.1 to 1.55.0 in /apps/desktop/src-tauri (#27) ([92ce050](https://github.com/ThanhNguyxnOrg/MobiTether/commit/92ce050e2c0969eb527fa70c16fa89a408a40137))
- build(deps): bump tokio from 1.54.1 to 1.55.0 (#26) ([e167603](https://github.com/ThanhNguyxnOrg/MobiTether/commit/e16760310695c3f3bb3d2bc5801ae31a92fe98f5))
- build(deps): bump lucide-react from 1.88.0 to 1.94.0 in /apps/desktop (#28) ([4065745](https://github.com/ThanhNguyxnOrg/MobiTether/commit/40657451295e5fee11847923e3d9b25d5af4672e))

