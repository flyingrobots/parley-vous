"""Read one regular member of a package, without extracting any archive-supplied path."""

import re
import shutil
import stat
import sys
import tarfile
import zipfile
from pathlib import Path


def stream_member(archive: Path, member: str) -> None:
    if archive.suffix == ".whl":
        with zipfile.ZipFile(archive) as wheel:
            matches = [entry for entry in wheel.infolist() if entry.filename == member]
            if len(matches) != 1 or matches[0].is_dir() or stat.S_IFMT(matches[0].external_attr >> 16) not in (0, stat.S_IFREG):
                raise ValueError(f"wheel needs one regular {member}")
            with wheel.open(matches[0]) as source:
                shutil.copyfileobj(source, sys.stdout.buffer)
        return
    with tarfile.open(archive, "r:gz") as package:
        if archive.suffix == ".crate":
            name = re.compile(r"parley-vous-[^/]+/" + re.escape(member))
            matches = [entry for entry in package if name.fullmatch(entry.name)]
        else:
            matches = [entry for entry in package if entry.name == member]
        if len(matches) != 1 or not matches[0].isfile():
            raise ValueError(f"archive needs one regular {member}")
        with package.extractfile(matches[0]) as source:
            shutil.copyfileobj(source, sys.stdout.buffer)


if __name__ == "__main__":
    try:
        stream_member(Path(sys.argv[1]), sys.argv[2])
    except (OSError, ValueError, tarfile.TarError, zipfile.BadZipFile) as error:
        sys.exit(str(error))
