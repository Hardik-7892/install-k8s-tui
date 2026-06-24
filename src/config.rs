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

    pub fn from_str(s: &str) -> Option<Os> {
        match s.to_lowercase().as_str() {
            "ubuntu" => Some(Os::Ubuntu),
            "debian" => Some(Os::Debian),
            "rhel" => Some(Os::Rhel),
            "centos" => Some(Os::Centos),
            "fedora" => Some(Os::Fedora),
            _ => None,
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

    pub fn from_str(s: &str) -> Option<Distribution> {
        match s.to_lowercase().as_str() {
            "kubeadm" => Some(Distribution::Kubeadm),
            "k3s" => Some(Distribution::K3s),
            "minikube" => Some(Distribution::Minikube),
            "kind" => Some(Distribution::Kind),
            "microk8s" => Some(Distribution::Microk8s),
            _ => None,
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

    pub fn from_str(s: &str) -> Option<Runtime> {
        match s.to_lowercase().as_str() {
            "containerd" => Some(Runtime::Containerd),
            "cri-o" | "crio" => Some(Runtime::Crio),
            "docker" => Some(Runtime::Docker),
            _ => None,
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

    pub fn from_str(s: &str) -> Option<Cni> {
        match s.to_lowercase().as_str() {
            "calico" => Some(Cni::Calico),
            "flannel" => Some(Cni::Flannel),
            "cilium" => Some(Cni::Cilium),
            "weave" => Some(Cni::Weave),
            _ => None,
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

    pub fn from_str(s: &str) -> Option<Addon> {
        match s.to_lowercase().replace('-', "_").as_str() {
            "ingress_nginx" | "ingress-nginx" => Some(Addon::IngressNginx),
            "ingress_traefik" | "ingress-traefik" => Some(Addon::IngressTraefik),
            "ingress_haproxy" | "ingress-haproxy" => Some(Addon::IngressHaproxy),
            "metrics_server" | "metrics-server" => Some(Addon::MetricsServer),
            "dashboard" => Some(Addon::Dashboard),
            "helm" => Some(Addon::Helm),
            "storage_local_path" | "storage-local-path" => Some(Addon::StorageLocalPath),
            "storage_longhorn" | "storage-longhorn" => Some(Addon::StorageLonghorn),
            "storage_rook_ceph" | "storage-rook-ceph" => Some(Addon::StorageRookCeph),
            _ => None,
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
}

impl Config {
    pub fn new() -> Self {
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_from_str_valid() {
        assert_eq!(Os::from_str("ubuntu"), Some(Os::Ubuntu));
        assert_eq!(Os::from_str("UBUNTU"), Some(Os::Ubuntu));
        assert_eq!(Os::from_str("debian"), Some(Os::Debian));
        assert_eq!(Os::from_str("rhel"), Some(Os::Rhel));
        assert_eq!(Os::from_str("centos"), Some(Os::Centos));
        assert_eq!(Os::from_str("fedora"), Some(Os::Fedora));
    }

    #[test]
    fn os_from_str_invalid() {
        assert_eq!(Os::from_str("arch"), None);
        assert_eq!(Os::from_str(""), None);
        assert_eq!(Os::from_str("suse"), None);
    }

    #[test]
    fn os_all_has_correct_count() {
        assert_eq!(Os::all().len(), 5);
    }

    #[test]
    fn distribution_from_str_valid() {
        assert_eq!(
            Distribution::from_str("kubeadm"),
            Some(Distribution::Kubeadm)
        );
        assert_eq!(Distribution::from_str("k3s"), Some(Distribution::K3s));
        assert_eq!(
            Distribution::from_str("minikube"),
            Some(Distribution::Minikube)
        );
        assert_eq!(Distribution::from_str("kind"), Some(Distribution::Kind));
        assert_eq!(
            Distribution::from_str("microk8s"),
            Some(Distribution::Microk8s)
        );
    }

    #[test]
    fn distribution_from_str_invalid() {
        assert_eq!(Distribution::from_str("openshift"), None);
        assert_eq!(Distribution::from_str("docker"), None);
    }

    #[test]
    fn distribution_all_has_correct_count() {
        assert_eq!(Distribution::all().len(), 5);
    }

    #[test]
    fn runtime_from_str_valid() {
        assert_eq!(Runtime::from_str("containerd"), Some(Runtime::Containerd));
        assert_eq!(Runtime::from_str("cri-o"), Some(Runtime::Crio));
        assert_eq!(Runtime::from_str("crio"), Some(Runtime::Crio));
        assert_eq!(Runtime::from_str("docker"), Some(Runtime::Docker));
    }

    #[test]
    fn runtime_from_str_invalid() {
        assert_eq!(Runtime::from_str("podman"), None);
    }

    #[test]
    fn runtime_all_has_correct_count() {
        assert_eq!(Runtime::all().len(), 3);
    }

    #[test]
    fn cni_from_str_valid() {
        assert_eq!(Cni::from_str("calico"), Some(Cni::Calico));
        assert_eq!(Cni::from_str("flannel"), Some(Cni::Flannel));
        assert_eq!(Cni::from_str("cilium"), Some(Cni::Cilium));
        assert_eq!(Cni::from_str("weave"), Some(Cni::Weave));
    }

    #[test]
    fn cni_from_str_case_insensitive() {
        assert_eq!(Cni::from_str("CALICO"), Some(Cni::Calico));
        assert_eq!(Cni::from_str("Flannel"), Some(Cni::Flannel));
    }

    #[test]
    fn cni_from_str_invalid() {
        assert_eq!(Cni::from_str("canal"), None);
    }

    #[test]
    fn cni_all_has_correct_count() {
        assert_eq!(Cni::all().len(), 4);
    }

    #[test]
    fn addon_from_str_valid() {
        assert_eq!(Addon::from_str("ingress-nginx"), Some(Addon::IngressNginx));
        assert_eq!(Addon::from_str("ingress_nginx"), Some(Addon::IngressNginx));
        assert_eq!(
            Addon::from_str("ingress-traefik"),
            Some(Addon::IngressTraefik)
        );
        assert_eq!(
            Addon::from_str("metrics-server"),
            Some(Addon::MetricsServer)
        );
        assert_eq!(Addon::from_str("dashboard"), Some(Addon::Dashboard));
        assert_eq!(Addon::from_str("helm"), Some(Addon::Helm));
        assert_eq!(
            Addon::from_str("storage-local-path"),
            Some(Addon::StorageLocalPath)
        );
    }

    #[test]
    fn addon_from_str_invalid() {
        assert_eq!(Addon::from_str("kube-proxy"), None);
    }

    #[test]
    fn addon_all_has_correct_count() {
        assert_eq!(Addon::all().len(), 9);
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
    }
}
