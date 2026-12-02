"""Build a single versioned user-facing log from the final installable index."""

import hashlib
import json
import re

VERSION = re.compile(r"(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})\Z")
MAX_DOCUMENT_BYTES = 1024 * 1024


def version_key(version):
    if not isinstance(version, str) or not VERSION.fullmatch(version):
        raise ValueError(f"Invalid source changelog version: {version!r}")
    return tuple(map(int, version.split(".")))


def read_source_changelogs(source_directory):
    logs = {}
    for path in sorted(source_directory.glob("*/changelog.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        source_id = data["sourceId"]
        releases = data["releases"]
        if not isinstance(source_id, str) or not re.fullmatch(r"[a-zA-Z0-9_.-]{1,160}", source_id) or source_id in logs:
            raise ValueError(f"Invalid or duplicate changelog source ID: {path}")
        if not isinstance(releases, dict) or not releases:
            raise ValueError(f"Expected releases by version: {path}")
        for version, changes in releases.items():
            version_key(version)
            if not isinstance(changes, list) or not changes or not all(
                isinstance(line, str) and line == line.strip() and 0 < len(line) <= 250
                and not any(ord(char) < 32 or ord(char) == 127 for char in line) for line in changes
            ):
                raise ValueError(f"Expected short plain-text changes for {version}: {path}")
        logs[source_id] = releases
    return logs


def emit_changelogs(notes, index, output_directory):
    published = {}
    for entry in index:
        entry.pop("changelog", None)
        source_id = entry["id"]
        releases = notes.get(source_id)
        if not releases:
            continue
        limit = version_key(entry["version"])
        eligible = sorted((v for v in releases if version_key(v) <= limit), key=version_key, reverse=True)
        if eligible:
            published[source_id] = [{"version": v, "changes": releases[v]} for v in eligible]
    if not published:
        return None

    payload = json.dumps({"schemaVersion": 1, "sources": published},
                         ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    if len(payload) > MAX_DOCUMENT_BYTES:
        raise ValueError("The source-library changelog exceeds the 1 MiB document budget.")
    digest = hashlib.sha256(payload).hexdigest()
    path = output_directory / f"source-changelogs-{digest}.json"
    path.write_bytes(payload)
    for entry in index:
        records = published.get(entry["id"])
        if records is not None:
            entry["changelog"] = {"path": path.name, "sha256": digest, "latestVersion": records[0]["version"]}
    return path
