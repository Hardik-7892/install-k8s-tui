# Changelog

## [0.1.2] - 2026-06-24

### Added

- PowerShell output mode (`--format ps1`) for kind and minikube on Windows via Docker Desktop
- Self-elevation to Administrator in generated `.ps1` scripts
- Docker Desktop auto-detection with install prompt (winget/chocolatey/scoop/direct)
- `--package-manager` CLI flag to choose Windows package manager
- Format selection screen in both ratatui TUI and dialoguer prompt mode
- Auto-append `.ps1` extension when PowerShell format is selected

### Changed

- `generate()` now dispatches between bash and PowerShell generators
- Non-interactive mode accepts `--format` and `--package-manager`

### Tests

- 18 new unit tests for ScriptFormat, PackageManager, and PowerShell generation

## [0.1.1] - 2026-06-24

### Fixed

- k3s worker join command now uses actual master IP/token instead of literal placeholders
- TUI version display (ratatui + dialoguer) now syncs with Cargo.toml via CARGO_PKG_VERSION
- Logo spacing in dialoguer backend welcome screen

## [0.1.0] - 2026-06-24

### Added

- Interactive TUI (ratatui) with step-by-step wizard
- Simple prompt mode (dialoguer) via `--simple`
- CLI non-interactive mode for automation
- Support for 5 distributions: kubeadm, k3s, minikube, kind, MicroK8s
- Multi-select container runtimes: containerd, CRI-O, Docker (via cri-dockerd)
- CNI plugins: Calico, Flannel, Cilium, Weave
- Addons: ingress-nginx, ingress-traefik, ingress-haproxy, Metrics Server, Dashboard, Helm, local-path, Longhorn, Rook Ceph
- Master/worker role generation with branch-aware wizard flow
- Configurable output path and execute-after-save option
- Unit tests (38 tests covering config parsing, CLI args, script generation)
- CI workflow (cargo fmt + clippy + test on Linux, macOS, Windows)
- Build scripts (build.ps1, build.sh) with auto-version bump to `dist/`
- Release workflow (tag-triggered cross-platform builds via GitHub Actions)
