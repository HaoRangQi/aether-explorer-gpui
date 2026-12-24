#!/usr/bin/env python3
"""CLI wrapper for the ad-hoc community release implementation."""

import importlib.util
from pathlib import Path

module_path = Path(__file__).with_name("community_release.py")
spec = importlib.util.spec_from_file_location("aether_community_release", module_path)
module = importlib.util.module_from_spec(spec)
assert spec.loader is not None
spec.loader.exec_module(module)

raise SystemExit(module.main())
