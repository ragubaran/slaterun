"""Approve a change only if weave says it affects at most `limit` symbols. Usage: blast_radius.py <weave> <limit>"""
import json
import subprocess
import sys

weave, limit = sys.argv[1], int(sys.argv[2])


def out(*cmd):
    p = subprocess.run(cmd, capture_output=True, text=True)
    if p.returncode:
        sys.exit(f"{cmd[0]} failed: {p.stderr.strip()}")
    return p.stdout


report = json.loads(out(weave, "blast", "--base", "main", "--format", "json"))
# A stale index undercounts dependents, so refuse to approve on one.
if report["indexed_sha"] != out("git", "rev-parse", "HEAD").strip():
    sys.exit("weave index is stale: run `weave index` first")
if not report["changed_files"]:
    sys.exit("no changed files against main: nothing to check")
n = report["impacted_count"]
kind = "approved" if n <= limit else "blocked"
print(json.dumps({"kind": kind, "data": {"impacted": n, "limit": limit}}))
