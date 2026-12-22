# SigmaOS-panel — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-panel` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Desktop panel/taskbar with app launcher, system tray, and workspace indicator
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-panel` · Version `0.1.0` · Kind `panel` · Category `Desktop/UI`
- **Declared Maturity:** `Unspecified` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** 2 dedicated test file(s) under tests/
- **Next Milestone:** Tracked under `## What's next` below
- **Primary Language & Build:** `Rust` (`Cargo.toml`, `Makefile`)
- **Codebase Footprint:** 14 source file(s), 1033 non-empty LOC, 2 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Missing `#![forbid(unsafe_code)]`
- **Cargo Crates:** `anyhow`, `env_logger`, `log`, `serde`, `thiserror`, `toml`
- **CI Workflows:** `ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-panel.git` · Last Commit: `945b81e (2026-12-08) config: make Config::from_file read real TOML instead of returning defaults` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** None declared
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present (WARNING: contains unreplaced `$comp` placeholder)
- **Reverse Dependents (0):** None
- **Declared Dependencies (3, 1 unresolved):**
- `SigmaOS-common` -> **UNRESOLVED** (no matching sibling repo `sigmaos-common` found in `sigmaos-work/`)
- `SigmaOS-desktop` -> Resolved to sibling `SigmaOS-desktop` (Maturity: `Implemented`, LOC: 68762)
- `SigmaOS-system` -> Resolved to sibling `SigmaOS-system` (Maturity: `Implemented`, LOC: 535)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Desktop, Wayland Compositor, UI, Audio & Accessibility)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** Hyprland & Sway / wlroots (Wayland compositor & IPC); PipeWire & WirePlumber (low-latency audio/video graph); Waybar, GTK4 & Orca/AT-SPI2 (modular shell & accessibility).

- Keep compositor/UI event loops non-blocking; offload heavy I/O or IPC work to background workers.
- Respect XDG Base Directory specs, Wayland protocols, and portal sandboxing instead of hardcoded home paths.
- Ensure first-class keyboard navigation, high-contrast theming, and AT-SPI2 accessibility labels across UI surfaces.
- For audio/media paths, avoid locks and heap allocations on real-time callback threads.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Add `#![forbid(unsafe_code)]` to the crate root and verify `cargo clippy -- -D warnings` passes.
- [ ] Resolve or implement the 1 unresolved `depends_on` sibling reference(s) and verify via `./tools-sigmaos.sh check`.
- [ ] Replace `$comp` template placeholders in `wiki/` and sync to the SigmaOS GitHub Wiki.

### 4.2 Architecture & Feature Roadmap (Desktop, Wayland Compositor, UI, Audio & Accessibility)

1. Achieve full Wayland protocol / XDG Desktop Portal compliance with non-blocking IPC and hot-reloadable configuration (Hyprland/Waybar pattern).
2. Ensure complete keyboard-first navigation, high-contrast themes, and AT-SPI2 screen-reader coverage.
3. Add headless Wayland/PipeWire integration tests for window/audio routing and latency bounds.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `implemented`
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
