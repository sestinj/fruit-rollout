# Infrastructure

Terraform config for provisioning benchmark machines on Hetzner Cloud.

## Prerequisites

1. [Terraform](https://developer.hashicorp.com/terraform/install) installed
2. Hetzner Cloud account with API token (cloud.hetzner.com → Security → API Tokens)
3. SSH key pair (default: `~/.ssh/id_ed25519`)

## Usage

```bash
cd infra

# First time only:
terraform init

# Create the server (~30 seconds):
export TF_VAR_hcloud_token="your-token-here"
terraform apply

# SSH in and run provisioning:
ssh root@$(terraform output -raw ip)
git clone --branch claude/review-prime-rl-system-6gHYj \
  https://github.com/sestinj/fruit-rollout.git /opt/fruit-rollout
bash /opt/fruit-rollout/scripts/provision.sh

# When done — IMPORTANT to avoid ongoing charges:
terraform destroy
```

## Server options

| Type | Specs | Cost |
|------|-------|------|
| `ccx33` | 16 dedicated vCPUs, 64GB RAM | ~€0.12/hr |
| `ccx43` | 24 dedicated vCPUs, 96GB RAM | ~€0.17/hr |
| `ccx53` | 32 dedicated vCPUs, 128GB RAM | ~€0.23/hr |
| `ccx63` | 48 dedicated vCPUs, 192GB RAM | ~€0.28/hr (default) |

Override with: `terraform apply -var="server_type=ccx33"`

## Security

- Never commit API tokens. Use `TF_VAR_hcloud_token` env var or a `.tfvars` file (gitignored).
- The server has a public IP with root SSH access. For longer-lived machines, consider adding a firewall.
