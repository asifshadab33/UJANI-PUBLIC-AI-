#!/usr/bin/env python3
"""Check native IPC registration, policy and reviewed manifest stay in sync.

This is an inventory/drift guard only. It does not prove that a handler
performs authorization, consent, scope validation, or denial-before-side-effect
checks; those remain command-specific runtime and test obligations.
"""
from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "apps/desktop/src-tauri/src/lib.rs"
MANIFEST = ROOT / "docs/native-command-security-map.json"
COMMAND_TOKEN = re.compile(r"(?:(?:[A-Za-z_]\w*)::)*([a-z][A-Za-z0-9_]*)\Z")
PEER_HANDLER_MARKER = "let builder = builder.invoke_handler(ujani_invoke_handler!("


def policy_commands(source: str) -> tuple[set[str], set[str]]:
    start = source.find("fn ipc_command_policy(command: &str)")
    if start < 0:
        raise ValueError("ipc_command_policy function is missing")
    end_match = re.search(r"\n\s*fn ipc_policy_allowed\b", source[start:])
    if end_match is None:
        raise ValueError("ipc_command_policy function boundary is missing")
    end = start + end_match.start()
    body = source[start:end]
    arm_pattern = re.compile(
        r'((?:"[A-Za-z0-9_]+"\s*\|\s*)*"[A-Za-z0-9_]+")'
        r"\s*=>\s*(ReadOnly|ScopedLocalRead|LocalMutation|NativeConsent|ExternalTransfer|PeerPreview)",
        re.MULTILINE,
    )
    commands: set[str] = set()
    peer_preview: set[str] = set()
    for match in arm_pattern.finditer(body):
        arm, policy = match.groups()
        names = re.findall(r'"([A-Za-z0-9_]+)"', arm)
        if not names:
            raise ValueError("empty command-policy arm")
        target = peer_preview if policy == "PeerPreview" else commands
        overlap = target.intersection(names)
        if overlap:
            raise ValueError(f"duplicate policy command(s): {sorted(overlap)}")
        target.update(names)
    if not commands:
        raise ValueError("no command policy arms were parsed")
    if commands.intersection(peer_preview):
        raise ValueError("peer-preview command also appears in default policy")
    return commands, peer_preview



def policy_classifications(source: str) -> dict[str, str]:
    """Return the explicit command-to-policy mapping, rejecting duplicates."""
    start = source.find("fn ipc_command_policy(command: &str)")
    if start < 0:
        raise ValueError("ipc_command_policy function is missing")
    end_match = re.search(r"\n\s*fn ipc_policy_allowed\b", source[start:])
    if end_match is None:
        raise ValueError("ipc_command_policy function boundary is missing")
    end = start + end_match.start()
    body = source[start:end]
    arm_pattern = re.compile(
        r'((?:"[A-Za-z0-9_]+"\s*\|\s*)*"[A-Za-z0-9_]+")'
        r"\s*=>\s*(ReadOnly|ScopedLocalRead|LocalMutation|NativeConsent|ExternalTransfer|PeerPreview)",
        re.MULTILINE,
    )
    classifications: dict[str, str] = {}
    for match in arm_pattern.finditer(body):
        arm, policy = match.groups()
        names = re.findall(r'"([A-Za-z0-9_]+)"', arm)
        if not names:
            raise ValueError("empty command-policy arm")
        for name in names:
            if name in classifications:
                raise ValueError(f"duplicate policy command: {name}")
            classifications[name] = policy
    if not classifications:
        raise ValueError("no command policy arms were parsed")
    return classifications


EXPECTED_SENSITIVE_POLICIES = {
    "execute_cloud_ai_task": "ExternalTransfer",
    "pull_ollama_model": "ExternalTransfer",
    "list_recent_local_searches": "ScopedLocalRead",
    "list_execution_receipts": "ScopedLocalRead",
    "find_local_files": "ScopedLocalRead",
    "find_duplicate_files": "ScopedLocalRead",
    "find_large_files": "ScopedLocalRead",
    "find_recent_files": "ScopedLocalRead",
    "execute_document_workflow": "LocalMutation",
    "process_selected_folder": "LocalMutation",
    "list_task_history": "LocalMutation",
    "delete_task_history": "LocalMutation",
    "clear_task_history": "LocalMutation",
}

def _registered_commands(section: str, label: str) -> set[str]:
    commands: set[str] = set()
    for token in section.split(","):
        token = token.strip()
        if not token:
            continue
        match = COMMAND_TOKEN.fullmatch(token)
        if not match:
            raise ValueError(f"unrecognised {label} registration token: {token!r}")
        command = match.group(1)
        if command in commands:
            raise ValueError(f"duplicate {label} registration: {command}")
        commands.add(command)
    if not commands:
        raise ValueError(f"no {label} handlers were parsed")
    return commands


def registered_default_commands(source: str) -> set[str]:
    marker = "tauri::generate_handler!["
    start = source.find(marker)
    if start < 0:
        raise ValueError("tauri::generate_handler! registration is missing")
    start += len(marker)
    end = source.find("$($peer_command),*", start)
    if end < 0:
        raise ValueError("peer-preview macro boundary is missing")
    return _registered_commands(source[start:end], "default native handler")


def registered_peer_preview_commands(source: str) -> set[str]:
    start = source.find(PEER_HANDLER_MARKER)
    if start < 0:
        raise ValueError("peer-preview invoke-handler registration is missing")
    cfg_start = source.rfind('#[cfg(feature = "peer-preview")]', 0, start)
    if cfg_start < 0:
        raise ValueError("peer-preview invoke-handler registration is not feature-gated")
    start += len(PEER_HANDLER_MARKER)
    end = source.find("));", start)
    if end < 0:
        raise ValueError("peer-preview invoke-handler registration boundary is missing")
    return _registered_commands(source[start:end], "peer-preview native handler")


def manifest_commands(manifest: dict, section: str) -> set[str]:
    entries = manifest.get(section)
    if not isinstance(entries, dict):
        raise ValueError(f"manifest {section} must be an object")
    names = [key.rsplit("::", 1)[-1] for key in entries]
    if len(names) != len(set(names)):
        raise ValueError(f"manifest {section} contains ambiguous duplicate command names")
    return set(names)


def main() -> int:
    source = SOURCE.read_text(encoding="utf-8")
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    policy, peer_preview = policy_commands(source)
    classifications = policy_classifications(source)
    incorrect_sensitive_policies = {
        command: (expected, classifications.get(command))
        for command, expected in EXPECTED_SENSITIVE_POLICIES.items()
        if classifications.get(command) != expected
    }
    if incorrect_sensitive_policies:
        for command, (expected, actual) in sorted(incorrect_sensitive_policies.items()):
            print(f"Sensitive command policy mismatch for {command}: expected {expected}, got {actual}")
        return 1
    registered = registered_default_commands(source)
    registered_peer = registered_peer_preview_commands(source)
    documented = manifest_commands(manifest, "default_commands")
    documented_peer = manifest_commands(manifest, "peer_preview_commands")

    failures = (
        ("Registered default native handlers missing a default policy", sorted(registered - policy)),
        ("Default policy commands not registered", sorted(policy - registered)),
        ("Default policy commands missing from security manifest", sorted(policy - documented)),
        ("Security manifest default commands missing from policy", sorted(documented - policy)),
        ("Registered peer-preview handlers missing a PeerPreview policy", sorted(registered_peer - peer_preview)),
        ("PeerPreview policy commands not registered", sorted(peer_preview - registered_peer)),
        ("Peer-preview commands missing from security manifest", sorted(peer_preview - documented_peer)),
        ("Security manifest peer-preview commands missing from policy", sorted(documented_peer - peer_preview)),
    )
    failed = False
    for label, names in failures:
        if names:
            failed = True
            print(f"{label}: {', '.join(names)}")
    if failed:
        return 1

    print(
        "Native IPC registration/policy/manifest parity passed: "
        f"{len(registered)} default handlers and {len(registered_peer)} peer-preview handlers; "
        f"{len(policy)} default policies and {len(peer_preview)} peer-preview policies; "
        f"{len(documented)} default and {len(documented_peer)} peer-preview manifest entries."
    )
    print(
        "Reminder: inventory parity is not authorization verification; "
        "handler-level capability, consent, scope and denial-before-side-effect "
        "checks remain mandatory."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
