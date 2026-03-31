#!/usr/bin/env python3
"""
Convert public SWE trajectory datasets from HuggingFace into fruit-rollout JSON format.

Supports:
  - Kwai-Klear/SWE-smith-mini_swe_agent_plus-trajectories-66k (mini-swe-agent-plus format)
  - nebius/SWE-agent-trajectories (SWE-agent .traj format)
  - nebius/SWE-rebench-openhands-trajectories (OpenHands tool-call format)

Usage:
  pip install datasets
  python scripts/convert_trajectories.py --dataset kwai --out traces/kwai/ --limit 1000
  python scripts/convert_trajectories.py --dataset nebius-swe-agent --out traces/nebius/ --limit 1000
  python scripts/convert_trajectories.py --dataset nebius-openhands --out traces/openhands/ --limit 1000

Optionally resolve SWE-bench instance_ids to repo+commit:
  python scripts/convert_trajectories.py --dataset kwai --out traces/kwai/ --resolve-instances
"""

import argparse
import json
import os
import re
import sys
from pathlib import Path


def parse_bash_from_markdown(text: str) -> list[str]:
    """Extract bash commands from markdown code blocks in assistant messages."""
    commands = []
    # Match ```bash ... ``` or ``` ... ``` blocks
    pattern = r"```(?:bash|sh)?\s*\n(.*?)```"
    for match in re.finditer(pattern, text, re.DOTALL):
        cmd = match.group(1).strip()
        if cmd:
            commands.append(cmd)
    return commands


def parse_edit_from_text(text: str) -> dict | None:
    """Try to parse an edit command from SWE-agent's edit format.

    SWE-agent uses: edit <start>:<end>
    followed by the replacement content, ending with end_of_edit
    """
    # This is complex and agent-specific; for now we convert edits to bash commands
    # using sed or patch, which is how they actually execute in the sandbox anyway.
    return None


def convert_kwai_trajectory(row: dict, instance_map: dict | None = None) -> dict | None:
    """Convert a Kwai-Klear mini-swe-agent-plus trajectory to fruit-rollout format.

    Format: alternating user/assistant messages. Each assistant message has exactly
    one bash command in a markdown code block.
    """
    instance_id = row["instance_id"]
    messages = row["messages"]

    steps = []
    for msg in messages:
        if msg["role"] != "assistant":
            continue
        commands = parse_bash_from_markdown(msg["content"])
        for cmd in commands:
            if not cmd.strip():
                continue
            steps.append({
                "tool": {
                    "type": "bash",
                    "command": cmd,
                    "timeout_ms": 30000,
                }
            })

    if not steps:
        return None

    env = make_environment_spec(instance_id, instance_map)

    return {
        "id": instance_id,
        "environment": env,
        "trace": {
            "session_id": instance_id,
            "steps": steps,
        },
        "metadata": {
            "source_dataset": "Kwai-Klear/SWE-smith-mini_swe_agent_plus-trajectories-66k",
            "instance_id": instance_id,
            "num_steps": len(steps),
        },
    }


def convert_nebius_swe_agent_trajectory(row: dict, instance_map: dict | None = None) -> dict | None:
    """Convert a nebius/SWE-agent-trajectories row to fruit-rollout format.

    Format: trajectory is a list of {role, text} entries. Agent actions are in 'ai' role
    messages containing COMMAND blocks or bash code blocks.
    """
    instance_id = row["instance_id"]
    trajectory = row.get("trajectory")
    if not trajectory:
        return None

    # trajectory may be stored as JSON string
    if isinstance(trajectory, str):
        try:
            trajectory = json.loads(trajectory)
        except json.JSONDecodeError:
            return None

    steps = []
    for entry in trajectory:
        if entry.get("role") != "ai":
            continue
        text = entry.get("text", "")

        # SWE-agent uses COMMAND blocks or bash code blocks
        commands = []

        # Try ```bash blocks first
        commands = parse_bash_from_markdown(text)

        # Also try COMMAND: ... format
        if not commands:
            cmd_match = re.search(r"COMMAND\s*:\s*\n?(.*?)(?:\nEND_COMMAND|\n\n|\Z)", text, re.DOTALL)
            if cmd_match:
                cmd = cmd_match.group(1).strip()
                if cmd:
                    commands.append(cmd)

        for cmd in commands:
            if not cmd.strip():
                continue
            steps.append({
                "tool": {
                    "type": "bash",
                    "command": cmd,
                    "timeout_ms": 30000,
                }
            })

    if not steps:
        return None

    env = make_environment_spec(instance_id, instance_map)

    return {
        "id": instance_id,
        "environment": env,
        "trace": {
            "session_id": instance_id,
            "steps": steps,
        },
        "metadata": {
            "source_dataset": "nebius/SWE-agent-trajectories",
            "instance_id": instance_id,
            "model_name": row.get("model_name", "unknown"),
            "resolved": row.get("target", False),
            "num_steps": len(steps),
        },
    }


def convert_nebius_openhands_trajectory(row: dict, instance_map: dict | None = None) -> dict | None:
    """Convert a nebius/SWE-rebench-openhands-trajectories row to fruit-rollout format.

    Format: messages with tool_calls in OpenAI function-calling format.
    Tool calls have name="bash" or name="str_replace_editor" etc.
    """
    instance_id = row["instance_id"]
    messages = row.get("messages")
    if not messages:
        return None

    if isinstance(messages, str):
        try:
            messages = json.loads(messages)
        except json.JSONDecodeError:
            return None

    steps = []
    for msg in messages:
        # Look for tool_calls in assistant messages
        tool_calls = msg.get("tool_calls", [])
        for tc in tool_calls:
            func = tc.get("function", {})
            name = func.get("name", "")
            args_str = func.get("arguments", "{}")

            try:
                args = json.loads(args_str) if isinstance(args_str, str) else args_str
            except json.JSONDecodeError:
                continue

            if name == "bash" or name == "execute_bash":
                cmd = args.get("command", "")
                if cmd.strip():
                    steps.append({
                        "tool": {
                            "type": "bash",
                            "command": cmd,
                            "timeout_ms": 30000,
                        }
                    })
            elif name == "str_replace_editor":
                command = args.get("command", "")
                path = args.get("path", "")
                if command == "view" and path:
                    steps.append({
                        "tool": {
                            "type": "read",
                            "path": path.lstrip("/"),
                        }
                    })
                elif command == "str_replace" and path:
                    old = args.get("old_str", "")
                    new = args.get("new_str", "")
                    if old:
                        steps.append({
                            "tool": {
                                "type": "edit",
                                "path": path.lstrip("/"),
                                "old_string": old,
                                "new_string": new,
                            }
                        })
                elif command == "create" and path:
                    content = args.get("file_text", "")
                    steps.append({
                        "tool": {
                            "type": "write",
                            "path": path.lstrip("/"),
                            "content": content,
                        }
                    })

        # Also check for direct content with bash commands (some formats embed commands in content)
        if msg.get("role") == "assistant" and not tool_calls:
            content = msg.get("content", "")
            if isinstance(content, str):
                commands = parse_bash_from_markdown(content)
                for cmd in commands:
                    if cmd.strip():
                        steps.append({
                            "tool": {
                                "type": "bash",
                                "command": cmd,
                                "timeout_ms": 30000,
                            }
                        })

    if not steps:
        return None

    env = make_environment_spec(instance_id, instance_map)

    return {
        "id": instance_id,
        "environment": env,
        "trace": {
            "session_id": instance_id,
            "steps": steps,
        },
        "metadata": {
            "source_dataset": "nebius/SWE-rebench-openhands-trajectories",
            "instance_id": instance_id,
            "resolved": row.get("resolved", False),
            "num_steps": len(steps),
        },
    }


def make_environment_spec(instance_id: str, instance_map: dict | None = None) -> dict:
    """Build an EnvironmentSpec from a SWE-bench instance_id.

    If instance_map is provided (loaded from SWE-bench dataset), use the actual
    repo URL and base_commit. Otherwise, infer from the instance_id format
    (owner__repo-NNNN or owner__repo.hash.method).
    """
    if instance_map and instance_id in instance_map:
        info = instance_map[instance_id]
        return {
            "source": {
                "type": "git_repo",
                "url": f"https://github.com/{info['repo']}.git",
                "commit": info["base_commit"],
            },
            "setup_commands": [],
            "env_vars": {},
            "tools_required": ["python3", "git"],
        }

    # Infer repo and commit from instance_id
    # SWE-bench format: "owner__repo-1234" (no commit info)
    # SWE-smith format: "owner__repo.hexhash.method__identifier" (hexhash = commit prefix)
    parts = instance_id.split(".")
    if len(parts) >= 2 and re.match(r'^[0-9a-f]{8,}$', parts[1]):
        # SWE-smith format: extract repo and commit hash
        repo = parts[0].replace("__", "/", 1)
        commit = parts[1]  # short SHA, enough for git
    elif "__" in instance_id and "-" in instance_id:
        # SWE-bench format: owner__repo-1234
        repo_part = instance_id.rsplit("-", 1)[0]
        repo = repo_part.replace("__", "/", 1)
        commit = "HEAD"
    else:
        repo = instance_id.split(".")[0].replace("__", "/", 1)
        commit = "HEAD"

    return {
        "source": {
            "type": "git_repo",
            "url": f"https://github.com/{repo}.git",
            "commit": commit,
        },
        "setup_commands": [],
        "env_vars": {},
        "tools_required": ["python3", "git"],
    }


def load_swebench_instance_map() -> dict:
    """Load SWE-bench dataset to build instance_id -> {repo, base_commit} map."""
    from datasets import load_dataset

    print("Loading SWE-bench instance map...", file=sys.stderr)
    instance_map = {}

    for split in ["test", "dev", "train"]:
        try:
            ds = load_dataset("princeton-nlp/SWE-bench", split=split)
            for row in ds:
                instance_map[row["instance_id"]] = {
                    "repo": row["repo"],
                    "base_commit": row["base_commit"],
                }
        except Exception as e:
            print(f"  Warning: could not load SWE-bench split '{split}': {e}", file=sys.stderr)

    # Also try SWE-bench Verified
    try:
        ds = load_dataset("princeton-nlp/SWE-bench_Verified", split="test")
        for row in ds:
            instance_map[row["instance_id"]] = {
                "repo": row["repo"],
                "base_commit": row["base_commit"],
            }
    except Exception:
        pass

    print(f"  Loaded {len(instance_map)} instance mappings", file=sys.stderr)
    return instance_map


DATASET_CONFIGS = {
    "kwai": {
        "hf_id": "Kwai-Klear/SWE-smith-mini_swe_agent_plus-trajectories-66k",
        "converter": convert_kwai_trajectory,
        "description": "66K trajectories, mini-swe-agent-plus format (same as INTELLECT-3)",
    },
    "nebius-swe-agent": {
        "hf_id": "nebius/SWE-agent-trajectories",
        "converter": convert_nebius_swe_agent_trajectory,
        "description": "80K trajectories, SWE-agent .traj format",
    },
    "nebius-openhands": {
        "hf_id": "nebius/SWE-rebench-openhands-trajectories",
        "converter": convert_nebius_openhands_trajectory,
        "description": "67K trajectories, OpenHands tool-call format",
    },
}


def main():
    parser = argparse.ArgumentParser(description="Convert HuggingFace SWE trajectory datasets to fruit-rollout format")
    parser.add_argument("--dataset", required=True, choices=list(DATASET_CONFIGS.keys()),
                        help="Which dataset to convert")
    parser.add_argument("--out", required=True, help="Output directory for rollout JSON files")
    parser.add_argument("--limit", type=int, default=None, help="Max trajectories to convert")
    parser.add_argument("--resolve-instances", action="store_true",
                        help="Load SWE-bench dataset to resolve instance_id -> repo+commit")
    parser.add_argument("--min-steps", type=int, default=3,
                        help="Skip trajectories with fewer than this many steps")
    parser.add_argument("--single-file", action="store_true",
                        help="Write all rollouts to a single JSON array file instead of one file per rollout")
    args = parser.parse_args()

    from datasets import load_dataset

    config = DATASET_CONFIGS[args.dataset]
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)

    # Optionally resolve instances
    instance_map = None
    if args.resolve_instances:
        instance_map = load_swebench_instance_map()

    # Load dataset (streaming mode to avoid downloading the full dataset upfront)
    print(f"Loading {config['hf_id']} (streaming)...", file=sys.stderr)
    ds = load_dataset(config["hf_id"], split="train", streaming=True)
    print(f"  Streaming started", file=sys.stderr)

    # Convert
    converter = config["converter"]
    converted = 0
    skipped = 0
    all_rollouts = []

    for i, row in enumerate(ds):
        if args.limit and converted >= args.limit:
            break

        rollout = converter(row, instance_map)
        if rollout is None or len(rollout["trace"]["steps"]) < args.min_steps:
            skipped += 1
            continue

        if args.single_file:
            all_rollouts.append(rollout)
        else:
            # Sanitize filename
            safe_id = re.sub(r'[^\w\-.]', '_', rollout["id"])[:200]
            out_path = out_dir / f"{safe_id}.json"
            with open(out_path, "w") as f:
                json.dump(rollout, f, indent=2)

        converted += 1
        if converted % 1000 == 0:
            if args.limit:
                print(f"  Converted {converted}/{args.limit} (skipped {skipped})", file=sys.stderr)
            else:
                print(f"  Converted {converted} (skipped {skipped})", file=sys.stderr)

    if args.single_file and all_rollouts:
        out_path = out_dir / f"{args.dataset}-rollouts.json"
        with open(out_path, "w") as f:
            json.dump(all_rollouts, f)
        print(f"Wrote {len(all_rollouts)} rollouts to {out_path}", file=sys.stderr)

    print(f"\nDone: {converted} converted, {skipped} skipped", file=sys.stderr)
    print(f"Output: {out_dir}/", file=sys.stderr)

    # Print stats
    if not args.single_file:
        step_counts = []
        for f in out_dir.glob("*.json"):
            with open(f) as fh:
                r = json.load(fh)
                if isinstance(r, dict) and "trace" in r:
                    step_counts.append(len(r["trace"]["steps"]))
        if step_counts:
            print(f"\nStep count stats:", file=sys.stderr)
            print(f"  min: {min(step_counts)}", file=sys.stderr)
            print(f"  max: {max(step_counts)}", file=sys.stderr)
            print(f"  avg: {sum(step_counts)/len(step_counts):.1f}", file=sys.stderr)
            print(f"  total steps: {sum(step_counts)}", file=sys.stderr)


if __name__ == "__main__":
    main()
