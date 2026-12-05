#!/usr/bin/env python3
"""Render a chart and check what the API server would refuse and `helm lint` does not.

Usage: ci/check-chart-render.py CHART_DIR [helm template arguments ...]

For every Deployment, StatefulSet and DaemonSet of the render:
  1. the selector's labels are all in the pod template's labels (else: "`selector` does not match template `labels`");
  2. every volume name and every volume mount name is a lower case DNS-1123 label, and every mount names a volume.
Both failed in 2.0.0 and 2.0.1: the chart overrode the pods' `app.kubernetes.io/name`, and named a volume `tenantsConfig`.
"""
import re
import subprocess
import sys

import yaml

DNS_1123 = re.compile(r"^[a-z0-9]([-a-z0-9]*[a-z0-9])?$")
WORKLOADS = {"Deployment", "StatefulSet", "DaemonSet"}


def main() -> int:
    chart, extra = sys.argv[1], sys.argv[2:]
    run = subprocess.run(["helm", "template", "check", chart, "-n", "check", *extra], capture_output=True, text=True)
    if run.returncode != 0:
        print(f"FAIL helm template {chart} failed:\n{run.stderr}")
        return 1
    out = run.stdout
    errors, seen = [], 0
    for doc in yaml.safe_load_all(out):
        if not doc or doc.get("kind") not in WORKLOADS:
            continue
        seen += 1
        name = f"{doc['kind']}/{doc['metadata']['name']}"
        template = doc["spec"]["template"]
        labels = (template.get("metadata") or {}).get("labels") or {}
        for key, want in (doc["spec"]["selector"].get("matchLabels") or {}).items():
            if labels.get(key) != want:
                errors.append(f"{name}: selector {key}={want!r} but the pod template has {labels.get(key)!r}")
        pod = template["spec"]
        volumes = {v["name"] for v in pod.get("volumes") or []}
        mounts = [m["name"] for c in (pod.get("containers") or []) + (pod.get("initContainers") or [])
                  for m in c.get("volumeMounts") or []]
        for v in sorted(volumes):
            if not DNS_1123.match(v):
                errors.append(f"{name}: volume name {v!r} is not a lower case DNS-1123 label")
        for m in mounts:
            if not DNS_1123.match(m):
                errors.append(f"{name}: volumeMount name {m!r} is not a lower case DNS-1123 label")
            if m not in volumes:
                errors.append(f"{name}: volumeMount {m!r} names no volume")
    if not seen:
        errors.append(f"{chart}: the render holds no workload")
    for e in errors:
        print(f"FAIL {e}")
    print(f"{chart}: {seen} workload(s) checked, {len(errors)} problem(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
