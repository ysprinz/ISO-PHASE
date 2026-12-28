#!/usr/bin/env python3
"""Compatibility entry for existing live launchers."""
from pathlib import Path
import runpy
runpy.run_path(str(Path(__file__).with_name("iso-phase-live.py")), run_name="__main__")
