# k8s-installer

**Interactive TUI tool to generate Kubernetes installation scripts.**

Pick your distribution, container runtime, CNI plugin, and addons through an interactive terminal UI — then save (or immediately execute) a ready-to-run `install-k8s.sh`.

---

## Features

- **Two UI modes**: Full `ratatui` TUI (default) or `dialoguer` prompts (`--simple`)
- **Non-interactive mode**: Pass all options via CLI flags for automation
- **5 distributions**: kubeadm, k3s, minikube, kind, MicroK8s
- **3 container runtimes**: containerd, CRI-O, Docker via cri-dockerd (multi-select)
- **4 CNI plugins**: Calico, Flannel, Cilium, Weave
- **9 addons**: ingress-nginx, ingress-traefik, ingress-haproxy, Metrics Server, Dashboard, Helm, local-path, Longhorn, Rook Ceph
- **Master/Worker roles**: Generate control-plane or worker node scripts
- **PowerShell output**: Generate Windows-native `.ps1` scripts for kind/minikube via Docker Desktop
- **Single binary**: Compiled Rust, zero runtime dependencies

---

## Usage

### Interactive (TUI)

```bash
./k8s-installer
```

Navigate with arrow keys, select with Enter, toggle multi-select with Space. Esc goes back, `q` quits.

### Simple prompts

```bash
./k8s-installer --simple
```

### Non-interactive (automation)

```bash
# Bash (Linux/macOS)
./k8s-installer \
  --os ubuntu \
  --distribution kubeadm \
  --role master \
  --container-runtime containerd \
  --cni flannel \
  --addons helm,metrics-server \
  --output my-cluster.sh

# PowerShell (Windows via Docker Desktop)
./k8s-installer \
  --distribution kind \
  --role master \
  --format ps1 \
  --package-manager winget \
  --output kind-cluster.ps1
```

---

## CLI Arguments

| Argument | Description |
| --- | --- |
| `-s`, `--simple` | Use dialoguer prompts instead of ratatui TUI |
| `-o`, `--output <FILE>` | Save script to FILE (default: `install-k8s.sh`) |
| `-e`, `--execute` | Execute the script immediately after saving |
| `--os <OS>` | ubuntu / debian / rhel / centos / fedora |
| `--distribution <DIST>` | kubeadm / k3s / minikube / kind / microk8s |
| `--role <ROLE>` | master / worker / control-plane / node |
| `--container-runtime <RTS>` | Comma-separated: containerd, crio, docker |
| `--cni <CNI>` | calico / flannel / cilium / weave |
| `--addons <ADDONS>` | Comma-separated: ingress-nginx, helm, dashboard, ... |
| `--master-ip <IP>` | Master node IP (for worker join) |
| `--token <TOKEN>` | Join token (for worker join) |
| `--format <FMT>` | Output format: `bash` (default) or `ps1` (Windows) |
| `--package-manager <PM>` | Package manager for Windows tools: `winget` / `chocolatey` / `scoop` / `direct` |
| `-h`, `--help` | Print help |

---

## What It Generates

The tool writes a stand-alone script. Two output formats are available:

**Bash** (`--format bash`, default) — targets Linux servers:
1. Disables swap and configures kernel parameters
2. Installs the chosen container runtime(s)
3. Installs Kubernetes components (kubeadm, k3s binary, minikube, kind CLI, or MicroK8s snap)
4. Initialises the cluster (master) or joins an existing cluster (worker)
5. Installs the selected CNI plugin
6. Installs the selected addons
7. Prints the join command for worker nodes

Targets **Ubuntu/Debian** by default (apt-based). Adaptable for RHEL/CentOS/Fedora by swapping `apt-get` for `dnf`.

**PowerShell** (`--format ps1`) — generates a Windows `.ps1` script for **kind** and **minikube**:
1. Self-elevates to Administrator
2. Checks for Docker Desktop (prompts to install if missing via winget/choco/scoop)
3. Downloads and installs kind/minikube binaries
4. Creates the cluster with optional custom CNI
5. Installs the selected addons

Targets **Windows 10/11** with Docker Desktop.

---

> **Note**: The repository is `install-k8s-tui`; the compiled binary is `k8s-installer`.

## Build

### Quick build (auto-version)

```bash
# Windows
./build.ps1

# Linux / macOS
chmod +x build.sh && ./build.sh
```

Bumps the patch version, builds `--release`, and saves the binary to `dist/`:

```text
dist/
├── k8s-installer-v0.1.1-x86_64-windows.exe
├── k8s-installer-v0.1.1-x86_64-linux.tar.gz
└── k8s-installer-latest(.exe)            ← always points to newest
```

### Manual build

```bash
cargo build --release
```

The binary is at `target/release/k8s-installer` (or `k8s-installer.exe` on Windows).

### Prerequisites

- [Rust](https://rustup.rs/) 1.81+

---

## Release (CI)

Push a version tag to trigger the release workflow:

```bash
git tag v0.1.1
git push origin v0.1.1
```

GitHub Actions builds for Linux, macOS, and Windows, then creates a GitHub Release with the binaries attached.

---

## Run Tests

```bash
cargo test --lib
```

---

## Project Structure

```bash
src/
├── config.rs               # Enums (Os, Distribution, Runtime, Cni, Addon) + Config struct
├── cli.rs                  # CLI argument parsing (clap)
├── generator.rs            # Bash script generation for each distribution
├── generator_ps1.rs        # PowerShell script generation (kind/minikube on Windows)
├── dialoguer_backend.rs    # Simple prompt mode
├── ratatui_backend.rs      # Full TUI mode (ratatui)
└── lib.rs                  # Crate entry point (re-exports + run())
```

---

## Platform Support

| Platform | TUI | CLI | Script execution |
| --- | --- | --- | --- |
| Linux | ✓ | ✓ | ✓ (`bash` required) |
| macOS | ✓ | ✓ | ✓ (`bash` required) |
| Windows | ✓ | ✓ | ✓ (`.ps1` for kind/minikube via Docker Desktop) |
