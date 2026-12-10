import sqlite3
from pathlib import Path
source = Path("storage/app/database.sqlite")
if not source.is_file():
    raise SystemExit("Source database does not exist")
with sqlite3.connect(source) as src:
    with sqlite3.connect("storage/app/course-backup.sqlite") as dst:
        src.backup(dst)
print("Backup completed")
