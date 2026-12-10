"""Build the standalone HTML/API capstone; Node is not required."""
from pathlib import Path
import subprocess

root = Path(__file__).resolve().parent.parent
subprocess.run(['cargo', 'build', '--release', '--locked', '--features', 'production-services'],
               cwd=root, check=True)
print('Release ready with Redis and Reverb. The standalone HTML page needs no frontend build.')
