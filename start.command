#!/bin/bash
# Install the user's local build. Installation authority remains in hook setup.
set -euo pipefail
umask 077

fail() { printf 'Ody preparation stopped: %s\n' "$*" >&2; exit 1; }
plain_file() { [ -f "$1" ] && [ ! -L "$1" ]; }
plain_directory() { [ -d "$1" ] && [ ! -L "$1" ]; }
prepare_directory() {
    if [ -e "$1" ] || [ -L "$1" ]; then
        plain_directory "$1" || fail "Path is not an ordinary directory: $1"
    else
        mkdir "$1"
    fi
}

[ "$#" -eq 0 ] || fail 'This command takes no arguments. Run start.command from the directory to install.'
[ ! -L "${BASH_SOURCE[0]}" ] || fail 'Run start.command directly from the installation directory instead of a symbolic link.'
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
for marker in Cargo.toml Cargo.lock starter.md 'JOB_CYCLE_FLOW.md' \
    apps/ody-bootstrap/Cargo.toml systems/project-system/Cargo.toml \
    skills/link.py skills/ody_skills/SKILL.md; do
    if [ "$marker" = 'JOB_CYCLE_FLOW.md' ] && \
        [ ! -e "$root/$marker" ] && [ ! -L "$root/$marker" ]; then
        marker=WORKFLOW.md
    fi
    plain_file "$root/$marker" || fail "Required system source file is missing or invalid: $marker"
done
for utility in git cargo rustc python3 shasum cc sed od tr; do
    command -v "$utility" >/dev/null || fail "Install the required command: $utility"
done
if [ "$(uname -s)" = Linux ]; then
    command -v sha256sum >/dev/null || fail 'Install the required command: sha256sum'
fi
git --version >/dev/null || fail 'Complete the Git installation first.'
if ! command -v codex >/dev/null; then
    [ -f /Applications/Codex.app/Contents/Info.plist ] || \
        [ -f "$HOME/Applications/Codex.app/Contents/Info.plist" ] || \
        fail 'Install the Codex app or CLI first: https://developers.openai.com/codex/'
fi

prepare_directory "$root/target"
prepare_directory "$root/target/release"
binary="$root/target/release/ody"
if [ -e "$binary" ] || [ -L "$binary" ]; then
    plain_file "$binary" || fail "Path is not an ordinary file: $binary"
fi
printf 'Building Ody source on this computer. The first build may download dependencies.\n'
binary=$(python3 - "$root" <<'PY'
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile

root = Path(sys.argv[1])
target = root / "target"
try:
    with tempfile.TemporaryFile(mode="w+t", encoding="utf-8") as output:
        result = subprocess.run([
            "cargo", "build", "--release", "--locked", "-p", "ody-bootstrap", "--bin", "ody",
            "--message-format=json-render-diagnostics", "--manifest-path", str(root / "Cargo.toml"),
            "--target-dir", str(target),
        ], cwd=root, stdout=output)
        if result.returncode:
            sys.exit(result.returncode)
        output.seek(0)
        outputs = set()
        for line in output:
            try:
                message = json.loads(line)
            except json.JSONDecodeError:
                continue
            if not isinstance(message, dict) or message.get("reason") != "compiler-artifact":
                continue
            metadata = message.get("target", {})
            if (not isinstance(metadata, dict) or metadata.get("name") != "ody"
                    or metadata.get("kind") != ["bin"] or not message.get("executable")):
                continue
            path = Path(message["executable"])
            if not path.is_absolute() or not path.is_relative_to(target) or ".." in path.parts:
                raise ValueError("The Cargo executable is outside the current build directory.")
            current = target
            for part in path.relative_to(target).parts:
                current = current / part
                info = current.lstat()
                if ((current == path and not stat.S_ISREG(info.st_mode))
                        or (current != path and not stat.S_ISDIR(info.st_mode))):
                    raise ValueError("The built executable path is invalid.")
            if not path.is_file() or not os.access(path, os.X_OK):
                raise ValueError("Cannot verify the built executable.")
            outputs.add(path)
        if len(outputs) != 1:
            raise ValueError("Cannot identify exactly one actual executable output from Cargo.")
        print(outputs.pop())
except (OSError, ValueError, TypeError) as error:
    print(str(error), file=sys.stderr)
    sys.exit(1)
PY
) || \
    fail 'Build failed. Check that Rust 1.88 or newer and a C compiler are installed. Existing installation settings have not been changed.'
plain_file "$binary" && [ -x "$binary" ] || fail 'Cannot verify the built executable.'

# Register standard Codex skills without rewriting user skills or MCP configuration.
python3 "$root/skills/link.py" || fail 'Could not prepare Codex skill links. Inspect the error; existing entries have been preserved.'

# A source download gets its own repository instead of borrowing a surrounding one.
if [ ! -e "$root/.git" ] && [ ! -L "$root/.git" ]; then
    git -C "$root" init --quiet
fi
git_root=$(git -C "$root" rev-parse --show-toplevel) || fail 'Cannot verify the Git repository for the current directory.'
[ "$(cd -- "$git_root" && pwd -P)" = "$root" ] || fail 'The source directory differs from the Git repository root.'
prepare_directory "$root/.xavi"

# Hooks require a separate product repository. An empty area or the unchanged
# release document templates can be initialized; existing user work is preserved.
prepare_directory "$root/project"
if [ ! -e "$root/project/.git" ] && [ ! -L "$root/project/.git" ]; then
    if ! python3 - "$root" <<'PY'
import hashlib
import json
from pathlib import Path
import stat
import sys


def plain_file(path):
    metadata = path.lstat()
    return stat.S_ISREG(metadata.st_mode) and metadata.st_nlink == 1


def initial_project():
    root = Path(sys.argv[1])
    project = root / "project"
    entries = {path.name for path in project.iterdir()}
    if not entries:
        return True
    if entries != {"doc"}:
        return False
    documents = project / "doc"
    if not stat.S_ISDIR(documents.lstat().st_mode):
        return False
    names = {
        "starter.md", "ender.md", "00_base_code_structrue.md", "01_full_implementation_plan.md",
        "02_recent_changes.md", "03_defects_and_cases.md", "03_case_history.md",
        "04_next_session_work.md", "05_read_before_path_that.md",
    }
    if {path.name for path in documents.iterdir()} != names:
        return False
    manifest = root / "distribution/source-manifest.json"
    if not plain_file(manifest):
        return False
    hashes = json.loads(manifest.read_text())["files"]
    return all(plain_file(documents / name)
               and hashes["project/doc/" + name] == hashlib.sha256((documents / name).read_bytes()).hexdigest()
               for name in names)


try:
    valid = initial_project()
except (OSError, ValueError, KeyError, TypeError):
    valid = False
sys.exit(0 if valid else 1)
PY
    then
        fail 'The project directory contains existing files but has no independent Git repository. Check the existing data association first.'
    fi
    git -C "$root/project" init --quiet
fi
plain_directory "$root/project/.git" || fail 'The project directory requires an independent Git repository.'
project_git_root=$(git -C "$root/project" rev-parse --show-toplevel)
[ "$(cd -- "$project_git_root" && pwd -P)" = "$root/project" ] || fail 'The project directory has a different Git root.'

status=$("$binary" hook status --repo-root "$root") || fail 'Cannot verify the existing installation. Inspect the error while preserving existing receipts and records.'
installation=$(printf '%s\n' "$status" | sed -n 's/.*"installation_id":"\([0-9a-f]\{64\}\)".*/\1/p')
if [ -z "$installation" ]; then
    [[ "$status" == *'"installation_id":null'* ]] || fail 'Cannot verify the installation ID.'
    installation=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
fi
[[ "$installation" =~ ^[0-9a-f]{64}$ ]] || fail 'Failed to prepare the installation ID.'
plan=$("$binary" hook setup-plan --repo-root "$root" --installation-id "$installation") || \
    fail 'Cannot prepare an update plan for the current installation. Inspect the error while preserving existing configuration and execution records.'
candidate=$(printf '%s\n' "$plan" | sed -n 's/.*"candidate_sha256":"\([0-9a-f]\{64\}\)".*/\1/p')
[[ "$candidate" =~ ^[0-9a-f]{64}$ ]] || fail 'Cannot verify the candidate returned by the installer.'
result=$("$binary" hook setup --repo-root "$root" --installation-id "$installation" --candidate-sha256 "$candidate") || \
    fail 'Installation did not complete. Inspect the error while preserving existing data and hook configuration.'
status=$("$binary" hook status --repo-root "$root")
[[ "$status" == *'"configured":true'* ]] || fail 'Failed to verify hook status after installation.'
printf 'Ody installation and hook configuration checks completed.\n'
if [[ "$result" == *'"fresh_session_required":true'* ]]; then
    printf 'Trust this directory in Codex and open a new session. Verify actual hook loading and the first response in that session.\n'
elif [[ "$result" == *'"status":"payload_updated"'* ]]; then
    printf 'The updated executable will be used from the next hook call.\n'
else
    printf 'Preserved the existing installation and binding.\n'
fi
