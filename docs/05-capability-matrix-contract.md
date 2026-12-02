# 05. The Capability Matrix as a Tested Contract

`docs/02` promises the UI never claims a capability the device does not have.
Until now that promise was backed by three hand-picked assertions in
`capability.rs`. This document records what actually guarantees it.

---

## 1. What the tests enforce

`crates/mobitether-core/tests/capability_matrix.rs` runs **11 invariants over all
36 combinations** of host OS (3) × platform (2) × device kind (3) × remote-Mac
state (2):

| Invariant | Why it exists |
| :--- | :--- |
| Every cell carries a non-empty reason | A bare "unsupported" is a support ticket |
| Every non-supported cell offers an actionable remedy | A dead end with no next step is unusable |
| Android + Simulator, iOS + Emulator are `Unsupported` everywhere | Category errors must not half-work |
| iOS without a Mac requires a remote Mac | Windows/Linux cannot run Xcode — Phase 3's premise |
| Only the documented libimobiledevice carve-out is `Partial` for physical iOS | The one exception must stay the *only* exception |
| Connecting a remote Mac never reduces a capability | The tether is additive, never subtractive |
| HTTPS capture is never claimed unconditionally | Certificate pinning defeats any proxy |
| Removing tools can only degrade the matrix | A rule that "improves" when a tool is missing is a bug |
| A missing tool reads as `MissingToolchain`, not `Unsupported` | "You can fix this" ≠ "this will never work" |
| Sandbox inspection needs a debug build or a Mac-side container | `run-as` / provisioning are build properties |
| The live host produces a usable matrix | CI proves the code paths work on a real machine |

## 2. The golden snapshot

`cargo run -p mobitether-core --example capability_golden` prints 36 lines — one
per combination, ten `key=status` pairs each. CI diffs that output against
`tests/capability_matrix.golden.txt`.

A diff is a **behaviour change**, not a formatting change: it means the matrix
told a user something different than it does today. Regenerate deliberately:

```bash
cargo run -q -p mobitether-core --example capability_golden \
  > crates/mobitether-core/tests/capability_matrix.golden.txt
```

## 3. What the tests already caught

Writing them surfaced one real inconsistency in `capability.rs`: iOS Simulator
storage inspection claimed `Supported` without distinguishing a **local** Mac from
a **tethered** one. Every other iOS arm made that distinction, so the omission was
an oversight rather than a decision. The string now reads
"…on the local Mac host" / "…via the tethered BYOI Mac agent".

## 4. Deliberately not enforced here

- **Tool availability** is exercised through synthetic `DoctorReport`s rather than
  the real host, so the golden snapshot stays deterministic (the `--json` smoke
  test in CI covers the live path).
- **Per-remediation wording** is not asserted; the invariants check that a remedy
  *exists* and is substantive, not that it says a particular thing. Wording
  changes should not fail CI.