#!/usr/bin/env python3
"""TODO"""

import json
import os
import re
import sys


def process_content(chapter):
    content = chapter["content"]
    root_path = os.path.dirname(chapter["path"])

    # rewrite {#kb ...} and {#action ..}
    def kbd_replace(matchobj):
        kind = matchobj.group(1)
        content = matchobj.group(2)
        return f'<kbd class="{kind}">{content}</kbd>'

    content = re.sub(r"\{#(kb|action)\s([^}]+)\}", kbd_replace, content)

    # rewrite relative links to be relative to the root
    def link_replace(matchobj):
        title = matchobj.group(1)
        path = matchobj.group(2)
        path = os.path.join(root_path, path)
        return f"[{title}]({path})"

    content = re.sub(r"\[(.*)\]\((.*)\)", link_replace, content)
    return content


def main():
    if len(sys.argv) > 1 and sys.argv[1] == "supports":
        sys.exit(0)

    _context, book = json.load(sys.stdin)

    for item in book["items"]:
        item["Chapter"]["content"] = process_content(item["Chapter"])

    print(json.dumps(book))


if __name__ == "__main__":
    main()
