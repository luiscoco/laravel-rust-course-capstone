"""Start Reverb from the service-enabled capstone release."""
import argparse
import os
from pathlib import Path
import subprocess

root = Path(__file__).resolve().parent.parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary', type=Path, default=root / 'target/release' / ('course-ai-capstone.exe' if os.name == 'nt' else 'course-ai-capstone'))
args = parser.parse_args()
binary = args.binary.resolve()
if not binary.is_file():
    parser.error('Build the production-services release first: python scripts/build-release.py')
subprocess.run([str(binary), 'reverb:start'], cwd=root, check=True)
