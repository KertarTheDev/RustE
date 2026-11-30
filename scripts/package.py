#!/usr/bin/env python3
"""Build a Linux x86-64 RustE kit and a standalone locked offline SDK."""

import argparse
import gzip
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import platform
import re
import shutil
import stat
import subprocess
import tarfile
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[1]


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT).decode().strip()


def sha(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def source_selection():
    if Path(git("rev-parse", "--show-toplevel")) != ROOT:
        raise SystemExit("Package from the independent RustE Git checkout")
    if git("status", "--porcelain", "--untracked-files=normal"):
        raise SystemExit("Package a clean RustE commit")
    commit = git("rev-parse", "HEAD")
    names = git("ls-tree", "-rz", "--name-only", commit).removesuffix("\0").split("\0")
    paths = []
    for name in names:
        path = ROOT / name
        if not path.is_file() or path.is_symlink() or ".git" in Path(name).parts:
            raise SystemExit(f"Unexpected source payload entry: {name}")
        paths.append(path)
    return commit, paths


def locks():
    packages = {}
    for manifest in [ROOT / "Cargo.lock", ROOT / "examples/consumer/Cargo.lock"]:
        with manifest.open("rb") as source:
            for package in tomllib.load(source)["package"]:
                if "source" not in package:
                    continue
                if package["source"] != "registry+https://github.com/rust-lang/crates.io-index":
                    raise SystemExit("Unexpected SDK dependency source")
                key = (package["name"], package["version"])
                checksum = package["checksum"]
                if packages.setdefault(key, checksum) != checksum:
                    raise SystemExit("Inconsistent lockfile dependency checksums")
    return packages


def vendor_selection():
    files, notices = [], []
    vendor = ROOT / "vendor"
    records = json.loads((ROOT / "dependency-sources.json").read_text())["packages"]
    recorded = {(row["name"], row["version"]): row for row in records}
    for (name, version), checksum in sorted(locks().items()):
        folder = vendor / f"{name}-{version}"
        path = folder / ".cargo-checksum.json"
        if folder.is_symlink() or path.is_symlink():
            raise SystemExit(f"Vendor symlink: {folder.name}")
        data = json.loads(path.read_text())
        record = recorded.get((name, version))
        if data["package"] != checksum or not record or record["archive_sha256"] != checksum:
            raise SystemExit(f"Vendor package identity differs: {folder.name}")
        actual = {p.relative_to(folder).as_posix() for p in folder.rglob("*") if p.is_file()}
        if actual != set(data["files"]) | {path.name}:
            raise SystemExit(f"Vendor file selection differs: {folder.name}")
        files.append(path)
        for filename, expected in sorted(data["files"].items()):
            relative = PurePosixPath(filename)
            payload = folder / relative
            if relative.is_absolute() or ".." in relative.parts or payload.is_symlink():
                raise SystemExit(f"Invalid vendor path: {filename}")
            if sha(payload) != expected:
                raise SystemExit(f"Vendor hash differs: {payload.relative_to(ROOT)}")
            files.append(payload)
        for filename, expected in sorted(record["notices"].items()):
            notice = folder / filename
            if sha(notice) != expected:
                raise SystemExit(f"Vendor license hash differs: {notice.relative_to(ROOT)}")
            notices.append(notice)
    return files, notices


def write_archive(destination, prefix, files, metadata):
    with destination.open("wb") as raw, gzip.GzipFile(
        filename="", mode="wb", fileobj=raw, compresslevel=6, mtime=0,
    ) as compressed, tarfile.open(fileobj=compressed, mode="w", format=tarfile.PAX_FORMAT) as archive:
        for name, path in sorted(files.items()):
            file = tarfile.TarInfo(f"{prefix}/{name}")
            permissions = path.stat()
            file.size = permissions.st_size
            file.mode = 0o755 if permissions.st_mode & stat.S_IXUSR else 0o644
            with path.open("rb") as source:
                archive.addfile(file, source)
        content = (json.dumps(metadata, indent=2, sort_keys=True) + "\n").encode()
        release = tarfile.TarInfo(f"{prefix}/RELEASE.json")
        release.size = len(content)
        release.mode = 0o644
        archive.addfile(release, io.BytesIO(content))


def binary_document(path):
    folders = path.relative_to(ROOT).parts[:-1]
    if not folders:
        return path.name in {
            "README.md", "CHANGELOG.md", "CONTRIBUTING.md", "CODE_OF_CONDUCT.md",
            "SECURITY.md", "LICENSE", "dependency-sources.json",
            "two-face-acknowledgements.md.gz",
        }
    if folders[0] in {"docs", "examples"} or "LICENSES" in folders:
        return True
    if folders[0] == "crates":
        return path.name in {"LICENSE", "NOTICE.md", "README.md"}
    if folders[0] == "third_party":
        return (path.name.startswith(("LICENSE", "COPYING", "COPYRIGHT", "NOTICE"))
                or path.name.endswith("-provenance.json"))
    return False


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--cargo", default=os.environ.get("CARGO", "cargo"))
    options = parser.parse_args()
    output = options.output.resolve()
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        raise SystemExit("The binary package is qualified for Linux x86-64")
    if output.exists() and any(output.iterdir()):
        raise SystemExit("Use an empty output directory")
    output.parent.mkdir(parents=True, exist_ok=True)
    if shutil.disk_usage(output.parent).free < 1024**3:
        raise SystemExit("Keep at least 1 GiB available for packaging")
    commit, source = source_selection()
    vendor, notices = vendor_selection()
    with (ROOT / "Cargo.toml").open("rb") as manifest:
        version = tomllib.load(manifest)["package"]["version"]
    stem = f"ruste-v{version}"
    binary_name = f"{stem}-linux-x86_64"
    sdk_name = f"{stem}-sdk"
    target = (Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).absolute()
              / "x86_64-unknown-linux-gnu")
    subprocess.run([options.cargo, "build", "--locked", "--offline", "--release",
                    "--bin", "ruste", "--target", "x86_64-unknown-linux-gnu"],
                   check=True, cwd=ROOT, timeout=900)
    executable = target / "release/ruste"
    elf = subprocess.check_output(["readelf", "--version-info", executable], text=True)
    glibc = max(re.findall(r"Name: GLIBC_([0-9.]+)", elf),
                key=lambda value: tuple(map(int, value.split("."))))
    release = {
        "version": version, "commit": commit, "target": "x86_64-unknown-linux-gnu",
        "glibc_minimum": glibc,
        "rustc": subprocess.check_output([os.environ.get("RUSTC", "rustc"), "--version"], text=True).strip(),
        "binary_sha256": sha(executable),
    }
    source_files = {path.relative_to(ROOT).as_posix(): path for path in source + vendor}
    binary_files = {"ruste": executable}
    binary_files.update({
        path.relative_to(ROOT).as_posix(): path
        for path in [*filter(binary_document, source), *notices]
    })
    with tempfile.TemporaryDirectory(dir=output.parent, prefix="ruste-package-") as staged:
        stage = Path(staged)
        sdk = stage / f"{sdk_name}.tar.gz"
        binary = stage / f"{binary_name}.tar.gz"
        write_archive(sdk, sdk_name, source_files, release)
        write_archive(binary, binary_name, binary_files, release)
        sums = stage / "SHA256SUMS"
        sums.write_text("".join(f"{sha(path)}  {path.name}\n" for path in (binary, sdk)))
        output.mkdir(exist_ok=True)
        for path in (binary, sdk, sums):
            os.link(path, output / path.name)
    print(json.dumps(release, indent=2))


if __name__ == "__main__":
    main()
