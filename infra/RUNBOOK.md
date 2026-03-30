# Benchmark Runbook

Everything needed to run fruit-rollout benchmarks on Hetzner Cloud. Designed to be executed by a human or Claude Code session on a local machine with SSH access.

## Current server

- **IP**: 178.104.114.185
- **Type**: CPX62 (16 shared vCPUs, 32GB RAM, 640GB disk)
- **OS**: Ubuntu 24.04
- **Root password**: PnVj7Abpi34ehC4waL37
- **Server ID**: 125371316
- **Cost**: ~€0.069/hr (~€1.66/day)
- **Location**: nbg1 (Nuremberg)

## Secrets (do NOT commit these)

```bash
# Hetzner Cloud API token — for creating/destroying servers
# IMPORTANT: The token used in the initial session should be rotated.
# Generate a new one at: cloud.hetzner.com → Security → API Tokens
export HCLOUD_TOKEN="<your-new-token>"

# Server root password (set during creation, shown above for current server)
export SERVER_IP="178.104.114.185"
export SERVER_PASS="PnVj7Abpi34ehC4waL37"
```

## Step 1: SSH into the server

```bash
ssh root@178.104.114.185
# Password: PnVj7Abpi34ehC4waL37
```

## Step 2: Run the provisioning script

On the server:
```bash
git clone --branch claude/review-prime-rl-system-6gHYj \
  https://github.com/sestinj/fruit-rollout.git /opt/fruit-rollout
bash /opt/fruit-rollout/scripts/provision.sh
```

This takes ~5-10 minutes and installs:
- System packages (build tools, Docker, perf, fio, bpftrace)
- Rust toolchain
- Builds fruit-rollout in release mode
- Converts 1000 SWE-smith trajectories from HuggingFace
- Verifies overlayfs, cgroups v2, measures disk I/O baseline

## Step 3: Run benchmarks

After provisioning, on the server:

```bash
cd /opt/fruit-rollout

# --- Quick validation (~1 min) ---
# Git-based backends, 30 traces, concurrency=4
TRACES=$(ls traces/kwai/*.json | head -30 | tr '\n' ' ')
./target/release/fruit-rollout swarm --traces $TRACES \
  --profiles baseline-wave-4 cached-wave-4 hardlink-wave-4 overlayfs-wave-4

# --- Docker comparison (the key experiment) ---
# Requires Docker images. Pull a base image first:
docker pull python:3.11-slim
./target/release/fruit-rollout swarm --traces $TRACES \
  --profiles docker-seq docker-wave-4

# --- Higher concurrency (N=16, uses all 16 cores) ---
TRACES=$(ls traces/kwai/*.json | head -100 | tr '\n' ' ')
./target/release/fruit-rollout swarm --traces $TRACES \
  --profiles baseline-wave-16 overlayfs-wave-16

# --- Convert more diverse trajectories ---
source /opt/fruit-rollout/.venv/bin/activate
python3 scripts/convert_trajectories.py --dataset kwai --out traces/kwai/ --limit 5000 --min-steps 3
deactivate
```

## Step 4: Collect results

Results go to stdout and/or `results/` directory. Key metrics to record:

**Per-environment:**
- Storage per instance (MB)
- Environment prep time (seconds)
- Per-command execution latency (seconds)
- Timeout/failure rate per instance

**Concurrency/scaling:**
- Amortization ratio (N×single / actual-N)
- Prep time at N=4, N=8, N=16
- I/O bandwidth utilization

See PRIOR_WORK.md "Benchmark metrics" section for the full metric catalog.

## Step 5: Tear down (stop billing)

From any machine with curl:
```bash
# Using the Hetzner API:
curl -X DELETE \
  -H "Authorization: Bearer $HCLOUD_TOKEN" \
  "https://api.hetzner.cloud/v1/servers/125371316"

# Or using Terraform (if you set it up):
cd infra && terraform destroy
```

## Upgrading to a bigger machine

The current Hetzner Cloud account has a dedicated core limit of 2, which only allows CCX13 (2 cores). To get the CCX53 (32 cores, 128GB) we actually want:

1. Go to cloud.hetzner.com → your project → Limits
2. Request an increase for "dedicated core limit" to at least 32
3. Hetzner usually approves within 1-2 business days
4. Then create a bigger server:

```bash
curl -X POST \
  -H "Authorization: Bearer $HCLOUD_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "fruit-rollout-bench",
    "server_type": "ccx53",
    "location": "nbg1",
    "image": "ubuntu-24.04",
    "start_after_create": true
  }' \
  "https://api.hetzner.cloud/v1/servers"
```

## Alternative: Hetzner Dedicated (bare metal)

For production-quality measurements (no hypervisor noise), order a dedicated server at hetzner.com/dedicated-rootserver. The AX52 (16 cores, 64GB, ~€44/mo) or AX102 (48 cores, 128GB, ~€77/mo) are good options. These are ordered through the web UI, not API/Terraform.

## Notes

- The CPX62 has shared vCPUs — benchmark numbers will have some noise from other tenants. Good enough for pipeline validation, but final numbers should come from dedicated cores (CCX series) or bare metal.
- 32GB RAM limits concurrency testing. At 256 rollouts with Docker, you'd need 128GB+. The overlayfs/CoW backends should be fine at 32GB.
- 640GB disk is plenty for git-based backends. If pulling all Epoch AI SWE-bench Docker images (67GB), disk is still sufficient.
