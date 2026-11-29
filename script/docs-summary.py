#!/usr/bin/env python3
"""Generate the SUMMARY.md file used to generate the mdbook version of the documentation"""

import re
from glob import iglob
from pathlib import Path

SUMMARY = "# Summary\n"
FILES = {"items": []}
SKIP = ["SUMMARY", "index"]


def process_file(f):
    path = Path(f)
    title = path.stem
    with open(f, encoding="utf-8") as file:
        for line in file:
            ltext = line.strip()
            m = re.match(r"\#+\s+(.*)", ltext)
            if m:
                title = m.group(1)
                break

    chain = [p.name for p in path.parents if p.name != "" and p.name != "docs"]
    chain.reverse()

    node = FILES
    for c in chain:
        if c not in node:
            node[c] = {"items": []}
        node = node[c]

    node["items"].append((path.stem, f, title))


def reroot(path):
    return re.sub(r"^(docs/)", "./", path)


def print_list(files, depth):
    prefix = "  " * depth
    for item in files["items"]:
        if item[0] == "index":
            print(f"{prefix}- [{item[2]}]({reroot(item[1])})")
    for item in sorted(files["items"]):
        if item[0] in SKIP or item[0] in files:
            continue
        print(f"{prefix}- [{item[2]}]({reroot(item[1])})")
    for item in sorted(files["items"]):
        if item[0] in SKIP or item[0] not in files:
            continue
        print(f"{prefix}- [{item[2]}]({reroot(item[1])})")
        print_list(files[item[0]], depth + 1)


def main():
    for f in iglob("docs/**/*.md", recursive=True):
        process_file(f)

    print(SUMMARY)
    print_list(FILES, 0)


if __name__ == "__main__":
    main()
