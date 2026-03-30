#!/usr/bin/env bash
#
# Provision a fresh Ubuntu 22.04/24.04 bare metal machine for fruit-rollout benchmarking.
# Run as root (or with sudo) on the target machine.
#
# Usage:
#   curl -sSf <raw-url-to-this-script> | bash
#   # or
#   scp scripts/provision.sh root@<host>: && ssh root@<host> bash provision.sh
#
set -euo pipefail

REPO="https://github.com/sestinj/fruit-rollout.git"
BRANCH="claude/review-prime-rl-system-6gHYj"
WORK_DIR="/opt/fruit-rollout"
TRACES_DIR="/opt/fruit-rollout/traces"
EPOCH_DIR="/opt/swebench-images"

# ---------- Colors ----------
red()   { echo -e "\033[0;31m$*\033[0m"; }
green() { echo -e "\033[0;32m$*\033[0m"; }
blue()  { echo -e "\033[0;34m$*\033[0m"; }

# ---------- Checks ----------
if [[ $EUID -ne 0 ]]; then
  red "Error: run as root (sudo bash provision.sh)"
  exit 1
fi

blue "=== fruit-rollout benchmark machine provisioning ==="
echo "Detected: $(uname -r) on $(lsb_release -ds 2>/dev/null || cat /etc/os-release | grep PRETTY_NAME | cut -d= -f2)"
echo "CPUs: $(nproc), RAM: $(free -h | awk '/Mem:/{print $2}')"
echo ""

# ---------- 1. System packages ----------
blue "[1/7] Installing system packages..."
apt-get update -qq
apt-get install -y -qq \
  build-essential \
  git \
  curl \
  pkg-config \
  libssl-dev \
  python3 \
  python3-pip \
  python3-venv \
  jq \
  htop \
  iotop \
  sysstat \
  fio \
  blktrace \
  bpftrace \
  linux-tools-common \
  linux-tools-$(uname -r) 2>/dev/null || true  # perf tools, may not exist for all kernels

green "  Done."

# ---------- 2. Docker ----------
blue "[2/7] Installing Docker..."
if command -v docker &>/dev/null; then
  echo "  Docker already installed: $(docker --version)"
else
  curl -fsSL https://get.docker.com | sh
  systemctl enable --now docker
  echo "  Installed: $(docker --version)"
fi

# Verify Docker works
docker info >/dev/null 2>&1 || { red "Docker daemon not running"; exit 1; }
green "  Done."

# ---------- 3. Rust toolchain ----------
blue "[3/7] Installing Rust toolchain..."
if command -v rustc &>/dev/null; then
  echo "  Rust already installed: $(rustc --version)"
else
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
  source "$HOME/.cargo/env"
  echo "  Installed: $(rustc --version)"
fi
# Ensure cargo is on PATH for rest of script
export PATH="$HOME/.cargo/bin:$PATH"
green "  Done."

# ---------- 4. Clone and build fruit-rollout ----------
blue "[4/7] Cloning and building fruit-rollout..."
if [[ -d "$WORK_DIR/.git" ]]; then
  echo "  Repo exists, pulling latest..."
  cd "$WORK_DIR"
  git fetch origin "$BRANCH"
  git checkout "$BRANCH"
  git pull origin "$BRANCH"
else
  git clone --branch "$BRANCH" "$REPO" "$WORK_DIR"
  cd "$WORK_DIR"
fi

cargo build --release
green "  Built: $(ls -lh target/release/fruit-rollout | awk '{print $5, $9}')"

# ---------- 5. Convert trajectories ----------
blue "[5/7] Converting SWE-smith trajectories..."
mkdir -p "$TRACES_DIR/kwai"

python3 -m venv /opt/fruit-rollout/.venv
source /opt/fruit-rollout/.venv/bin/activate
pip install -q datasets

if [[ $(ls "$TRACES_DIR/kwai/"*.json 2>/dev/null | wc -l) -ge 100 ]]; then
  echo "  Traces already exist, skipping conversion."
else
  python3 scripts/convert_trajectories.py \
    --dataset kwai \
    --out "$TRACES_DIR/kwai/" \
    --limit 1000 \
    --min-steps 3
  echo "  Converted $(ls "$TRACES_DIR/kwai/"*.json | wc -l) traces."
fi

deactivate
green "  Done."

# ---------- 6. Pull Epoch AI SWE-bench Docker images ----------
blue "[6/7] Pulling Epoch AI SWE-bench Docker images..."
echo "  This downloads ~67 GB. Ctrl+C to skip if you want to do this later."
echo "  Images from: https://github.com/epoch-research/SWE-bench"
echo ""

# Pull a small subset first to validate Docker works, then optionally pull all
# The Epoch AI images use the format: ghcr.io/epoch-research/swe-bench/<instance_id>
# For now, pull a few representative images to test the Docker backend

# Check if we have any SWE-bench images already
EXISTING=$(docker images --format '{{.Repository}}' | grep -c "swebench\|epoch" || true)
if [[ "$EXISTING" -gt 0 ]]; then
  echo "  Found $EXISTING existing SWE-bench images."
else
  echo "  To pull all Epoch AI images later, run:"
  echo "    git clone https://github.com/epoch-research/SWE-bench.git /opt/epoch-swebench"
  echo "    cd /opt/epoch-swebench && python3 pull_images.py"
  echo ""
  echo "  For quick testing, pulling a single image (python:3.11-slim as baseline)..."
  docker pull python:3.11-slim
fi

green "  Done."

# ---------- 7. Verify everything works ----------
blue "[7/7] Running verification..."

cd "$WORK_DIR"

echo "  Checking overlayfs support..."
if modprobe overlay 2>/dev/null; then
  green "    overlayfs: supported"
else
  red "    overlayfs: not available (some benchmarks will fail)"
fi

echo "  Checking cgroups v2..."
if [[ -f /sys/fs/cgroup/cgroup.controllers ]]; then
  green "    cgroups v2: enabled"
else
  echo "    cgroups v1 (v2 preferred but not required)"
fi

echo "  Measuring disk I/O baseline (NVMe throughput)..."
FIO_RESULT=$(fio --name=seqread --rw=read --bs=1M --size=256M --numjobs=1 \
  --runtime=5 --time_based --directory=/tmp --minimal 2>/dev/null | cut -d';' -f7)
if [[ -n "$FIO_RESULT" ]]; then
  green "    Sequential read: $((FIO_RESULT / 1024)) MB/s"
fi
FIO_RESULT=$(fio --name=randread --rw=randread --bs=4k --size=256M --numjobs=4 \
  --runtime=5 --time_based --directory=/tmp --minimal 2>/dev/null | cut -d';' -f7)
if [[ -n "$FIO_RESULT" ]]; then
  green "    Random 4K read (4 jobs): $((FIO_RESULT / 1024)) MB/s"
fi
rm -f /tmp/seqread.* /tmp/randread.* 2>/dev/null

echo "  Running quick baseline benchmark (5 traces, concurrency=2)..."
SAMPLE_TRACES=$(ls "$TRACES_DIR/kwai/"*.json 2>/dev/null | head -5 | tr '\n' ' ')
if [[ -n "$SAMPLE_TRACES" ]]; then
  ./target/release/fruit-rollout swarm --traces $SAMPLE_TRACES \
    --profiles baseline-seq 2>&1 | tail -5
  green "    Benchmark runs successfully."
else
  echo "    No traces available, skipping benchmark test."
fi

echo ""
green "=== Provisioning complete ==="
echo ""
echo "Machine specs:"
echo "  CPUs:    $(nproc) ($(lscpu | grep 'Model name' | sed 's/.*: *//'))"
echo "  RAM:     $(free -h | awk '/Mem:/{print $2}')"
echo "  Disk:    $(df -h / | awk 'NR==2{print $2, "total,", $4, "free"}')"
echo "  Kernel:  $(uname -r)"
echo "  Docker:  $(docker --version)"
echo "  Rust:    $(rustc --version)"
echo ""
echo "Next steps:"
echo "  cd $WORK_DIR"
echo ""
echo "  # Run the full benchmark suite (git-based backends):"
echo "  TRACES=\$(ls traces/kwai/*.json | head -30 | tr '\\n' ' ')"
echo "  ./target/release/fruit-rollout swarm --traces \$TRACES \\"
echo "    --profiles baseline-wave-4 cached-wave-4 hardlink-wave-4 overlayfs-wave-4"
echo ""
echo "  # Run Docker backend comparison:"
echo "  ./target/release/fruit-rollout swarm --traces \$TRACES \\"
echo "    --profiles docker-seq docker-wave-4"
echo ""
echo "  # High concurrency test (N=64):"
echo "  TRACES=\$(ls traces/kwai/*.json | head -100 | tr '\\n' ' ')"
echo "  ./target/release/fruit-rollout swarm --traces \$TRACES \\"
echo "    --profiles baseline-wave-64 overlayfs-wave-64"
echo ""
echo "  # Pull all Epoch AI SWE-bench images (67 GB):"
echo "  git clone https://github.com/epoch-research/SWE-bench.git /opt/epoch-swebench"
echo "  cd /opt/epoch-swebench && python3 pull_images.py"
