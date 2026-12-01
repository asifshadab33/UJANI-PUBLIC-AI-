#!/usr/bin/env python3
"""Fail if the desktop reintroduces inline styles under the strict Tauri CSP."""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CONFIG = ROOT / "apps" / "desktop" / "src-tauri" / "tauri.conf.json"
FRONTEND = ROOT / "apps" / "desktop"
INLINE_STYLE_ATTRIBUTE = re.compile(r"\bstyle\s*=", re.IGNORECASE)
STYLE_ELEMENT = re.compile(r"<\s*style\b", re.IGNORECASE)


def main() -> int:
    config = json.loads(CONFIG.read_text(encoding="utf-8"))
    csp = config["app"]["security"]["csp"]
    style_directive = next(
        (part.strip() for part in csp.split(";") if part.strip().startswith("style-src")),
        None,
    )
    if style_directive is None:
        print("CSP is missing a style-src directive", file=sys.stderr)
        return 1
    style_sources = style_directive.split()[1:]
    if "'self'" not in style_sources or "'unsafe-inline'" in style_sources:
        print(
            "style-src must allow the bundled same-origin stylesheet and must not allow unsafe-inline",
            file=sys.stderr,
        )
        return 1

    scanned = 0
    violations: list[str] = []
    source_files = [FRONTEND / "index.html"]
    source_files.extend((FRONTEND / "src").rglob("*.tsx"))
    source_files.extend((FRONTEND / "src").rglob("*.jsx"))

    for path in sorted(set(source_files)):
        if not path.is_file():
            continue
        scanned += 1
        for line_number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if INLINE_STYLE_ATTRIBUTE.search(line) or STYLE_ELEMENT.search(line):
                violations.append(
                    f"{path.relative_to(ROOT)}:{line_number}: inline style is not allowed"
                )

    if violations:
        print("\n".join(violations), file=sys.stderr)
        return 1

    print(f"Strict desktop style-src policy verified; scanned {scanned} frontend files.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
