"""Verify a locally assembled bootstrap and run it from an isolated copy."""

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from jsonschema import Draft202012Validator
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[1]
SCHEMAS = ROOT / "docs/schemas"
PLATFORM = {"libc.so.6", "libm.so.6", "libdl.so.2", "libpthread.so.0", "librt.so.1",
            "ld-linux-x86-64.so.2", "/lib64/ld-linux-x86-64.so.2"}


def record(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON key {key!r}")
        result[key] = value
    return result


def validate(root):
    registry = Registry()
    for path in SCHEMAS.glob("*.schema.json"):
        schema = json.loads(path.read_bytes())
        registry = registry.with_resource(schema["$id"], Resource.from_contents(schema))
    schema = json.loads((SCHEMAS / "distribution.schema.json").read_bytes())
    descriptor = root / "distribution.json"
    if descriptor.is_symlink() or not descriptor.is_file():
        raise ValueError("distribution.json must be a regular file")
    raw = descriptor.read_bytes()
    data = json.loads(raw.decode("utf-8"), object_pairs_hook=record)
    Draft202012Validator(schema, registry=registry).validate(data)
    digest = hashlib.sha256(raw).hexdigest()
    if not raw.endswith(b"\n") or root.name != digest:
        raise ValueError("unexpected descriptor encoding or identity")
    actual = []
    for path in root.rglob("*"):
        if path.is_symlink() or not (path.is_file() or path.is_dir()):
            raise ValueError(f"unexpected file type in bundle: {path}")
        if path.is_file() and path != descriptor:
            actual.append(path.relative_to(root).as_posix())
    if [entry["path"] for entry in data["inventory"]] != sorted(actual):
        raise ValueError("inventory must list every file once in sorted order")
    for entry in data["inventory"]:
        path = root / entry["path"]
        digest_file = hashlib.sha256()
        with path.open("rb") as file:
            while block := file.read(1024 * 1024):
                digest_file.update(block)
        found = "sha256:" + digest_file.hexdigest()
        if path.stat().st_size != entry["bytes"] or found != entry["digest"]:
            raise ValueError(f"size or digest mismatch for {path}")
    required = {"bin/meowy", "bin/ld.lld", "bin/clang", "bin/git", "lib/meowy/runtime.a",
                "sysroot/lib/libc.a", "sysroot/usr/include/stdint.h",
                "share/meowy/Cargo.lock", "share/meowy/bootstrap.json"}
    if missing := required.difference(actual):
        raise ValueError(f"missing components: {sorted(missing)}")
    for source in SCHEMAS.glob("*.schema.json"):
        if (root / "share/meowy/schemas" / source.name).read_bytes() != source.read_bytes():
            raise ValueError(f"schema differs: {source.name}")
    for file in ["bin/meowy", "share/meowy/bootstrap.json", "distribution.json"]:
        contents = (root / file).read_bytes()
        for directory in [ROOT, Path.home()]:
            if directory != Path("/") and str(directory).encode() in contents:
                raise ValueError(f"local build path in {file}")
    return {"version": data["release"], "digest": "sha256:" + digest}


def libraries(root, name):
    result = subprocess.run(["/usr/bin/ldd", root / "bin" / name], check=True,
                            capture_output=True, text=True, env={"PATH": "/usr/bin"}, timeout=30)
    for line in result.stdout.splitlines():
        lib, sep, path = line.strip().partition(" => ")
        if not sep:
            direct = lib.rsplit(" (0x", 1)[0]
            if direct in PLATFORM or direct == "linux-vdso.so.1":
                continue
            raise ValueError(f"unexpected loader record for {name}: {line}")
        if path == "not found":
            raise ValueError(f"missing {lib} for {name}")
        if lib in PLATFORM:
            continue
        if Path(lib).name != lib:
            raise ValueError(f"nonlocal library name: {lib}")
        target = Path(path.rsplit(" (0x", 1)[0])
        if target.resolve(strict=True) != root / "lib" / lib:
            raise ValueError(f"{name} uses an external {lib}")


def run(compiler, cwd, *args, status=0):
    result = subprocess.run([compiler, *args], cwd=cwd, capture_output=True,
                            env={"PATH": "", "CC": "absent", "XDG_CACHE_HOME": str(cwd / "cache"),
                                 "LIBRARY_PATH": "absent",
                                 "LDFLAGS": "-lnotavailable"}, timeout=60)
    if result.returncode != status or (status == 0 and result.stderr):
        raise ValueError(f"{args} exited {result.returncode}: {result.stderr[:300]!r}")
    return result


def git_project(root, work, identity):
    app = work / "git package"
    url = "https://example.com/geometry.git"
    repo = app / "cache/meowy/git" / hashlib.sha256(url.encode()).hexdigest()
    repo.mkdir(parents=True)

    def git(*args, data=b""):
        return subprocess.run([root / "bin/git", *args], cwd=repo, check=True, timeout=30,
                              env={"PATH": "", "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"},
                              input=data, capture_output=True).stdout.decode().strip()

    git("init", "--bare", "--quiet", "--template=", "--object-format=sha1")
    body = b"-> export : { -> count : 17 }\n"
    blob = git("hash-object", "-w", "--stdin", data=body)
    tree = git("hash-object", "-t", "tree", "-w", "--stdin",
               data=b"100644 mod.mwy\0" + bytes.fromhex(blob))
    author = "fixture <test@example.invalid> 1000000000 +0000"
    commit = f"tree {tree}\nauthor {author}\ncommitter {author}\n\nfixture\n".encode()
    revision = git("hash-object", "-t", "commit", "-w", "--stdin", data=commit)
    key = "git:" + hashlib.sha256(f"{url}\0{revision}\0.".encode()).hexdigest()
    data = b"meowy-tree-v1\0" + (7).to_bytes(4, "big") + b"mod.mwy\0" + len(body).to_bytes(8, "big") + body
    package = {"id": key, "source": url, "revision": revision, "directory": ".",
               "digest": "sha256:" + hashlib.sha256(data).hexdigest()}
    request = {"from": "local:.", "alias": "geometry", "fetch": url, "package": key,
               "selector": {"kind": "hash", "value": revision}}
    lock = {"schema": "meowy.lock", "version": 1, "distribution": identity,
            "packages": [package], "requests": [request]}
    tool = root / "bin/meowy"
    path = app / "mod.lock"
    (app / "mod.mwy").write_text(
        f'-> import : {{ -> geometry : {{ -> fetch : "{url}"; -> hash : "{revision}" }} }}\n'
        '-> build : { -> entry : "main.mwy" }\n')
    (app / "main.mwy").write_text('g : @"geometry"\n@"debug".print(g.count)\n')

    def verify(*args):
        output = run(tool, app, "deps", *args, "--offline").stdout
        if json.loads(path.read_bytes(), object_pairs_hook=record) != lock:
            raise ValueError(f"unexpected lock after deps {args}")
        return output

    output = verify("resolve")
    if revision.encode() not in output or package["digest"].encode() not in output:
        raise ValueError("first resolution omitted the selected revision or digest")
    for profile in ["debug", "release"]:
        result = run(tool, app, "run", "--offline", "--profile", profile)
        if result.stdout != b"17\n":
            raise ValueError("bundled Git object lookup failed")

    manifest = app / "mod.mwy"
    manifest.write_text(manifest.read_text().replace(f'hash : "{revision}"', 'ref : "main"'))
    git("update-ref", "refs/heads/main", revision)
    request["selector"] = {"kind": "ref", "value": "refs/heads/main"}
    verify("update", "geometry")
    before = path.read_bytes()
    (repo / "refs/heads/main").rename(work / "saved ref")
    verify("resolve")
    failed = run(tool, app, "deps", "update", "--offline", "--json", status=1)
    if failed.stdout or json.loads(failed.stderr)["code"] != "E501" or path.read_bytes() != before:
        raise ValueError("missing branch metadata did not preserve the prior lock")
    git("update-ref", "refs/heads/main", revision)
    verify("update")
    if path.read_bytes() != before:
        raise ValueError("unchanged selection changed the lock")


def relocate(source, identity):
    sys.path.insert(0, str(ROOT / "compiler/tests"))
    from conformance_fixtures import stage_case

    base = ROOT / "docs/conformance"
    cases = json.loads((base / "cases.json").read_bytes())["cases"]
    case = next(case for case in cases if case["id"] == "project_path_main")
    with tempfile.TemporaryDirectory(prefix="meowy-bundle-") as folder:
        work = Path(folder).resolve()
        root = work / "relocated bootstrap"
        shutil.copytree(source, root, symlinks=True)
        for name in ["meowy", "ld.lld", "clang", "git"]:
            libraries(root, name)
        git_project(root, work, identity)
        app = work / "application"
        app.mkdir()
        entry = stage_case(case, base, app)
        lock = app / "mod.lock"
        lock.write_text(json.dumps({"schema": "meowy.lock", "version": 1, "distribution": identity,
                                    "packages": [], "requests": []}) + "\n")
        before = lock.read_bytes()
        tool = root / "bin/meowy"
        version = run(tool, app, "--version").stdout.decode()
        if identity["version"] not in version or identity["digest"] not in version:
            raise ValueError("relocated compiler identity differs")
        for profile in ["debug", "release"]:
            args = [entry.name, "--offline", "--profile", profile]
            if run(tool, app, "check", *args).stdout:
                raise ValueError("check executed application output")
            if run(tool, app, "run", *args).stdout != case["expected"]["stdout"].encode():
                raise ValueError(f"unexpected {profile} application output")
        (root / "sysroot/lib/crti.o").write_bytes(b"changed")
        failed = run(tool, app, "run", entry.name, "--offline", "--json", status=1)
        if failed.stdout or json.loads(failed.stderr)["code"] != "E507" or lock.read_bytes() != before:
            raise ValueError("damaged input did not stop locked execution cleanly")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path)
    root = parser.parse_args().bundle.resolve(strict=True)
    identity = validate(root)
    relocate(root, identity)
    print(f"Verified {identity['version']} {identity['digest']}")
    print("Passed relocation, offline resolution and updates, locked debug/release runs and damaged-input rejection.")


if __name__ == "__main__":
    main()
