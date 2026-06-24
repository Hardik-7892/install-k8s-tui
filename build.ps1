$ErrorActionPreference = "Stop"
$CargoToml = "Cargo.toml"
$DistDir = "dist"

# Read current version
$content = Get-Content $CargoToml -Raw
$match = [regex]::Match($content, 'version = "(\d+)\.(\d+)\.(\d+)"')
if (-not $match.Success) { throw "Could not find version in Cargo.toml" }

$major = [int]$match.Groups[1].Value
$minor = [int]$match.Groups[2].Value
$patch = [int]$match.Groups[3].Value + 1
$newVersion = "$major.$minor.$patch"

Write-Host "Bumping version: $($match.Groups[0].Value.Split('"')[1]) -> $newVersion"
$content = $content -replace 'version = "\d+\.\d+\.\d+"', "version = `"$newVersion`""
Set-Content $CargoToml -Value $content -NoNewline

# Build release
Write-Host "Building release..."
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "Build failed" }

# Determine platform suffix
$arch = if ([Environment]::Is64BitOperatingSystem) { "x86_64" } else { "i686" }
$os = "windows"
$ext = ".exe"

$binaryName = "k8s-installer${ext}"
$archiveName = "k8s-installer-v${newVersion}-${arch}-${os}"

# Copy to dist
New-Item -ItemType Directory -Path $DistDir -Force | Out-Null
Copy-Item "target\release\${binaryName}" "${DistDir}\${archiveName}${ext}"
Copy-Item "target\release\${binaryName}" "${DistDir}\k8s-installer-latest${ext}"

Write-Host ""
Write-Host "Done! v${newVersion} built."
Write-Host "  ${DistDir}\${archiveName}${ext}"
Write-Host "  ${DistDir}\k8s-installer-latest${ext}"
