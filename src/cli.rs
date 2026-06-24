use crate::config::*;
use clap::Parser;

#[derive(Parser)]
#[command(name = "k8s-installer", about = "Interactive Kubernetes installer TUI")]
pub struct Args {
    #[arg(short, long, help = "Use dialoguer prompts instead of ratatui TUI")]
    pub simple: bool,

    #[arg(
        short = 'o',
        long = "output",
        help = "Save script to FILE [default: install-k8s.sh]"
    )]
    pub script_path: Option<String>,

    #[arg(short, long, help = "Execute script immediately after generation")]
    pub execute: bool,

    #[arg(long, help = "OS (ubuntu/debian/rhel/centos/fedora)")]
    pub os: Option<String>,

    #[arg(long, help = "Distribution (kubeadm/k3s/minikube/kind/microk8s)")]
    pub distribution: Option<String>,

    #[arg(long, help = "Node role (master/worker)")]
    pub role: Option<String>,

    #[arg(
        long,
        help = "Container runtimes (comma-separated: containerd,crio,docker)"
    )]
    pub runtimes: Option<String>,

    #[arg(long, help = "CNI plugin (calico/flannel/cilium/weave)")]
    pub cni: Option<String>,

    #[arg(long, help = "Addons (comma-separated)")]
    pub addons: Option<String>,

    #[arg(long, help = "Master IP for worker join")]
    pub master_ip: Option<String>,

    #[arg(long, help = "Join token for worker")]
    pub token: Option<String>,
}

impl Args {
    pub fn has_non_interactive_config(&self) -> bool {
        self.os.is_some() && self.distribution.is_some() && self.role.is_some()
    }

    pub fn to_config(&self) -> Config {
        let mut config = Config::new();

        config.os = self.os.as_ref().and_then(|s| Os::from_str(s));
        config.distribution = self
            .distribution
            .as_ref()
            .and_then(|s| Distribution::from_str(s));
        config.role = self
            .role
            .as_ref()
            .and_then(|s| match s.to_lowercase().as_str() {
                "master" | "control-plane" => Some(Role::Master),
                "worker" | "node" => Some(Role::Worker),
                _ => None,
            });

        if let Some(runtimes) = &self.runtimes {
            config.runtimes = runtimes
                .split(',')
                .filter_map(|s| Runtime::from_str(s.trim()))
                .collect();
        }

        config.cni = self.cni.as_ref().and_then(|s| Cni::from_str(s));

        if let Some(addons) = &self.addons {
            config.addons = addons
                .split(',')
                .filter_map(|s| Addon::from_str(s.trim()))
                .collect();
        }

        config.worker_master_ip = self.master_ip.clone();
        config.worker_token = self.token.clone();
        config.script_path = self
            .script_path
            .clone()
            .unwrap_or_else(|| "install-k8s.sh".to_string());
        config.execute_after = self.execute;

        config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_non_interactive_config_all_provided() {
        let args = Args {
            simple: false,
            script_path: None,
            execute: false,
            os: Some("ubuntu".to_string()),
            distribution: Some("kubeadm".to_string()),
            role: Some("master".to_string()),
            runtimes: None,
            cni: None,
            addons: None,
            master_ip: None,
            token: None,
        };
        assert!(args.has_non_interactive_config());
    }

    #[test]
    fn has_non_interactive_config_missing_fields() {
        let args = Args {
            simple: false,
            script_path: None,
            execute: false,
            os: Some("ubuntu".to_string()),
            distribution: None,
            role: None,
            runtimes: None,
            cni: None,
            addons: None,
            master_ip: None,
            token: None,
        };
        assert!(!args.has_non_interactive_config());
    }

    #[test]
    fn to_config_minimal() {
        let args = Args {
            simple: false,
            script_path: None,
            execute: false,
            os: Some("ubuntu".to_string()),
            distribution: Some("kubeadm".to_string()),
            role: Some("master".to_string()),
            runtimes: None,
            cni: Some("flannel".to_string()),
            addons: None,
            master_ip: None,
            token: None,
        };
        let config = args.to_config();
        assert_eq!(config.os, Some(Os::Ubuntu));
        assert_eq!(config.distribution, Some(Distribution::Kubeadm));
        assert_eq!(config.role, Some(Role::Master));
        assert_eq!(config.cni, Some(Cni::Flannel));
        assert!(config.runtimes.is_empty());
        assert!(config.addons.is_empty());
        assert_eq!(config.script_path, "install-k8s.sh");
    }

    #[test]
    fn to_config_with_runtimes_and_addons() {
        let args = Args {
            simple: false,
            script_path: Some("custom.sh".to_string()),
            execute: true,
            os: Some("debian".to_string()),
            distribution: Some("k3s".to_string()),
            role: Some("worker".to_string()),
            runtimes: Some("containerd,docker".to_string()),
            cni: None,
            addons: Some("helm,metrics-server".to_string()),
            master_ip: Some("192.168.1.100".to_string()),
            token: Some("abc123".to_string()),
        };
        let config = args.to_config();
        assert_eq!(config.os, Some(Os::Debian));
        assert_eq!(config.distribution, Some(Distribution::K3s));
        assert_eq!(config.role, Some(Role::Worker));
        assert_eq!(config.runtimes, vec![Runtime::Containerd, Runtime::Docker]);
        assert_eq!(config.cni, None);
        assert_eq!(config.addons, vec![Addon::Helm, Addon::MetricsServer]);
        assert_eq!(config.worker_master_ip, Some("192.168.1.100".to_string()));
        assert_eq!(config.worker_token, Some("abc123".to_string()));
        assert_eq!(config.script_path, "custom.sh");
        assert!(config.execute_after);
    }

    #[test]
    fn to_config_control_plane_role() {
        let args = Args {
            simple: false,
            script_path: None,
            execute: false,
            os: None,
            distribution: None,
            role: Some("control-plane".to_string()),
            runtimes: None,
            cni: None,
            addons: None,
            master_ip: None,
            token: None,
        };
        let config = args.to_config();
        assert_eq!(config.role, Some(Role::Master));
    }

    #[test]
    fn to_config_node_role() {
        let args = Args {
            simple: false,
            script_path: None,
            execute: false,
            os: None,
            distribution: None,
            role: Some("node".to_string()),
            runtimes: None,
            cni: None,
            addons: None,
            master_ip: None,
            token: None,
        };
        let config = args.to_config();
        assert_eq!(config.role, Some(Role::Worker));
    }
}
