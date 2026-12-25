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
    boundary = re.search(r"\n\s*fn ipc_policy_allowed", source[start:])
    if boundary is None:
        raise ValueError("ipc_command_policy function boundary is missing")
    end = start + boundary.start()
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



def denial_matrix_entries(source: str) -> dict[str, str]:
    """Parse the explicit origin-denial regression matrix from the Rust test."""
    marker = "fn every_registered_command_denies_untrusted_origins_before_handler_side_effects()"
    start = source.find(marker)
    if start < 0:
        raise ValueError("all-command origin-denial regression matrix is missing")
    cases_start = source.find("let cases = [", start)
    if cases_start < 0:
        raise ValueError("origin-denial regression matrix cases are missing")
    cases_end = source.find("];", cases_start)
    if cases_end < 0:
        raise ValueError("origin-denial regression matrix is unterminated")
    block = source[cases_start:cases_end]
    entries = re.findall(
        r'\("([A-Za-z0-9_]+)"\s*,\s*IpcCommandPolicy::([A-Za-z]+)\)',
        block,
    )
    if not entries:
        raise ValueError("origin-denial regression matrix contains no command cases")
    result: dict[str, str] = {}
    for command, policy in entries:
        if command in result:
            raise ValueError(f"duplicate origin-denial regression case: {command}")
        result[command] = policy
    return result


def policy_assignments(source: str) -> dict[str, str]:
    """Return the command-to-policy mapping used by the native IPC gate."""
    start = source.find("fn ipc_command_policy(command: &str)")
    if start < 0:
        raise ValueError("ipc_command_policy function is missing")
    boundary = re.search(r"\n\s*fn ipc_policy_allowed", source[start:])
    if boundary is None:
        raise ValueError("ipc_command_policy function boundary is missing")
    end = start + boundary.start()
    body = source[start:end]
    arm_pattern = re.compile(
        r'((?:"[A-Za-z0-9_]+"(?:\s*\|\s*"[A-Za-z0-9_]+")*))'
        r"\s*=>\s*(ReadOnly|ScopedLocalRead|LocalMutation|NativeConsent|ExternalTransfer|PeerPreview)",
        re.MULTILINE,
    )
    result: dict[str, str] = {}
    for match in arm_pattern.finditer(body):
        arm, policy = match.groups()
        for command in re.findall(r'"([A-Za-z0-9_]+)"', arm):
            if command in result:
                raise ValueError(f"duplicate policy command: {command}")
            result[command] = policy
    if not result:
        raise ValueError("no command policy assignments were parsed")
    return result


def main() -> int:
    source = SOURCE.read_text(encoding="utf-8")
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    policy, peer_preview = policy_commands(source)
    registered = registered_default_commands(source)
    registered_peer = registered_peer_preview_commands(source)
    documented = manifest_commands(manifest, "default_commands")
    documented_peer = manifest_commands(manifest, "peer_preview_commands")
    denial_matrix = denial_matrix_entries(source)
    all_registered = registered | registered_peer
    policies = policy_assignments(source)

    failures = (
        ("Registered default native handlers missing a default policy", sorted(registered - policy)),
        ("Default policy commands not registered", sorted(policy - registered)),
        ("Default policy commands missing from security manifest", sorted(policy - documented)),
        ("Security manifest default commands missing from policy", sorted(documented - policy)),
        ("Registered peer-preview handlers missing a PeerPreview policy", sorted(registered_peer - peer_preview)),
        ("PeerPreview policy commands not registered", sorted(peer_preview - registered_peer)),
        ("Peer-preview commands missing from security manifest", sorted(peer_preview - documented_peer)),
        ("Security manifest peer-preview commands missing from policy", sorted(documented_peer - peer_preview)),
        ("Registered commands missing an untrusted-origin denial regression", sorted(all_registered - set(denial_matrix))),
        ("Denial matrix includes commands not registered", sorted(set(denial_matrix) - all_registered)),
        ("Denial matrix policy differs from command policy", sorted(
            command for command, policy in denial_matrix.items()
            if policies.get(command) != policy
        )),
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
