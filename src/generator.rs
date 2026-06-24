use crate::config::*;

struct ScriptBuilder {
    lines: Vec<String>,
}

impl ScriptBuilder {
    fn new() -> Self {
        Self { lines: Vec::new() }
    }

    fn line(&mut self, s: impl Into<String>) {
        self.lines.push(s.into());
    }

    fn blank(&mut self) {
        self.lines.push(String::new());
    }

    fn section(&mut self, title: impl Into<String>) {
        let t = title.into();
        self.blank();
        self.lines.push(format!("# --- {} ---", t));
        self.blank();
    }

    fn comment(&mut self, s: impl Into<String>) {
        self.lines.push(format!("# {}", s.into()));
    }

    fn build(&self) -> String {
        self.lines.join("\n") + "\n"
    }
}

fn append_runtimes_install(s: &mut ScriptBuilder, config: &Config) {
    for rt in &config.runtimes {
        match rt {
            Runtime::Containerd => {
                s.section("Install containerd");
                s.line("cat <<EOF | sudo tee /etc/modules-load.d/containerd.conf");
                s.line("overlay");
                s.line("br_netfilter");
                s.line("EOF");
                s.blank();
                s.line("sudo modprobe overlay");
                s.line("sudo modprobe br_netfilter");
                s.blank();
                s.line("cat <<EOF | sudo tee /etc/sysctl.d/99-kubernetes-cri.conf");
                s.line("net.bridge.bridge-nf-call-iptables  = 1");
                s.line("net.ipv4.ip_forward                 = 1");
                s.line("net.bridge.bridge-nf-call-ip6tables = 1");
                s.line("EOF");
                s.line("sudo sysctl --system");
                s.blank();
                s.line("OS=$(cat /etc/os-release | grep -oP '(?<=^ID=).*' | tr -d '\"')");
                s.line("OS_VERSION=$(cat /etc/os-release | grep -oP '(?<=^VERSION_ID=).*' | tr -d '\"')");
                s.blank();
                s.line("# Install containerd");
                s.line("sudo apt-get update");
                s.line("sudo apt-get install -y containerd");
                s.blank();
                s.line("sudo mkdir -p /etc/containerd");
                s.line("containerd config default | sudo tee /etc/containerd/config.toml");
                s.line("sudo sed -i 's/SystemdCgroup = false/SystemdCgroup = true/g' /etc/containerd/config.toml");
                s.blank();
                s.line("sudo systemctl restart containerd");
                s.line("sudo systemctl enable containerd");
            }
            Runtime::Crio => {
                s.section("Install CRI-O");
                s.line("OS=$(cat /etc/os-release | grep -oP '(?<=^ID=).*' | tr -d '\"')");
                s.line("OS_VERSION=$(cat /etc/os-release | grep -oP '(?<=^VERSION_ID=).*' | tr -d '\"')");
                s.blank();
                s.line("cat <<EOF | sudo tee /etc/apt/sources.list.d/devel:kubic:libcontainers:stable.list");
                s.line("deb https://download.opensuse.org/repositories/devel:/kubic:/libcontainers:/stable/xUbuntu_${OS_VERSION}/ /");
                s.line("EOF");
                s.blank();
                s.line("sudo curl -fsSL https://download.opensuse.org/repositories/devel:/kubic:/libcontainers:/stable/xUbuntu_${OS_VERSION}/Release.key | sudo gpg --dearmor -o /etc/apt/keyrings/crio-keyring.gpg");
                s.blank();
                s.line("sudo apt-get update");
                s.line("sudo apt-get install -y cri-o cri-o-runc");
                s.blank();
                s.line("sudo systemctl restart crio");
                s.line("sudo systemctl enable crio");
            }
            Runtime::Docker => {
                s.section("Install Docker + cri-dockerd");
                s.line("sudo apt-get update");
                s.line("sudo apt-get install -y ca-certificates curl");
                s.line("sudo install -m 0755 -d /etc/apt/keyrings");
                s.line("sudo curl -fsSL https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc");
                s.line("sudo chmod a+r /etc/apt/keyrings/docker.asc");
                s.line("echo \"deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/ubuntu $(. /etc/os-release && echo \\\"$VERSION_CODENAME\\\") stable\" | sudo tee /etc/apt/sources.list.d/docker.list > /dev/null");
                s.line("sudo apt-get update");
                s.line("sudo apt-get install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin");
                s.blank();
                s.comment("Install cri-dockerd");
                s.line("wget https://github.com/Mirantis/cri-dockerd/releases/download/v0.3.16/cri-dockerd_0.3.16.3-0.ubuntu-jammy_amd64.deb");
                s.line("sudo dpkg -i cri-dockerd_0.3.16.3-0.ubuntu-jammy_amd64.deb");
                s.line("rm cri-dockerd_0.3.16.3-0.ubuntu-jammy_amd64.deb");
                s.blank();
                s.line("sudo systemctl restart docker");
                s.line("sudo systemctl enable docker");
                s.line("sudo systemctl restart cri-docker");
                s.line("sudo systemctl enable cri-docker");
            }
        }
    }
}

fn append_cni_install(s: &mut ScriptBuilder, cni: Cni) {
    s.section(format!(
        "Install CNI: {}",
        match cni {
            Cni::Calico => "Calico",
            Cni::Flannel => "Flannel",
            Cni::Cilium => "Cilium",
            Cni::Weave => "Weave",
        }
    ));
    match cni {
        Cni::Calico => {
            s.line("kubectl apply -f https://raw.githubusercontent.com/projectcalico/calico/v3.28/manifests/calico.yaml");
        }
        Cni::Flannel => {
            s.line("kubectl apply -f https://raw.githubusercontent.com/flannel-io/flannel/master/Documentation/kube-flannel.yml");
        }
        Cni::Cilium => {
            s.line("CILIUM_CLI_VERSION=$(curl -s https://raw.githubusercontent.com/cilium/cilium-cli/main/stable.txt)");
            s.line("CLI_ARCH=amd64");
            s.line("if [ \"$(uname -m)\" = \"aarch64\" ]; then CLI_ARCH=arm64; fi");
            s.line("curl -L --fail --remote-name-all https://github.com/cilium/cilium-cli/releases/download/${CILIUM_CLI_VERSION}/cilium-linux-${CLI_ARCH}.tar.gz{,.sha256sum}");
            s.line("sha256sum --check cilium-linux-${CLI_ARCH}.tar.gz.sha256sum");
            s.line("sudo tar xzvfC cilium-linux-${CLI_ARCH}.tar.gz /usr/local/bin");
            s.line("rm cilium-linux-${CLI_ARCH}.tar.gz{,.sha256sum}");
            s.line("cilium install");
        }
        Cni::Weave => {
            s.line("kubectl apply -f https://github.com/weaveworks/weave/releases/download/v2.8.1/weave-daemonset-k8s.yaml");
        }
    }
}

fn append_addons_install(s: &mut ScriptBuilder, addons: &[Addon]) {
    for addon in addons {
        match addon {
            Addon::IngressNginx => {
                s.section("Install NGINX Ingress Controller");
                s.line("kubectl apply -f https://raw.githubusercontent.com/kubernetes/ingress-nginx/controller-v1.12.0/deploy/static/provider/baremetal/deploy.yaml");
            }
            Addon::IngressTraefik => {
                s.section("Install Traefik Ingress Controller");
                s.line("helm repo add traefik https://traefik.github.io/charts");
                s.line("helm repo update");
                s.line(
                    "helm install traefik traefik/traefik --namespace traefik --create-namespace",
                );
            }
            Addon::IngressHaproxy => {
                s.section("Install HAProxy Ingress Controller");
                s.line("kubectl apply -f https://raw.githubusercontent.com/jcmoraisjr/haproxy-ingress/master/docs/haproxy-ingress.yaml");
            }
            Addon::MetricsServer => {
                s.section("Install Metrics Server");
                s.line("kubectl apply -f https://github.com/kubernetes-sigs/metrics-server/releases/latest/download/components.yaml");
                s.comment("Patch metrics-server to allow insecure TLS (for self-signed certs)");
                s.line("kubectl patch deployment metrics-server -n kube-system --type='json' -p='[{\"op\": \"add\", \"path\": \"/spec/template/spec/containers/0/args/-\", \"value\": \"--kubelet-insecure-tls\"}]'");
            }
            Addon::Dashboard => {
                s.section("Install Kubernetes Dashboard");
                s.line("kubectl apply -f https://raw.githubusercontent.com/kubernetes/dashboard/v3.0.0-alpha0/charts/kubernetes-dashboard.yaml");
                s.blank();
                s.line("cat <<EOF | kubectl apply -f -");
                s.line("apiVersion: v1");
                s.line("kind: ServiceAccount");
                s.line("metadata:");
                s.line("  name: admin-user");
                s.line("  namespace: kubernetes-dashboard");
                s.line("---");
                s.line("apiVersion: rbac.authorization.k8s.io/v1");
                s.line("kind: ClusterRoleBinding");
                s.line("metadata:");
                s.line("  name: admin-user");
                s.line("roleRef:");
                s.line("  apiGroup: rbac.authorization.k8s.io");
                s.line("  kind: ClusterRole");
                s.line("  name: cluster-admin");
                s.line("subjects:");
                s.line("- kind: ServiceAccount");
                s.line("  name: admin-user");
                s.line("  namespace: kubernetes-dashboard");
                s.line("EOF");
                s.blank();
                s.line("echo \"Dashboard token:\"");
                s.line("kubectl -n kubernetes-dashboard create token admin-user");
            }
            Addon::Helm => {
                s.section("Install Helm");
                s.line("curl -fsSL https://raw.githubusercontent.com/helm/helm/main/scripts/get-helm-3 | bash");
            }
            Addon::StorageLocalPath => {
                s.section("Install Local Path Provisioner");
                s.line("kubectl apply -f https://raw.githubusercontent.com/rancher/local-path-provisioner/v0.0.30/deploy/local-path-storage.yaml");
            }
            Addon::StorageLonghorn => {
                s.section("Install Longhorn");
                s.line("kubectl apply -f https://raw.githubusercontent.com/longhorn/longhorn/v1.7.1/deploy/longhorn.yaml");
            }
            Addon::StorageRookCeph => {
                s.section("Install Rook Ceph");
                s.line("kubectl apply -f https://raw.githubusercontent.com/rook/rook/v1.15.0/deploy/examples/common.yaml");
                s.line("kubectl apply -f https://raw.githubusercontent.com/rook/rook/v1.15.0/deploy/examples/crds.yaml");
                s.line("kubectl apply -f https://raw.githubusercontent.com/rook/rook/v1.15.0/deploy/examples/operator.yaml");
            }
        }
    }
}

pub fn generate(config: &Config) -> String {
    match config.format {
        crate::config::ScriptFormat::Bash => generate_bash(config),
        crate::config::ScriptFormat::PowerShell => crate::generator_ps1::generate_ps1(config),
    }
}

fn generate_bash(config: &Config) -> String {
    let mut s = ScriptBuilder::new();

    s.line("#!/usr/bin/env bash");
    s.line("set -euo pipefail");
    s.blank();

    match config.role {
        Some(Role::Master) => match config.distribution {
            Some(Distribution::Kubeadm) => generate_kubeadm_master(&mut s, config),
            Some(Distribution::K3s) => generate_k3s_master(&mut s, config),
            Some(Distribution::Minikube) => generate_minikube(&mut s, config),
            Some(Distribution::Kind) => generate_kind(&mut s, config),
            Some(Distribution::Microk8s) => generate_microk8s(&mut s, config),
            None => {}
        },
        Some(Role::Worker) => match config.distribution {
            Some(Distribution::Kubeadm) => generate_kubeadm_worker(&mut s, config),
            Some(Distribution::K3s) => generate_k3s_worker(&mut s, config),
            Some(Distribution::Minikube) | Some(Distribution::Kind) => {
                s.comment("Minikube/Kind are single-node only; workers not applicable");
            }
            Some(Distribution::Microk8s) => generate_microk8s_worker(&mut s, config),
            None => {}
        },
        None => {}
    }

    s.build()
}

fn generate_kubeadm_master(s: &mut ScriptBuilder, config: &Config) {
    s.section("Common K8s setup");
    s.line("set -euo pipefail");
    s.blank();
    s.line("# Disable swap");
    s.line("sudo swapoff -a");
    s.line("sudo sed -i '/ swap / s/^\\(.*\\)$/#\\1/g' /etc/fstab");
    s.blank();
    s.line("# Load kernel modules");
    s.line("cat <<EOF | sudo tee /etc/modules-load.d/k8s.conf");
    s.line("overlay");
    s.line("br_netfilter");
    s.line("EOF");
    s.line("sudo modprobe overlay");
    s.line("sudo modprobe br_netfilter");
    s.blank();
    s.line("# Configure sysctl");
    s.line("cat <<EOF | sudo tee /etc/sysctl.d/k8s.conf");
    s.line("net.bridge.bridge-nf-call-iptables  = 1");
    s.line("net.bridge.bridge-nf-call-ip6tables = 1");
    s.line("net.ipv4.ip_forward                 = 1");
    s.line("EOF");
    s.line("sudo sysctl --system");
    s.blank();

    append_runtimes_install(s, config);

    s.section("Install kubeadm, kubelet, kubectl");
    s.line("sudo apt-get update");
    s.line("sudo apt-get install -y apt-transport-https ca-certificates curl gpg");
    s.blank();
    s.line("curl -fsSL https://pkgs.k8s.io/core:/stable:/v1.31/deb/Release.key | sudo gpg --dearmor -o /etc/apt/keyrings/kubernetes-apt-keyring.gpg");
    s.line("echo 'deb [signed-by=/etc/apt/keyrings/kubernetes-apt-keyring.gpg] https://pkgs.k8s.io/core:/stable:/v1.31/deb/ /' | sudo tee /etc/apt/sources.list.d/kubernetes.list");
    s.blank();
    s.line("sudo apt-get update");
    s.line("sudo apt-get install -y kubelet kubeadm kubectl");
    s.line("sudo apt-mark hold kubelet kubeadm kubectl");
    s.blank();
    s.line("sudo systemctl enable --now kubelet");
    s.blank();

    s.section("Initialize cluster");
    s.line("sudo kubeadm init --pod-network-cidr=10.244.0.0/16");
    s.blank();
    s.line("mkdir -p $HOME/.kube");
    s.line("sudo cp -i /etc/kubernetes/admin.conf $HOME/.kube/config");
    s.line("sudo chown $(id -u):$(id -g) $HOME/.kube/config");
    s.blank();

    if let Some(cni) = config.cni {
        append_cni_install(s, cni);
    }

    append_addons_install(s, &config.addons);

    s.blank();
    s.section("Output join command for workers");
    s.line("echo");
    s.line("echo \"===========================================\"");
    s.line("echo \"  Cluster initialized successfully!\"");
    s.line("echo \"  Run this on worker nodes to join:\"");
    s.line("echo \"===========================================\"");
    s.line("sudo kubeadm token create --print-join-command");
}

fn generate_kubeadm_worker(s: &mut ScriptBuilder, config: &Config) {
    s.section("Common K8s setup (worker)");
    s.line("sudo swapoff -a");
    s.line("sudo sed -i '/ swap / s/^\\(.*\\)$/#\\1/g' /etc/fstab");
    s.blank();
    s.line("cat <<EOF | sudo tee /etc/modules-load.d/k8s.conf");
    s.line("overlay");
    s.line("br_netfilter");
    s.line("EOF");
    s.line("sudo modprobe overlay");
    s.line("sudo modprobe br_netfilter");
    s.blank();
    s.line("cat <<EOF | sudo tee /etc/sysctl.d/k8s.conf");
    s.line("net.bridge.bridge-nf-call-iptables  = 1");
    s.line("net.bridge.bridge-nf-call-ip6tables = 1");
    s.line("net.ipv4.ip_forward                 = 1");
    s.line("EOF");
    s.line("sudo sysctl --system");
    s.blank();

    append_runtimes_install(s, config);

    s.section("Install kubelet, kubeadm");
    s.line("sudo apt-get update");
    s.line("sudo apt-get install -y apt-transport-https ca-certificates curl gpg");
    s.line("curl -fsSL https://pkgs.k8s.io/core:/stable:/v1.31/deb/Release.key | sudo gpg --dearmor -o /etc/apt/keyrings/kubernetes-apt-keyring.gpg");
    s.line("echo 'deb [signed-by=/etc/apt/keyrings/kubernetes-apt-keyring.gpg] https://pkgs.k8s.io/core:/stable:/v1.31/deb/ /' | sudo tee /etc/apt/sources.list.d/kubernetes.list");
    s.line("sudo apt-get update");
    s.line("sudo apt-get install -y kubelet kubeadm");
    s.line("sudo apt-mark hold kubelet kubeadm");
    s.line("sudo systemctl enable --now kubelet");
    s.blank();

    s.section("Join cluster");
    if let (Some(ip), Some(token)) = (&config.worker_master_ip, &config.worker_token) {
        s.line(format!("sudo kubeadm join {}:6443 --token {}", ip, token));
    } else {
        s.comment("Edit these values with your master IP and join token");
        s.line("MASTER_IP=\"<master-ip>\"");
        s.line("TOKEN=\"<token>\"");
        s.line("sudo kubeadm join ${MASTER_IP}:6443 --token ${TOKEN}");
    }
}

fn generate_k3s_master(s: &mut ScriptBuilder, config: &Config) {
    s.section("Install k3s (master)");
    s.line("curl -sfL https://get.k3s.io | sh -");
    s.blank();
    s.line("mkdir -p $HOME/.kube");
    s.line("sudo cp /etc/rancher/k3s/k3s.yaml $HOME/.kube/config");
    s.line("sudo chown $(id -u):$(id -g) $HOME/.kube/config");
    s.blank();
    s.line("echo \"K3S_TOKEN=$(sudo cat /var/lib/rancher/k3s/server/node-token)\"");
    s.line("echo \"K3S_URL=https://$(hostname -I | awk '{print $1}'):6443\"");
    s.blank();

    append_addons_install(s, &config.addons);
}

fn generate_k3s_worker(s: &mut ScriptBuilder, config: &Config) {
    s.section("Install k3s (worker)");
    if let (Some(ip), Some(token)) = (&config.worker_master_ip, &config.worker_token) {
        s.line(format!(
            "curl -sfL https://get.k3s.io | K3S_URL=https://{}:6443 K3S_TOKEN={} sh -",
            ip, token
        ));
    } else {
        s.comment("Set these variables with your master details");
        s.line("K3S_URL=\"https://<master-ip>:6443\"");
        s.line("K3S_TOKEN=\"<token>\"");
        s.line("curl -sfL https://get.k3s.io | K3S_URL=${K3S_URL} K3S_TOKEN=${K3S_TOKEN} sh -");
    }
}

fn generate_minikube(s: &mut ScriptBuilder, config: &Config) {
    s.section("Install Minikube");
    s.line("curl -LO https://storage.googleapis.com/minikube/releases/latest/minikube-linux-amd64");
    s.line("sudo install minikube-linux-amd64 /usr/local/bin/minikube");
    s.line("rm minikube-linux-amd64");
    s.blank();

    if config.runtimes.iter().any(|r| matches!(r, Runtime::Docker)) {
        s.section("Install Docker");
        s.line("sudo apt-get update");
        s.line("sudo apt-get install -y docker.io");
        s.line("sudo systemctl enable --now docker");
        s.line("sudo usermod -aG docker $USER");
        s.line("minikube start --driver=docker");
    } else {
        s.line("minikube start --driver=none");
    }
    s.blank();

    if let Some(cni) = config.cni {
        let cni_name = match cni {
            Cni::Calico => "calico",
            Cni::Flannel => "flannel",
            Cni::Cilium => "cilium",
            Cni::Weave => "weave",
        };
        s.line(format!("minikube addons enable {}", cni_name));
    }

    append_addons_install(s, &config.addons);

    s.line("");
    s.line("echo \"Minikube status:\"");
    s.line("minikube status");
}

fn generate_kind(s: &mut ScriptBuilder, config: &Config) {
    s.section("Install Kind");
    s.line("# Install Kind binary");
    s.line("curl -Lo ./kind https://kind.sigs.k8s.io/dl/v0.24.0/kind-linux-amd64");
    s.line("chmod +x ./kind");
    s.line("sudo mv ./kind /usr/local/bin/kind");
    s.blank();
    s.line("# Install Docker");
    s.line("sudo apt-get update");
    s.line("sudo apt-get install -y docker.io");
    s.line("sudo systemctl enable --now docker");
    s.blank();

    if let Some(cni) = config.cni {
        s.section("Create Kind cluster with custom CNI");
        s.line("cat <<EOF | kind create cluster --config=-");
        s.line("kind: Cluster");
        s.line("apiVersion: kind.x-k8s.io/v1alpha4");
        s.line("networking:");
        s.line("  disableDefaultCNI: true");
        s.line("EOF");
        s.blank();
        append_cni_install(s, cni);
    } else {
        s.line("kind create cluster");
    }
    s.blank();

    append_addons_install(s, &config.addons);
}

fn generate_microk8s(s: &mut ScriptBuilder, config: &Config) {
    s.section("Install MicroK8s");
    s.line("sudo snap install microk8s --classic");
    s.line("sudo usermod -aG microk8s $USER");
    s.line("sudo chown -f -R $USER ~/.kube");
    s.blank();
    s.line("sudo microk8s enable dns storage");
    s.blank();

    if let Some(cni) = config.cni {
        let plugin = match cni {
            Cni::Calico => "community",
            Cni::Flannel | Cni::Cilium | Cni::Weave => "dns",
        };
        s.line(format!(
            "sudo microk8s enable {}:{}",
            plugin,
            match cni {
                Cni::Calico => "calico",
                Cni::Flannel => "flannel",
                Cni::Cilium => "cilium",
                Cni::Weave => "weave",
            }
        ));
    }

    for addon in &config.addons {
        match addon {
            Addon::Dashboard => {
                s.line("sudo microk8s enable dashboard");
                s.line("sudo microk8s kubectl -n kube-system create token admin-user 2>/dev/null || true");
            }
            Addon::MetricsServer => {
                s.line("sudo microk8s enable metrics-server");
            }
            Addon::IngressNginx => {
                s.line("sudo microk8s enable ingress");
            }
            Addon::Helm => {
                s.line("sudo microk8s enable helm3");
            }
            Addon::StorageLocalPath => {
                s.line("sudo microk8s enable hostpath-storage");
            }
            _ => {
                s.comment(format!(
                    "Addon {:?} not available as MicroK8s addon, skipping",
                    addon
                ));
            }
        }
    }

    s.blank();
    s.line("alias kubectl='sudo microk8s kubectl'");
    s.line("echo \"MicroK8s is running. Use: microk8s status --wait-ready\"");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn master_config(distribution: Distribution) -> Config {
        Config {
            os: Some(Os::Ubuntu),
            distribution: Some(distribution),
            role: Some(Role::Master),
            runtimes: vec![Runtime::Containerd],
            cni: Some(Cni::Flannel),
            addons: vec![Addon::Helm, Addon::MetricsServer],
            worker_master_ip: None,
            worker_token: None,
            script_path: "test.sh".to_string(),
            execute_after: false,
            format: ScriptFormat::Bash,
            package_manager: PackageManager::Winget,
        }
    }

    fn worker_config(distribution: Distribution) -> Config {
        Config {
            os: Some(Os::Ubuntu),
            distribution: Some(distribution),
            role: Some(Role::Worker),
            runtimes: vec![Runtime::Containerd],
            cni: None,
            addons: vec![],
            worker_master_ip: Some("10.0.0.1".to_string()),
            worker_token: Some("token123".to_string()),
            script_path: "test.sh".to_string(),
            execute_after: false,
            format: ScriptFormat::Bash,
            package_manager: PackageManager::Winget,
        }
    }

    #[test]
    fn script_starts_with_shebang() {
        let config = master_config(Distribution::Kubeadm);
        let script = generate(&config);
        assert!(script.starts_with("#!/usr/bin/env bash\n"));
    }

    #[test]
    fn kubeadm_master_contains_key_sections() {
        let config = master_config(Distribution::Kubeadm);
        let script = generate(&config);
        assert!(script.contains("kubeadm init"));
        assert!(script.contains("kubeadm token create --print-join-command"));
        assert!(script.contains("kubelet kubeadm kubectl"));
        assert!(script.contains("containerd"));
        assert!(script.contains("Flannel"));
        assert!(script.contains("Helm"));
        assert!(script.contains("Metrics Server"));
    }

    #[test]
    fn kubeadm_master_no_cni_skip_cni_section() {
        let mut config = master_config(Distribution::Kubeadm);
        config.cni = None;
        let script = generate(&config);
        assert!(!script.contains("Install CNI:"));
    }

    #[test]
    fn kubeadm_master_no_addons_skip_addons() {
        let mut config = master_config(Distribution::Kubeadm);
        config.addons = vec![];
        let script = generate(&config);
        assert!(!script.contains("Install Helm"));
        assert!(!script.contains("Install Metrics Server"));
    }

    #[test]
    fn kubeadm_worker_contains_join() {
        let config = worker_config(Distribution::Kubeadm);
        let script = generate(&config);
        assert!(script.contains("kubeadm join"));
        assert!(script.contains("10.0.0.1:6443"));
        assert!(script.contains("token123"));
        assert!(!script.contains("kubeadm init"));
    }

    #[test]
    fn kubeadm_worker_no_ip_token_fallback() {
        let mut config = worker_config(Distribution::Kubeadm);
        config.worker_master_ip = None;
        config.worker_token = None;
        let script = generate(&config);
        assert!(script.contains("<master-ip>"));
        assert!(script.contains("<token>"));
    }

    #[test]
    fn k3s_master_contains_install() {
        let config = master_config(Distribution::K3s);
        let script = generate(&config);
        assert!(script.contains("get.k3s.io"));
        assert!(script.contains("K3S_TOKEN"));
        assert!(script.contains("K3S_URL"));
    }

    #[test]
    fn k3s_worker_contains_url_token() {
        let config = worker_config(Distribution::K3s);
        let script = generate(&config);
        assert!(script.contains("K3S_URL"));
        assert!(script.contains("K3S_TOKEN"));
    }

    #[test]
    fn minikube_master_contains_start() {
        let mut config = master_config(Distribution::Minikube);
        config.runtimes = vec![Runtime::Docker];
        let script = generate(&config);
        assert!(script.contains("minikube-linux-amd64"));
        assert!(script.contains("minikube start"));
        assert!(script.contains("--driver=docker"));
    }

    #[test]
    fn minikube_master_no_docker_uses_none_driver() {
        let mut config = master_config(Distribution::Minikube);
        config.runtimes = vec![Runtime::Containerd];
        let script = generate(&config);
        assert!(script.contains("--driver=none"));
    }

    #[test]
    fn kind_master_contains_cluster_creation() {
        let config = master_config(Distribution::Kind);
        let script = generate(&config);
        assert!(script.contains("kind create cluster"));
        assert!(script.contains("kind.x-k8s.io/v1alpha4"));
    }

    #[test]
    fn microk8s_master_contains_snap_install() {
        let config = master_config(Distribution::Microk8s);
        let script = generate(&config);
        assert!(script.contains("snap install microk8s"));
        assert!(script.contains("microk8s enable dns storage"));
    }

    #[test]
    fn microk8s_worker_contains_join() {
        let config = worker_config(Distribution::Microk8s);
        let script = generate(&config);
        assert!(script.contains("microk8s join"));
        assert!(script.contains("10.0.0.1:25000/token123"));
    }

    #[test]
    fn minikube_kind_worker_not_applicable() {
        let config = worker_config(Distribution::Minikube);
        let script = generate(&config);
        assert!(script.contains("single-node only"));

        let config2 = worker_config(Distribution::Kind);
        let script2 = generate(&config2);
        assert!(script2.contains("single-node only"));
    }

    #[test]
    fn script_builder_creates_valid_output() {
        let mut s = ScriptBuilder::new();
        s.line("echo hello");
        s.blank();
        s.section("test section");
        s.comment("this is a comment");
        s.line("exit 0");
        let result = s.build();
        assert_eq!(
            result,
            "echo hello\n\n\n# --- test section ---\n\n# this is a comment\nexit 0\n"
        );
    }

    #[test]
    fn generate_dispatches_to_ps1_for_powershell_format() {
        let mut config = master_config(Distribution::Kind);
        config.format = crate::config::ScriptFormat::PowerShell;
        let script = generate(&config);
        assert!(script.contains("Administrator"));
        assert!(script.contains("kind create cluster"));
    }

    #[test]
    fn generate_dispatches_to_bash_by_default() {
        let config = master_config(Distribution::Kind);
        let script = generate(&config);
        assert!(script.starts_with("#!/usr/bin/env bash"));
        assert!(script.contains("kind create cluster"));
    }
}

fn generate_microk8s_worker(s: &mut ScriptBuilder, config: &Config) {
    s.section("Join MicroK8s cluster");
    s.line("sudo snap install microk8s --classic");
    s.blank();
    if let (Some(ip), Some(token)) = (&config.worker_master_ip, &config.worker_token) {
        s.line(format!("sudo microk8s join {}:25000/{}", ip, token));
    } else {
        s.comment("Edit with your master IP and token");
        s.line("MASTER_IP=\"<master-ip>\"");
        s.line("TOKEN=\"<token>\"");
        s.line("sudo microk8s join ${MASTER_IP}:25000/${TOKEN}");
    }
}
