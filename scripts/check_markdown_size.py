#!/usr/bin/env python3
"""Pull Request が、Git が追跡する `.md` 全部の字数の合計を増やしていれば失敗する（#813）。

使い方：python3 scripts/check_markdown_size.py --base <baseのSHA> --head <headのSHA>

base との merge-base と head を比べる。字数は改行を含む文字の数（`wc -m` と同じ）である。
"""

import argparse
import subprocess
import sys


def git(*args):
    return subprocess.run(["git", *args], check=True, stdout=subprocess.PIPE).stdout.decode("utf-8")


def markdown_size(commit):
    names = git("ls-tree", "-r", "-z", "--name-only", "--full-tree", commit).split("\0")
    return sum(len(git("cat-file", "blob", f"{commit}:{name}")) for name in names if name.endswith(".md"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", required=True)
    arguments = parser.parse_args()
    before = markdown_size(git("merge-base", arguments.base, arguments.head).strip())
    after = markdown_size(arguments.head)
    print(f"BEFORE={before} AFTER={after} DIFF={after - before:+d}")
    return 1 if after > before else 0


if __name__ == "__main__":
    sys.exit(main())
