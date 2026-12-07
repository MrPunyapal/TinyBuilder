"""Fetch small, pinned upstream PHP snapshots for inert source inspection."""

from concurrent.futures import ThreadPoolExecutor
from io import BytesIO
from pathlib import PurePosixPath
import re
import stat
from urllib.request import urlopen
from zipfile import ZipFile


PINS = {
    "semver": ("composer/semver", "e6f8ac797a0cb36d71d8aaf8388798dadb431c97", "MIT"),
    "container": ("thephpleague/container", "4fee6c75b3368dba3682a67439b57f8e24ab3eb7", "MIT"),
    "console": ("symfony/console", "07ba36a7d7a74b105fc3a07c66a6640a3cc1d01a", "MIT"),
    "collections": ("illuminate/collections", "cc8609149d9100ec65d1f9a2629aaa2cef70efe5", "MIT"),
    "phpdotenv": ("vlucas/phpdotenv", "ba37876e98122ca15151247ce1187d20ee8bf4e0", "BSD-3-Clause"),
    "framework": ("laravel/framework", "1f4b7cde51ba36252dd71ee3e638e176e55549a9", "MIT"),
}


TREE_SHA256 = {
    "collections": "543e1b35e063cc57e6ab7e86b84880aaa8fda02e5dbae897feaa54a239194038",
    "console": "6ae21c20b6614710a3e1bad9e68acb02f91215bb2409d9d341f2906ea2f165ce",
    "container": "ce004c01cfac35ef36fc649e265e3cd34a47508f99cb9f0e1ad091c20cb9d915",
    "framework": "a6a040305e5825fb8495b62a8bbb50bb0d4dbe3bcddefe2cf60f942f3a68a027",
    "phpdotenv": "5654254dd13307826b93478647dae9beb967b42bd798810db0673bd186466313",
    "semver": "8a7ab7da837d3eb55ebca962c1a5e17f638031d1e01d50df6a1e8d71d72c9bd0",
}


def safe_part(part):
    return (part not in {"", ".", "..", ".git"} and part.rstrip(" .") == part
            and not any(ch in '\\:*?"<>|' or ord(ch) < 32 for ch in part)
            and not re.fullmatch(r"(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])", part.split(".")[0], re.I))


def acquire(root, name, pins=PINS):
    repo, commit, _license = pins[name]
    url = f"https://codeload.github.com/{repo}/zip/{commit}"
    with urlopen(url, timeout=30) as response:
        data = response.read(8_000_001)
    if len(data) > 8_000_000:
        raise ValueError(f"Oversized archive for {repo}")
    target = root / name
    target.mkdir()
    with ZipFile(BytesIO(data)) as archive:
        entries = [entry for entry in archive.infolist() if not entry.is_dir()]
        if len(entries) > 7000 or sum(entry.file_size for entry in entries) > 30_000_000:
            raise ValueError(f"Oversized extracted inventory for {repo}")
        seen = set()
        for entry in entries:
            parts = PurePosixPath(entry.filename).parts
            if (len(parts) < 2 or not parts[0].endswith(commit)
                    or not all(safe_part(part) for part in parts[1:])
                    or stat.S_ISLNK(entry.external_attr >> 16)):
                raise ValueError(f"Unsupported archive path for {repo}")
            dest = target.joinpath(*parts[1:])
            key = "/".join(parts[1:]).casefold()
            if key in seen:
                raise ValueError(f"Duplicate archive path for {repo}")
            seen.add(key)
            dest.parent.mkdir(parents=True, exist_ok=True)
            with dest.open("xb") as stream:
                stream.write(archive.read(entry))


def acquire_all(root, pins=PINS):
    root.mkdir(parents=True, exist_ok=False)
    with ThreadPoolExecutor(max_workers=3) as workers:
        list(workers.map(lambda name: acquire(root, name, pins), pins))
