"""Check whether a stable mdref version is already published from this exact commit."""

import hashlib
import io
import json
import sys
import tarfile
from urllib.request import urlopen


def published(version, commit, fetch):
    """Return whether the crate exists; raise if the registry or identity is uncertain."""
    records = [
        json.loads(line) for line in fetch("https://index.crates.io/md/re/mdref").splitlines()
    ]
    if not records or any(record["name"] != "mdref" for record in records):
        raise ValueError("unexpected or empty mdref registry index")
    matches = [record for record in records if record["vers"] == version]
    if not matches:
        return False
    if len(matches) != 1 or matches[0]["yanked"]:
        raise ValueError(f"registry version {version} is ambiguous or yanked")

    filename = f"mdref-{version}"
    archive = fetch(f"https://static.crates.io/crates/mdref/{filename}.crate")
    if hashlib.sha256(archive).hexdigest() != matches[0]["cksum"]:
        raise ValueError("published crate checksum does not match the index")
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:gz") as crate:
        info = json.load(crate.extractfile(f"{filename}/.cargo_vcs_info.json"))
    if info["git"]["sha1"] != commit or info["git"].get("dirty", False):
        raise ValueError(f"registry version {version} does not match the release commit")
    if info["path_in_vcs"] != "":
        raise ValueError("registry package does not come from the repository root")
    return True


def fetch(url):
    with urlopen(url, timeout=30) as response:
        return response.read()


if __name__ == "__main__":
    version, commit = sys.argv[1:]
    print(f"published={str(published(version, commit, fetch)).lower()}")
