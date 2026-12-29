"""The rule pack, checked by the real Swytchcode CLI. Offline: no sign-in and no provider call.
Usage: python3 -I tests/policy_pack.py path/to/swy"""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

pack = (Path(__file__).resolve().parents[1] / "policies/policies.json").read_bytes()
pinned = (Path(__file__).resolve().parents[1] / "policies/PACK.sha256").read_text().split()
swy = Path(sys.argv[1]).resolve(strict=True)

assert hashlib.sha256(pack).hexdigest() in pinned, "policies.json changed: name it in CHANGES.md and pin it"
assert json.loads(pack)["defaults"]["on_no_match"] == "deny", "a call no rule names must be refused"

with TemporaryDirectory() as home:
    project = Path(home) / "project"
    project.mkdir()

    def run(*args):
        return subprocess.run([swy, *args], cwd=project, text=True, capture_output=True, timeout=30,
                              env={"HOME": home, "PATH": os.defpath, "SWYTCHCODE_NO_TELEMETRY": "1"})

    made = run("init", "--non-interactive", "--editor=none", "--mode=sandbox")
    assert made.returncode == 0, made.stderr
    installed = project / ".swytchcode/integrations/policies.json"
    installed.write_bytes(pack)
    good = run("policy", "validate")
    assert good.returncode == 0, good.stdout + good.stderr
    installed.write_bytes(pack.replace(b'"deny"', b'"maybe"'))
    assert run("policy", "validate").returncode != 0, "the check must be able to fail"
print("policy pack: valid, pinned and closed by default")
