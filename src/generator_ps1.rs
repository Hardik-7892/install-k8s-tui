use crate::config::*;

struct Ps1Builder {
    lines: Vec<String>,
}

impl Ps1Builder {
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

fn append_self_elevate(s: &mut Ps1Builder) {
    s.section("Self-elevate to Administrator");
    s.line("# Check if running as Administrator, restart if not");
    s.line("if (-NOT ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole] 'Administrator')) {");
    s.line("    Write-Host 'Not running as Administrator. Restarting with elevation...' -ForegroundColor Yellow");
    s.line("    $arguments = '-NoProfile -ExecutionPolicy Bypass -File \"' + $MyInvocation.MyCommand.Path + '\" ' + ($MyInvocation.BoundParameters.Keys | ForEach-Object { \"-$_ $($MyInvocation.BoundParameters[$_])\" })");
    s.line("    Start-Process powershell.exe -Verb RunAs -ArgumentList $arguments");
    s.line("    exit");
    s.line("}");
    s.line("Write-Host 'Running with Administrator privileges' -ForegroundColor Green");
}

fn append_docker_check(s: &mut Ps1Builder, config: &Config) {
    s.section("Check/Install Docker Desktop");
    s.line("Write-Host 'Checking Docker Desktop...' -ForegroundColor Cyan");
    s.line("$dockerInstalled = Get-Command docker -ErrorAction SilentlyContinue");
    s.line("if (-not $dockerInstalled) {");
    s.line("    Write-Host 'Docker Desktop is not installed.' -ForegroundColor Yellow");
    s.line("    $title = 'Docker Desktop Required'");
    s.line("    $message = 'Docker Desktop is required for this script. Install now?'");
    s.line("    $yes = New-Object System.Management.Automation.Host.ChoiceDescription '&Yes', 'Install Docker Desktop'");
    s.line("    $no = New-Object System.Management.Automation.Host.ChoiceDescription '&No', 'Exit script'");
    s.line("    $choice = $Host.UI.PromptForChoice($title, $message, @($yes, $no), 0)");
    s.line("    if ($choice -eq 0) {");
    match config.package_manager {
        PackageManager::Winget => {
            s.line("        Write-Host 'Installing Docker Desktop via winget...' -ForegroundColor Cyan");
            s.line("        winget install Docker.DockerDesktop --accept-package-agreements --accept-source-agreements");
            s.line("        Write-Host 'Docker Desktop installed. Please restart your computer when prompted.' -ForegroundColor Green");
            s.line("        Write-Host 'After restart, run this script again.' -ForegroundColor Yellow");
            s.line("        exit");
        }
        PackageManager::Chocolatey => {
            s.line("        Write-Host 'Installing Docker Desktop via Chocolatey...' -ForegroundColor Cyan");
            s.line("        choco install docker-desktop -y");
            s.line("        Write-Host 'Docker Desktop installed. Please restart your computer when prompted.' -ForegroundColor Green");
            s.line("        Write-Host 'After restart, run this script again.' -ForegroundColor Yellow");
            s.line("        exit");
        }
        PackageManager::Scoop => {
            s.line(
                "        Write-Host 'Installing Docker Desktop via Scoop...' -ForegroundColor Cyan",
            );
            s.line("        scoop install docker");
            s.line("        if ($LASTEXITCODE -ne 0) {");
            s.line("            Write-Host 'Scoop install failed. Please install Docker Desktop manually from https://docs.docker.com/desktop/' -ForegroundColor Red");
            s.line("            exit 1");
            s.line("        }");
            s.line(
                "        Write-Host 'Docker installed. Starting Docker...' -ForegroundColor Cyan",
            );
        }
        PackageManager::Direct => {
            s.line("        Write-Host 'Please download and install Docker Desktop from:' -ForegroundColor Yellow");
            s.line("        Write-Host '  https://docs.docker.com/desktop/setup/install/windows-install/' -ForegroundColor Cyan");
            s.line("        Write-Host 'After installing, restart your computer and run this script again.' -ForegroundColor Yellow");
            s.line("        exit");
        }
    }
    s.line("    } else {");
    s.line("        Write-Host 'Docker Desktop is required. Exiting.' -ForegroundColor Red");
    s.line("        exit 1");
    s.line("    }");
    s.line("} else {");
    s.line("    Write-Host 'Docker Desktop is installed.' -ForegroundColor Green");
    s.line("}");
    s.blank();
    s.line("Write-Host 'Waiting for Docker Desktop to start...' -ForegroundColor Cyan");
    s.line("$dockerReady = $false");
    s.line("for ($i = 0; $i -lt 60; $i++) {");
    s.line("    $status = docker info --format '{{.ServerVersion}}' 2>$null");
    s.line("    if ($status) {");
    s.line("        $dockerReady = $true");
    s.line("        break");
    s.line("    }");
    s.line("    Write-Host '.' -NoNewline");
    s.line("    Start-Sleep -Seconds 2");
    s.line("}");
    s.line("if (-not $dockerReady) {");
    s.line("    Write-Host 'Docker Desktop did not start in time. Please start it manually.' -ForegroundColor Red");
    s.line("    exit 1");
    s.line("}");
    s.blank();
    s.line("Write-Host 'Docker Desktop is running.' -ForegroundColor Green");
}

fn append_install_tool(
    s: &mut Ps1Builder,
    tool: &str,
    kind_url: &str,
    minikube_url: &str,
    config: &Config,
) {
    let url = match tool {
        "kind" => kind_url,
        "minikube" => minikube_url,
        _ => "",
    };

    let exe = match tool {
        "kind" => "kind.exe",
        "minikube" => "minikube.exe",
        _ => "",
    };

    s.section(format!("Install {} (Windows)", tool));
    s.line(format!(
        "Write-Host 'Checking {}...' -ForegroundColor Cyan",
        tool
    ));
    s.line(format!(
        "$installed = Get-Command {} -ErrorAction SilentlyContinue",
        tool
    ));
    s.line("if (-not $installed) {");
    s.line("    $directDownload = $true");
    match config.package_manager {
        PackageManager::Winget => {
            s.line("    Write-Host 'Trying winget...' -ForegroundColor Cyan");
            s.line(format!("    winget install {} --accept-package-agreements --accept-source-agreements 2>`$null", exe));
            s.line("    if ($LASTEXITCODE -eq 0) {");
            s.line("        $directDownload = $false");
            s.line(format!(
                "        Write-Host \"{} installed via winget.\" -ForegroundColor Green",
                tool
            ));
            s.line("    } else {");
            s.line("        Write-Host 'winget failed.' -ForegroundColor Yellow");
            s.line("    }");
        }
        PackageManager::Chocolatey => {
            s.line("    Write-Host 'Trying Chocolatey...' -ForegroundColor Cyan");
            s.line(format!("    choco install {} -y", tool));
            s.line("    if ($LASTEXITCODE -eq 0) {");
            s.line("        $directDownload = $false");
            s.line(format!(
                "        Write-Host \"{} installed via Chocolatey.\" -ForegroundColor Green",
                tool
            ));
            s.line("    } else {");
            s.line("        Write-Host 'Chocolatey failed.' -ForegroundColor Yellow");
            s.line("    }");
        }
        PackageManager::Scoop => {
            s.line("    Write-Host 'Trying Scoop...' -ForegroundColor Cyan");
            s.line(format!("    scoop install {}", tool));
            s.line("    if ($LASTEXITCODE -eq 0) {");
            s.line("        $directDownload = $false");
            s.line(format!(
                "        Write-Host \"{} installed via Scoop.\" -ForegroundColor Green",
                tool
            ));
            s.line("    } else {");
            s.line("        Write-Host 'Scoop failed.' -ForegroundColor Yellow");
            s.line("    }");
        }
        PackageManager::Direct => {}
    }
    s.line("    if ($directDownload) {");
    s.line(format!(
        "        Write-Host 'Downloading {} from GitHub releases...' -ForegroundColor Cyan",
        tool
    ));
    s.line(format!("        `$downloadUrl = '{}'", url));
    s.line("        $outPath = \"$env:TEMP\\$(Split-Path -Leaf $downloadUrl)\"");
    s.line("        Invoke-WebRequest -Uri $downloadUrl -OutFile $outPath");
    s.line(format!(
        "        `$installDir = \"`$env:ProgramFiles\\{}\"",
        tool
    ));
    s.line("        New-Item -ItemType Directory -Path $installDir -Force | Out-Null");
    s.line(format!(
        "        Move-Item -Path `$outPath -Destination \"`$installDir\\{}.exe\" -Force",
        tool
    ));
    s.line("        Remove-Item $outPath -Force -ErrorAction SilentlyContinue");
    s.line("    }");
    s.line("}");
    s.blank();
    s.line(format!(
        "Write-Host '{} is ready.' -ForegroundColor Green",
        tool
    ));
}

fn generate_kind_ps1(s: &mut Ps1Builder, config: &Config) {
    append_self_elevate(s);
    append_docker_check(s, config);
    append_install_tool(
        s,
        "kind",
        "https://kind.sigs.k8s.io/dl/v0.24.0/kind-windows-amd64",
        "",
        config,
    );

    if let Some(cni) = config.cni {
        s.section("Create Kind cluster with custom CNI");
        s.line("Write-Host 'Creating Kind cluster with custom CNI configuration...' -ForegroundColor Cyan");
        s.line("@'");
        s.line("kind: Cluster");
        s.line("apiVersion: kind.x-k8s.io/v1alpha4");
        s.line("networking:");
        s.line("  disableDefaultCNI: true");
        s.line("'@ | kind create cluster --config=-");
        s.blank();
        s.line("Write-Host 'Waiting for cluster to be ready...' -ForegroundColor Cyan");
        s.line("Start-Sleep -Seconds 10");
        s.blank();
        append_cni_ps1(s, cni);
    } else {
        s.section("Create Kind cluster");
        s.line("Write-Host 'Creating Kind cluster...' -ForegroundColor Cyan");
        s.line("kind create cluster");
        s.line("Write-Host 'Waiting for cluster to be ready...' -ForegroundColor Cyan");
        s.line("Start-Sleep -Seconds 10");
    }

    s.blank();
    append_addons_ps1(s, &config.addons);

    s.blank();
    s.line("Write-Host '===========================================' -ForegroundColor Green");
    s.line("Write-Host '  Kind cluster is ready!' -ForegroundColor Green");
    s.line("Write-Host '===========================================' -ForegroundColor Green");
    s.line("kubectl get nodes");
}

fn generate_minikube_ps1(s: &mut Ps1Builder, config: &Config) {
    append_self_elevate(s);
    append_docker_check(s, config);
    append_install_tool(
        s,
        "minikube",
        "",
        "https://github.com/kubernetes/minikube/releases/latest/download/minikube-windows-amd64.exe",
        config,
    );

    let cni_flag = match config.cni {
        Some(Cni::Calico) => " --cni=calico",
        Some(Cni::Flannel) => " --cni=flannel",
        Some(Cni::Cilium) => " --cni=cilium",
        Some(Cni::Weave) => " --cni=weave",
        None => "",
    };

    s.section("Start Minikube");
    s.line("Write-Host 'Starting Minikube with Docker driver...' -ForegroundColor Cyan");
    s.line(format!("minikube start --driver=docker{}", cni_flag));
    s.blank();
    s.line("Write-Host 'Waiting for Minikube to be ready...' -ForegroundColor Cyan");
    s.line("minikube status");

    s.blank();
    append_addons_ps1(s, &config.addons);

    s.blank();
    s.line("Write-Host '===========================================' -ForegroundColor Green");
    s.line("Write-Host '  Minikube cluster is ready!' -ForegroundColor Green");
    s.line("Write-Host '===========================================' -ForegroundColor Green");
    s.line("kubectl get nodes");
}

fn append_cni_ps1(s: &mut Ps1Builder, cni: Cni) {
    let url = match cni {
        Cni::Calico => "https://raw.githubusercontent.com/projectcalico/calico/v3.28/manifests/calico.yaml",
        Cni::Flannel => "https://raw.githubusercontent.com/flannel-io/flannel/master/Documentation/kube-flannel.yml",
        Cni::Cilium => "", // Cilium handled separately
        Cni::Weave => "https://github.com/weaveworks/weave/releases/download/v2.8.1/weave-daemonset-k8s.yaml",
    };

    match cni {
        Cni::Cilium => {
            s.section("Install Cilium CNI");
            s.line("Write-Host 'Installing Cilium CLI...' -ForegroundColor Cyan");
            s.line("$ciliumUrl = 'https://github.com/cilium/cilium-cli/releases/latest/download/cilium-windows-amd64.tar.gz'");
            s.line("$outDir = \"$env:TEMP\\cilium\"");
            s.line("New-Item -ItemType Directory -Path $outDir -Force | Out-Null");
            s.line("$tarPath = \"$outDir\\cilium.tar.gz\"");
            s.line("Invoke-WebRequest -Uri $ciliumUrl -OutFile $tarPath");
            s.line("tar -xzf $tarPath -C $outDir");
            s.line("Move-Item \"$outDir\\cilium.exe\" \"$env:ProgramFiles\\cilium\\cilium.exe\" -Force");
            s.line("Remove-Item $outDir -Recurse -Force");
            s.line("cilium install");
        }
        _ => {
            let name = match cni {
                Cni::Calico => "Calico",
                Cni::Flannel => "Flannel",
                _ => "CNI",
            };
            s.section(format!("Install {} CNI", name));
            s.line(format!("kubectl apply -f \"{}\"", url));
        }
    }
}

fn append_addons_ps1(s: &mut Ps1Builder, addons: &[Addon]) {
    for addon in addons {
        match addon {
            Addon::Helm => {
                s.section("Install Helm");
                s.line("Write-Host 'Installing Helm...' -ForegroundColor Cyan");
                s.line("$helmUrl = 'https://raw.githubusercontent.com/helm/helm/main/scripts/get-helm-3'");
                s.line("Invoke-WebRequest -Uri $helmUrl -OutFile \"$env:TEMP\\get-helm.ps1\"");
                s.line("& \"$env:TEMP\\get-helm.ps1\"");
                s.line(
                    "Remove-Item \"$env:TEMP\\get-helm.ps1\" -Force -ErrorAction SilentlyContinue",
                );
            }
            Addon::MetricsServer => {
                s.section("Install Metrics Server");
                s.line("kubectl apply -f https://github.com/kubernetes-sigs/metrics-server/releases/latest/download/components.yaml");
            }
            Addon::Dashboard => {
                s.section("Install Kubernetes Dashboard");
                s.line("kubectl apply -f https://raw.githubusercontent.com/kubernetes/dashboard/v3.0.0-alpha0/charts/kubernetes-dashboard.yaml");
                s.blank();
                s.line("Write-Host 'Creating admin user for dashboard...' -ForegroundColor Cyan");
                s.line("@'");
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
                s.line("'@ | kubectl apply -f -");
                s.blank();
                s.line("Write-Host 'Dashboard token:' -ForegroundColor Yellow");
                s.line("kubectl -n kubernetes-dashboard create token admin-user");
            }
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

pub fn generate_ps1(config: &Config) -> String {
    let mut s = Ps1Builder::new();

    s.line("@'");
    s.line("<#");
    s.line(".SYNOPSIS");
    s.line("    Kubernetes cluster setup script (Windows PowerShell)");
    s.line(".DESCRIPTION");
    s.line("    Generated by k8s-installer. Sets up a local Kubernetes cluster");
    s.line("    using Docker Desktop on Windows.");
    s.line("#>");
    s.line("'@");
    s.blank();

    match (config.role, config.distribution) {
        (Some(Role::Master), Some(Distribution::Kind)) => {
            generate_kind_ps1(&mut s, config);
        }
        (Some(Role::Master), Some(Distribution::Minikube)) => {
            generate_minikube_ps1(&mut s, config);
        }
        _ => {
            s.comment("PowerShell is only supported for kind and minikube (master) on Windows.");
            s.comment(
                "Falling back to bash script generation. Use --format bash for this configuration.",
            );
        }
    }

    s.build()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn master_config(distribution: Distribution) -> Config {
        Config {
            os: Some(Os::Ubuntu),
            distribution: Some(distribution),
            role: Some(Role::Master),
            runtimes: vec![],
            cni: Some(Cni::Flannel),
            addons: vec![],
            worker_master_ip: None,
            worker_token: None,
            script_path: "install-k8s.ps1".to_string(),
            execute_after: false,
            format: ScriptFormat::PowerShell,
            package_manager: PackageManager::Winget,
        }
    }

    #[test]
    fn kind_ps1_contains_elevation() {
        let config = master_config(Distribution::Kind);
        let script = generate_ps1(&config);
        assert!(script.contains("Administrator"));
        assert!(script.contains("RunAs"));
    }

    #[test]
    fn kind_ps1_contains_docker_check() {
        let config = master_config(Distribution::Kind);
        let script = generate_ps1(&config);
        assert!(script.contains("Docker Desktop"));
        assert!(script.contains("docker info"));
    }

    #[test]
    fn kind_ps1_contains_cluster_create() {
        let config = master_config(Distribution::Kind);
        let script = generate_ps1(&config);
        assert!(script.contains("kind create cluster"));
        assert!(script.contains("kind-windows-amd64"));
    }

    #[test]
    fn minikube_ps1_contains_start() {
        let config = master_config(Distribution::Minikube);
        let script = generate_ps1(&config);
        assert!(script.contains("minikube start"));
        assert!(script.contains("--driver=docker"));
        assert!(script.contains("minikube-windows-amd64"));
    }

    #[test]
    fn kind_ps1_with_cni() {
        let mut config = master_config(Distribution::Kind);
        config.cni = Some(Cni::Calico);
        let script = generate_ps1(&config);
        assert!(script.contains("disableDefaultCNI"));
        assert!(script.contains("calico.yaml"));
    }

    #[test]
    fn minikube_ps1_with_cni() {
        let mut config = master_config(Distribution::Minikube);
        config.cni = Some(Cni::Cilium);
        let script = generate_ps1(&config);
        assert!(script.contains("--cni=cilium"));
    }

    #[test]
    fn ps1_fallback_for_unsupported() {
        let mut config = master_config(Distribution::Kubeadm);
        config.format = ScriptFormat::PowerShell;
        let script = generate_ps1(&config);
        assert!(script.contains("only supported for kind and minikube"));
    }

    #[test]
    fn minikube_ps1_with_addons() {
        let mut config = master_config(Distribution::Minikube);
        config.addons = vec![Addon::Helm, Addon::MetricsServer];
        let script = generate_ps1(&config);
        assert!(script.contains("get-helm.ps1"));
        assert!(script.contains("metrics-server"));
    }

    #[test]
    fn kind_ps1_winget_install() {
        let config = master_config(Distribution::Kind);
        let script = generate_ps1(&config);
        assert!(script.contains("winget install"));
    }

    #[test]
    fn kind_ps1_chocolatey_install() {
        let mut config = master_config(Distribution::Kind);
        config.package_manager = PackageManager::Chocolatey;
        let script = generate_ps1(&config);
        assert!(script.contains("choco install"));
    }
}
