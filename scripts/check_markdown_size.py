#!/usr/bin/env python3
"""Pull Request が、Git が追跡する `.md` 全部の字数の合計を増やしていれば失敗する（#813）。

使い方：python3 scripts/check_markdown_size.py --base <mergeする前> --head <mergeした結果>

2つをそのまま比べる。head に branch の先頭を渡すと、base に先に入った変更の分だけ誤る。
字数は改行を含む文字の数で、`wc -m` と同じく UTF-8 で読めない byte は数えない。
"""

import argparse
import subprocess
import sys


def git(*args):
    return subprocess.run(["git", *args], check=True, stdout=subprocess.PIPE).stdout


def markdown_size(commit):
    size = 0
    for entry in git("ls-tree", "-r", "-z", "--full-tree", commit).split(b"\0"):
        # `<mode> <type> <object>\t<path>`。submodule の type は commit で、中身を読めない。
        fields, _, name = entry.partition(b"\t")
        if name.endswith(b".md") and fields.split()[1] == b"blob":
            size += len(git("cat-file", "blob", fields.split()[2]).decode("utf-8", "ignore"))
    return size


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", required=True)
    arguments = parser.parse_args()
    before = markdown_size(arguments.base)
    after = markdown_size(arguments.head)
    print(f"BEFORE={before} AFTER={after} DIFF={after - before:+d}")
    return 1 if after > before else 0


if __name__ == "__main__":
    sys.exit(main())
