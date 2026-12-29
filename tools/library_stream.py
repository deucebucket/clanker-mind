#!/usr/bin/env python3
"""Read indexed EPUBs from an owner-supplied Audiobookshelf root to a pipe.

No database writes. Do not direct stdout to a log or book archive.
The receiving audit handles a single file in memory before continuing.
"""
import json
from pathlib import Path, PurePosixPath
import shutil
import sqlite3
import sys

def stream(database, root, mount):
    db = sqlite3.connect(database.resolve().as_uri() + "?mode=ro", uri=True)
    db.execute("pragma query_only=ON")
    root = root.resolve(strict=True)
    items = db.execute("""
        SELECT DISTINCT json_extract(f.value, '$.metadata.path')
        FROM libraryItems i, json_each(i.libraryFiles) f
        WHERE mediaType='book' AND NOT isMissing AND NOT isInvalid
            AND lower(json_extract(f.value,'$.metadata.ext'))='.epub'
        ORDER BY 1
    """).fetchall()
    db.close()
    for (name,) in items:
        try:
            relative = PurePosixPath(name).relative_to(mount)
            path = (root / relative).resolve(strict=True)
            if not path.is_relative_to(root) or path.suffix.lower() != ".epub" or not path.is_file():
                raise ValueError("bad library path")
            handle = path.open("rb")
        except (OSError, ValueError):
            print(json.dumps({"held":"inaccessible"}),flush=True)
            continue
        with handle:
            size = handle.seek(0, 2)
            handle.seek(0)
            print(json.dumps({"size":size}),flush=True)
            shutil.copyfileobj(handle,sys.stdout.buffer,1024*256)
            if handle.tell()!=size:
                raise ValueError("source size changed")
    print(json.dumps({"end":len(items)}),flush=True)

if __name__ == "__main__":
    stream(Path(sys.argv[1]),Path(sys.argv[2]),sys.argv[3])
