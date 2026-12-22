"""Measure a single child in an otherwise fresh process; forward its output and status."""
from pathlib import Path
import resource
import subprocess
import sys

child = subprocess.run(sys.argv[2:])
rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
Path(sys.argv[1]).write_text(str(rss if sys.platform == "darwin" else rss * 1024))
sys.exit(child.returncode if child.returncode >= 0 else 128 - child.returncode)
