#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Master,
    Worker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Ubuntu,
    Debian,
    Rhel,
    Centos,
    Fedora,
}

impl Os {
    pub fn all() -> &'static [(Os, &'static str, &'static str)] {
        &[
            (Os::Ubuntu, "Ubuntu", "Debian-based, most popular for K8s"),
            (Os::Debian, "Debian", "Stable, Debian-based"),
            (Os::Rhel, "RHEL", "Enterprise Linux, dnf-based"),
            (Os::Centos, "CentOS", "RHEL derivative, dnf/yum-based"),
            (Os::Fedora, "Fedora", "Cutting-edge, dnf-based"),
        ]
    }
}

impl std::str::FromStr for Os {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "ubuntu" => Ok(Os::Ubuntu),
            "debian" => Ok(Os::Debian),
            "rhel" => Ok(Os::Rhel),
            "centos" => Ok(Os::Centos),
            "fedora" => Ok(Os::Fedora),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distribution {
    Kubeadm,
    K3s,
    Minikube,
    Kind,
    Microk8s,
}

impl Distribution {
    pub fn all() -> &'static [(Distribution, &'static str, &'static str)] {
        &[
            (
                Distribution::Kubeadm,
                "kubeadm",
                "Full K8s cluster, control-plane + workers (recommended)",
            ),
            (
                Distribution::K3s,
                "k3s",
                "Lightweight CNCF-certified K8s, single binary",
            ),
            (
                Distribution::Minikube,
                "minikube",
                "Local single-node cluster, great for learning",
            ),
            (
                Distribution::Kind,
                "Kind",
                "K8s in Docker, fast local dev clusters",
            ),
            (
                Distribution::Microk8s,
                "MicroK8s",
                "Snap-based, minimal K8s from Canonical",
            ),
        ]
    }
}

impl std::str::FromStr for Distribution {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "kubeadm" => Ok(Distribution::Kubeadm),
            "k3s" => Ok(Distribution::K3s),
            "minikube" => Ok(Distribution::Minikube),
            "kind" => Ok(Distribution::Kind),
            "microk8s" => Ok(Distribution::Microk8s),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Runtime {
    Containerd,
    Crio,
    Docker,
}

impl Runtime {
    pub fn all() -> &'static [(Runtime, &'static str, &'static str)] {
        &[
            (
                Runtime::Containerd,
                "containerd",
                "Industry-standard container runtime (default)",
            ),
            (
                Runtime::Crio,
                "CRI-O",
                "Lightweight CRI runtime, optimized for K8s",
            ),
            (
                Runtime::Docker,
                "Docker (via cri-dockerd)",
                "Familiar Docker experience via CRI adapter",
            ),
        ]
    }
}

impl std::str::FromStr for Runtime {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "containerd" => Ok(Runtime::Containerd),
            "cri-o" | "crio" => Ok(Runtime::Crio),
            "docker" => Ok(Runtime::Docker),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cni {
    Calico,
    Flannel,
    Cilium,
    Weave,
}

impl Cni {
    pub fn all() -> &'static [(Cni, &'static str, &'static str)] {
        &[
            (
                Cni::Flannel,
                "Flannel",
                "Simple overlay network, easy setup",
            ),
            (
                Cni::Calico,
                "Calico",
                "Feature-rich, network policies, BGP routing",
            ),
            (
                Cni::Cilium,
                "Cilium",
                "eBPF-based, advanced observability & security",
            ),
            (
                Cni::Weave,
                "Weave",
                "Simple mesh networking, easy to deploy",
            ),
        ]
    }
}

impl std::str::FromStr for Cni {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "calico" => Ok(Cni::Calico),
            "flannel" => Ok(Cni::Flannel),
            "cilium" => Ok(Cni::Cilium),
            "weave" => Ok(Cni::Weave),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Addon {
    IngressNginx,
    IngressTraefik,
    IngressHaproxy,
    MetricsServer,
    Dashboard,
    Helm,
    StorageLocalPath,
    StorageLonghorn,
    StorageRookCeph,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScriptFormat {
    #[default]
    Bash,
    PowerShell,
}

impl ScriptFormat {
    pub fn all() -> &'static [(ScriptFormat, &'static str, &'static str)] {
        &[
            (ScriptFormat::Bash, "Bash", "Linux/macOS (default)"),
            (
                ScriptFormat::PowerShell,
                "PowerShell",
                "Windows (kind/minikube via Docker Desktop)",
            ),
        ]
    }
}

impl std::str::FromStr for ScriptFormat {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "bash" | "sh" => Ok(ScriptFormat::Bash),
            "ps1" | "powershell" | "pwsh" => Ok(ScriptFormat::PowerShell),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PackageManager {
    #[default]
    Winget,
    Chocolatey,
    Scoop,
    Direct,
}

impl PackageManager {
    pub fn all() -> &'static [(PackageManager, &'static str, &'static str)] {
        &[
            (
                PackageManager::Winget,
                "winget",
                "Windows Package Manager (built-in Win10+)",
            ),
            (
                PackageManager::Chocolatey,
                "chocolatey",
                "Chocolatey (choco)",
            ),
            (
                PackageManager::Scoop,
                "scoop",
                "Scoop command-line installer",
            ),
            (
                PackageManager::Direct,
                "direct",
                "Direct download from GitHub releases",
            ),
        ]
    }
}

impl std::str::FromStr for PackageManager {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "winget" | "winget.exe" => Ok(PackageManager::Winget),
            "choco" | "chocolatey" => Ok(PackageManager::Chocolatey),
            "scoop" => Ok(PackageManager::Scoop),
            "direct" | "download" => Ok(PackageManager::Direct),
            _ => Err(()),
        }
    }
}

impl Addon {
    pub fn all() -> &'static [(Addon, &'static str, &'static str)] {
        &[
            (
                Addon::IngressNginx,
                "Ingress: nginx",
                "NGINX Ingress Controller",
            ),
            (
                Addon::IngressTraefik,
                "Ingress: traefik",
                "Traefik Ingress Controller",
            ),
            (
                Addon::IngressHaproxy,
                "Ingress: haproxy",
                "HAProxy Ingress Controller",
            ),
            (
                Addon::MetricsServer,
                "Metrics Server",
                "Resource usage metrics (required by HPA)",
            ),
            (Addon::Dashboard, "Dashboard", "Kubernetes Web UI Dashboard"),
            (Addon::Helm, "Helm", "K8s package manager"),
            (
                Addon::StorageLocalPath,
                "Storage: local-path",
                "Local path provisioner (Rancher)",
            ),
            (
                Addon::StorageLonghorn,
                "Storage: longhorn",
                "Distributed block storage",
            ),
            (
                Addon::StorageRookCeph,
                "Storage: rook-ceph",
                "Ceph storage orchestrator",
            ),
        ]
    }
}

impl std::str::FromStr for Addon {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().replace('-', "_").as_str() {
            "ingress_nginx" | "ingress-nginx" => Ok(Addon::IngressNginx),
            "ingress_traefik" | "ingress-traefik" => Ok(Addon::IngressTraefik),
            "ingress_haproxy" | "ingress-haproxy" => Ok(Addon::IngressHaproxy),
            "metrics_server" | "metrics-server" => Ok(Addon::MetricsServer),
            "dashboard" => Ok(Addon::Dashboard),
            "helm" => Ok(Addon::Helm),
            "storage_local_path" | "storage-local-path" => Ok(Addon::StorageLocalPath),
            "storage_longhorn" | "storage-longhorn" => Ok(Addon::StorageLonghorn),
            "storage_rook_ceph" | "storage-rook-ceph" => Ok(Addon::StorageRookCeph),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub os: Option<Os>,
    pub distribution: Option<Distribution>,
    pub role: Option<Role>,
    pub runtimes: Vec<Runtime>,
    pub cni: Option<Cni>,
    pub addons: Vec<Addon>,
    pub worker_master_ip: Option<String>,
    pub worker_token: Option<String>,
    pub script_path: String,
    pub execute_after: bool,
    pub format: ScriptFormat,
    pub package_manager: PackageManager,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            os: None,
            distribution: None,
            role: None,
            runtimes: Vec::new(),
            cni: None,
            addons: Vec::new(),
            worker_master_ip: None,
            worker_token: None,
            script_path: "install-k8s.sh".to_string(),
            execute_after: false,
            format: ScriptFormat::Bash,
            package_manager: PackageManager::Winget,
        }
    }
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_from_str_valid() {
        assert_eq!("ubuntu".parse::<Os>(), Ok(Os::Ubuntu));
        assert_eq!("UBUNTU".parse::<Os>(), Ok(Os::Ubuntu));
        assert_eq!("debian".parse::<Os>(), Ok(Os::Debian));
        assert_eq!("rhel".parse::<Os>(), Ok(Os::Rhel));
        assert_eq!("centos".parse::<Os>(), Ok(Os::Centos));
        assert_eq!("fedora".parse::<Os>(), Ok(Os::Fedora));
    }

    #[test]
    fn os_from_str_invalid() {
        assert_eq!("arch".parse::<Os>(), Err(()));
        assert_eq!("".parse::<Os>(), Err(()));
        assert_eq!("suse".parse::<Os>(), Err(()));
    }

    #[test]
    fn os_all_has_correct_count() {
        assert_eq!(Os::all().len(), 5);
    }

    #[test]
    fn distribution_from_str_valid() {
        assert_eq!("kubeadm".parse::<Distribution>(), Ok(Distribution::Kubeadm));
        assert_eq!("k3s".parse::<Distribution>(), Ok(Distribution::K3s));
        assert_eq!(
            "minikube".parse::<Distribution>(),
            Ok(Distribution::Minikube)
        );
        assert_eq!("kind".parse::<Distribution>(), Ok(Distribution::Kind));
        assert_eq!(
            "microk8s".parse::<Distribution>(),
            Ok(Distribution::Microk8s)
        );
    }

    #[test]
    fn distribution_from_str_invalid() {
        assert_eq!("openshift".parse::<Distribution>(), Err(()));
        assert_eq!("docker".parse::<Distribution>(), Err(()));
    }

    #[test]
    fn distribution_all_has_correct_count() {
        assert_eq!(Distribution::all().len(), 5);
    }

    #[test]
    fn runtime_from_str_valid() {
        assert_eq!("containerd".parse::<Runtime>(), Ok(Runtime::Containerd));
        assert_eq!("cri-o".parse::<Runtime>(), Ok(Runtime::Crio));
        assert_eq!("crio".parse::<Runtime>(), Ok(Runtime::Crio));
        assert_eq!("docker".parse::<Runtime>(), Ok(Runtime::Docker));
    }

    #[test]
    fn runtime_from_str_invalid() {
        assert_eq!("podman".parse::<Runtime>(), Err(()));
    }

    #[test]
    fn runtime_all_has_correct_count() {
        assert_eq!(Runtime::all().len(), 3);
    }

    #[test]
    fn cni_from_str_valid() {
        assert_eq!("calico".parse::<Cni>(), Ok(Cni::Calico));
        assert_eq!("flannel".parse::<Cni>(), Ok(Cni::Flannel));
        assert_eq!("cilium".parse::<Cni>(), Ok(Cni::Cilium));
        assert_eq!("weave".parse::<Cni>(), Ok(Cni::Weave));
    }

    #[test]
    fn cni_from_str_case_insensitive() {
        assert_eq!("CALICO".parse::<Cni>(), Ok(Cni::Calico));
        assert_eq!("Flannel".parse::<Cni>(), Ok(Cni::Flannel));
    }

    #[test]
    fn cni_from_str_invalid() {
        assert_eq!("canal".parse::<Cni>(), Err(()));
    }

    #[test]
    fn cni_all_has_correct_count() {
        assert_eq!(Cni::all().len(), 4);
    }

    #[test]
    fn addon_from_str_valid() {
        assert_eq!("ingress-nginx".parse::<Addon>(), Ok(Addon::IngressNginx));
        assert_eq!("ingress_nginx".parse::<Addon>(), Ok(Addon::IngressNginx));
        assert_eq!(
            "ingress-traefik".parse::<Addon>(),
            Ok(Addon::IngressTraefik)
        );
        assert_eq!("metrics-server".parse::<Addon>(), Ok(Addon::MetricsServer));
        assert_eq!("dashboard".parse::<Addon>(), Ok(Addon::Dashboard));
        assert_eq!("helm".parse::<Addon>(), Ok(Addon::Helm));
        assert_eq!(
            "storage-local-path".parse::<Addon>(),
            Ok(Addon::StorageLocalPath)
        );
    }

    #[test]
    fn addon_from_str_invalid() {
        assert_eq!("kube-proxy".parse::<Addon>(), Err(()));
    }

    #[test]
    fn addon_all_has_correct_count() {
        assert_eq!(Addon::all().len(), 9);
    }

    #[test]
    fn script_format_from_str_valid() {
        assert_eq!("bash".parse::<ScriptFormat>(), Ok(ScriptFormat::Bash));
        assert_eq!("sh".parse::<ScriptFormat>(), Ok(ScriptFormat::Bash));
        assert_eq!("ps1".parse::<ScriptFormat>(), Ok(ScriptFormat::PowerShell));
        assert_eq!(
            "powershell".parse::<ScriptFormat>(),
            Ok(ScriptFormat::PowerShell)
        );
        assert_eq!("pwsh".parse::<ScriptFormat>(), Ok(ScriptFormat::PowerShell));
    }

    #[test]
    fn script_format_from_str_invalid() {
        assert_eq!("zsh".parse::<ScriptFormat>(), Err(()));
    }

    #[test]
    fn script_format_all_has_correct_count() {
        assert_eq!(ScriptFormat::all().len(), 2);
    }

    #[test]
    fn package_manager_from_str_valid() {
        assert_eq!(
            "winget".parse::<PackageManager>(),
            Ok(PackageManager::Winget)
        );
        assert_eq!(
            "choco".parse::<PackageManager>(),
            Ok(PackageManager::Chocolatey)
        );
        assert_eq!(
            "chocolatey".parse::<PackageManager>(),
            Ok(PackageManager::Chocolatey)
        );
        assert_eq!("scoop".parse::<PackageManager>(), Ok(PackageManager::Scoop));
        assert_eq!(
            "direct".parse::<PackageManager>(),
            Ok(PackageManager::Direct)
        );
        assert_eq!(
            "download".parse::<PackageManager>(),
            Ok(PackageManager::Direct)
        );
    }

    #[test]
    fn package_manager_from_str_invalid() {
        assert_eq!("apt".parse::<PackageManager>(), Err(()));
    }

    #[test]
    fn package_manager_all_has_correct_count() {
        assert_eq!(PackageManager::all().len(), 4);
    }

    #[test]
    fn config_new_defaults() {
        let c = Config::new();
        assert_eq!(c.os, None);
        assert_eq!(c.distribution, None);
        assert_eq!(c.role, None);
        assert!(c.runtimes.is_empty());
        assert_eq!(c.cni, None);
        assert!(c.addons.is_empty());
        assert_eq!(c.script_path, "install-k8s.sh");
        assert!(!c.execute_after);
        assert_eq!(c.format, ScriptFormat::Bash);
        assert_eq!(c.package_manager, PackageManager::Winget);
    }
}
