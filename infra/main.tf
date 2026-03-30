terraform {
  required_providers {
    hcloud = {
      source  = "hetznercloud/hcloud"
      version = "~> 1.45"
    }
  }
}

variable "hcloud_token" {
  description = "Hetzner Cloud API token (from cloud.hetzner.com → Security → API Tokens)"
  sensitive   = true
}

variable "ssh_public_key_path" {
  description = "Path to SSH public key for root access"
  default     = "~/.ssh/id_ed25519.pub"
}

variable "server_type" {
  description = "Hetzner Cloud server type (ccx63 = 48 dedicated vCPUs, 192GB RAM)"
  default     = "ccx63"
}

variable "location" {
  description = "Hetzner datacenter (fsn1 = Falkenstein, nbg1 = Nuremberg, hel1 = Helsinki)"
  default     = "fsn1"
}

provider "hcloud" {
  token = var.hcloud_token
}

resource "hcloud_ssh_key" "default" {
  name       = "fruit-rollout"
  public_key = file(pathexpand(var.ssh_public_key_path))
}

resource "hcloud_server" "bench" {
  name        = "fruit-rollout-bench"
  server_type = var.server_type
  location    = var.location
  image       = "ubuntu-24.04"
  ssh_keys    = [hcloud_ssh_key.default.id]
}

output "ip" {
  description = "Server IP address — ssh root@<this>"
  value       = hcloud_server.bench.ipv4_address
}

output "ssh_command" {
  description = "SSH command to connect"
  value       = "ssh root@${hcloud_server.bench.ipv4_address}"
}

output "cost_per_hour" {
  description = "Approximate cost"
  value       = var.server_type == "ccx63" ? "~€0.28/hr (~€6.72/day)" : "see hetzner.com/cloud"
}
