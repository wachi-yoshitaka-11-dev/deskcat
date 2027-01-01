#!/usr/bin/env python3
"""Synthetic fixtures for the GitHub and commit publication boundaries."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from check_publication import _without_verified_verbose_diff, staged_text
from lib.publication_guard import (
    CONFIG_NAME, Configuration, ScanError, load_config, read_text, scan_text,
)
from lib.publish_guards import secret_like


ROOT = Path(__file__).resolve().parent.parent
EMPTY = Configuration(False, ())
SPLIT = "本文の file を書く command と、投稿する command を分ける"
# CLI と hook は、自分の path から決めた repository root の `.publication.local.json` を読む。
# 手元にこの file があっても結果が変わらないよう、file の無い一時の root へ写して走らせる。
ISOLATED_FILES = ("scripts/check_publication.py", "scripts/lib/publication_guard.py",
                  "scripts/lib/publish_guards.py", "scripts/hooks/publication_guard_hook.py",
                  "scripts/hooks/command_line.py")


def private_address():
    return ".".join(("192", "168", "12", "34"))


def mailbox(local):
    return local + "@" + "laboratory.tld"


class PublicationPatterns(unittest.TestCase):
    def categories(self, value, config=EMPTY):
        return {item.category for item in scan_text(value, config)}

    def test_private_networks_and_documentation_ranges(self):
        for octets in (("10", "2", "3", "4"), ("172", "20", "1", "2"),
                       ("192", "168", "4", "5")):
            with self.subTest(octets=octets):
                self.assertIn("private IP", self.categories(".".join(octets)))
        for octets in (("192", "0", "2", "1"), ("198", "51", "100", "7"),
                       ("203", "0", "113", "9")):
            with self.subTest(octets=octets):
                self.assertNotIn("private IP", self.categories(".".join(octets)))
        self.assertEqual(self.categories("999.999.999.999"), set())

    def test_mac_secret_certificate_and_credentials(self):
        mac = ":".join(("02", "00", "00", "00", "00", "01"))
        self.assertIn("MAC/BSSID", self.categories(mac))
        self.assertIn("MAC/BSSID", self.categories(".".join(("0200", "0000", "0001"))))
        self.assertIn("secret or certificate", self.categories("ghp_" + "x" * 24))
        self.assertIn("secret or certificate", self.categories("-----BEGIN " + "CERTIFICATE-----"))
        self.assertIn("secret or certificate", self.categories("id=user " + "password" + "=synthetic-value"))
        self.assertIn("secret or certificate", self.categories("Authorization: Bearer " + "a" * 20))
        self.assertNotIn("secret or certificate", self.categories("password" + "=<placeholder>"))
        self.assertIn("secret or certificate", self.categories("password" + "=<synthetic-secret-value>"))
        for name in ("WIFI_PASSWORD", "db-password", "export A_B_TOKEN", "- GITHUB_TOKEN", '{"MY_API_KEY', "client_secret"):
            value = "x1" * 6
            for text in (f"{name}={value}", f'{name}: "{value}"', f'{name}": "{value}"'):
                with self.subTest(text=text.replace(value, "VALUE")):
                    self.assertIn("secret or certificate", self.categories(text))
                    self.assertTrue(secret_like("safe\n" + text))
        self.assertIn("secret or certificate", self.categories("X_" + "TOKEN=eyJ" + "x1" * 6 + ".x1x1"))
        self.assertIn("secret or certificate", self.categories("export " + "TOKEN=" + "x1" * 6))
        for text in ("WIFI_PASSWORD=<placeholder>", "export WIFI_PASSWORD=${WIFI_PASSWORD2}", 'WIFI_PASSWORD="${WIFI_PASSWORD2}"',
                     "GITHUB_TOKEN=${{secrets.S3_TOKEN}}", "pub wifi_password: String,", 'let wifi_password = env!("WIFI_PASSWORD2");',
                     "next_token = parse_token(line2)", "client_secret: 未設定", "export TOKEN=<placeholder>", "export TOKEN=${GITHUB_TOKEN}",
                     "export TOKEN=your-token-here", "WIFI_PASSWORD: 8文字以上のASCIIの値",
                     "DB_PASSWORD=process.env.DB_PASSWORD2", "AWS_SECRET=config.s3_secret_name", "next_token = tokens[index1]",
                     "next_token = parse_token2(line)", "next_token = response2.next_token", "max_token: 4096", "WIFI_PASSWORD=changeme"):
            with self.subTest(text=text):
                self.assertEqual(self.categories(text), set())
                self.assertFalse(secret_like(text))
        reference = "password" + '=os.getenv("SYNTHETIC")'
        self.assertNotIn("secret or certificate", self.categories(reference))
        self.assertIn("secret or certificate", self.categories(reference + " + literal"))

    def test_line_separators(self):
        credential, bearer = "password" + "={}synthetic-value", "Bearer {}" + "a" * 20
        leading = "safe{}" + "token" + ": synthetic-value"
        for mark in "\v\f\x1c\x1d\x1e\x85\u2028\u2029":
            for form in (credential, bearer, leading):
                with self.subTest(mark=ascii(mark), form=form):
                    self.assertIn("secret or certificate", self.categories(form.format(mark)))
        for mark in ("\n", "\r", "\r\n"):
            with self.subTest(mark=ascii(mark)):
                self.assertIn("secret or certificate", self.categories(leading.format(mark)))
                self.assertEqual(self.categories(credential.format(mark)), set())
                self.assertEqual([item.line for item in scan_text("a\u2028b" + mark + private_address(), EMPTY)], [2])

    def test_email_examples_bot_and_trailer(self):
        self.assertIn("email", self.categories(mailbox("person")))
        self.assertNotIn("email", self.categories(mailbox("noreply")))
        self.assertNotIn("email", self.categories("Co-Authored-By: Helper <" + mailbox("service-bot") + ">"))
        self.assertIn("email", self.categories(mailbox("service-bot")))
        self.assertNotIn("email", self.categories("writer@" + "example.com"))
        self.assertNotIn("email", self.categories("writer@" + "example.invalid"))

    def test_optional_local_entries_and_missing_configuration(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.assertFalse(load_config(root).present)
            self.assertIn("private IP", self.categories(private_address(), load_config(root)))
            (root / CONFIG_NAME).write_text(json.dumps({
                "names": ["Invented Person"], "emails": [mailbox("local-person")],
                "ssids": ["Fictional Wireless"], "identifiers": ["Synthetic Label"],
            }))
            config = load_config(root)
            self.assertTrue(config.present)
            self.assertIn("local names", self.categories("invented person", config))
            self.assertIn("local ssids", self.categories("fictional wireless", config))
            self.assertIn("local emails", self.categories(mailbox("local-person"), config))
            self.assertIn("local identifiers", self.categories("synthetic label", config))
            self.assertIn("local ssids", self.categories("Ｆｉｃｔｉｏｎａｌ Ｗｉｒｅｌｅｓｓ", config))

    def test_invalid_configuration_and_unreadable_input_stop(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / CONFIG_NAME
            path.write_text('{"names": ["invented"]}')
            with self.assertRaises(ScanError):
                load_config(root)
            path.write_text(json.dumps({"names": [""], "emails": [], "ssids": [], "identifiers": []}))
            with self.assertRaises(ScanError):
                load_config(root)
            with self.assertRaises(ScanError):
                read_text(root / "missing.txt")
            with self.assertRaises(ScanError):
                scan_text(chr(0xD800), EMPTY)
            path.write_text(json.dumps({"names": ["item" + str(i) for i in range(257)],
                                        "emails": [], "ssids": [], "identifiers": []}))
            with self.assertRaises(ScanError):
                load_config(root)


class PublicationEntrypoints(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        directory = tempfile.TemporaryDirectory()
        cls.addClassCleanup(directory.cleanup)
        root = Path(directory.name)
        for relative in ISOLATED_FILES:
            (root / relative).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / relative, root / relative)
        if (root / CONFIG_NAME).exists():
            raise RuntimeError("isolated root must not contain the local configuration")
        cls.cli = root / "scripts" / "check_publication.py"
        cls.hook = root / "scripts" / "hooks" / "publication_guard_hook.py"

    def test_manual_command_reports_partial_coverage_without_values(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "body.txt"
            value = private_address()
            path.write_text(value)
            run = subprocess.run([sys.executable, str(self.cli), "--file", str(path)],
                                 capture_output=True, text=True, check=False)
            self.assertEqual(run.returncode, 1)
            self.assertIn("NOT checked", run.stdout)
            self.assertIn("private IP", run.stderr)
            self.assertNotIn(value, run.stdout + run.stderr)
            missing = subprocess.run([sys.executable, str(self.cli), "--file", str(path) + ".missing"],
                                     capture_output=True, text=True, check=False)
            self.assertEqual(missing.returncode, 2)

    def test_staged_additions_and_binary_failure_without_a_commit(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            path = root / "note.txt"
            path.write_text("safe\n" + private_address() + "\n")
            subprocess.run(["git", "add", "note.txt"], cwd=root, check=True)
            self.assertIn("private IP", {item.category for item in scan_text(staged_text(root), EMPTY)})
            for mark in "\r\v\f\x1c\x1d\x1e\x85\u2028\u2029":
                for start in ("", "diff --git "):
                    with self.subTest(mark=ascii(mark), start=start):
                        added = f"safe{mark}{start}{private_address()}\nlast"
                        path.write_bytes((added + "\n").encode("utf-8"))
                        subprocess.run(["git", "add", "note.txt"], cwd=root, check=True)
                        self.assertEqual(staged_text(root), added)
                        self.assertIn("private IP", {item.category for item in scan_text(added, EMPTY)})
            (root / "binary.bin").write_bytes(b"\x00\xff\x00")
            subprocess.run(["git", "add", "binary.bin"], cwd=root, check=True)
            with self.assertRaises(ScanError):
                staged_text(root)

    def test_git_hooks_call_shared_scan_before_commit(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            (root / "scripts" / "lib").mkdir(parents=True)
            (root / ".githooks").mkdir()
            for relative in ("scripts/check_publication.py", "scripts/lib/publication_guard.py",
                             "scripts/lib/publish_guards.py", "scripts/precommit_lint.py",
                             ".githooks/pre-commit", ".githooks/commit-msg"):
                shutil.copy2(ROOT / relative, root / relative)
            (root / "note.txt").write_text(private_address())
            subprocess.run(["git", "add", "note.txt"], cwd=root, check=True)
            pre = subprocess.run([str(root / ".githooks" / "pre-commit")], cwd=root,
                                 capture_output=True, text=True, check=False)
            self.assertEqual(pre.returncode, 1)
            self.assertNotIn(private_address(), pre.stdout + pre.stderr)
            (root / "note.txt").write_text("safe")
            subprocess.run(["git", "add", "note.txt"], cwd=root, check=True)
            self.assertEqual(subprocess.run([str(root / ".githooks" / "pre-commit")], cwd=root,
                                            capture_output=True, check=False).returncode, 0)
            message = root / "message.txt"
            message.write_text(mailbox("person"))
            commit_msg = subprocess.run([str(root / ".githooks" / "commit-msg"), str(message)],
                                        cwd=root, capture_output=True, text=True, check=False)
            self.assertEqual(commit_msg.returncode, 1)
            self.assertNotIn(mailbox("person"), commit_msg.stdout + commit_msg.stderr)

    def test_verbose_commit_ignores_only_git_generated_diff(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            (root / "scripts" / "lib").mkdir(parents=True)
            (root / ".githooks").mkdir()
            for relative in ("scripts/check_publication.py", "scripts/lib/publication_guard.py",
                             "scripts/lib/publish_guards.py", "scripts/precommit_lint.py",
                             ".githooks/pre-commit", ".githooks/commit-msg"):
                shutil.copy2(ROOT / relative, root / relative)
            for key, value in (("user.name", "Example User"),
                               ("user.email", "writer@example.invalid")):
                subprocess.run(["git", "config", key, value], cwd=root, check=True)
            note = root / "note.txt"
            note.write_text(private_address() + "\n")
            subprocess.run(["git", "add", "note.txt"], cwd=root, check=True)
            subprocess.run(["git", "-c", "core.hooksPath=/dev/null", "commit", "-qm", "initial"],
                           cwd=root, check=True)
            note.write_text("safe text\n")
            subprocess.run(["git", "add", "note.txt"], cwd=root, check=True)
            editor = root / "editor.sh"
            editor.write_text('#!/bin/sh\ncp "$1" "$PWD/verbose-template.txt"\n'
                              'sed -i "1i safe subject" "$1"\n')
            editor.chmod(0o755)
            run = subprocess.run(["git", "-c", "core.hooksPath=.githooks", "commit", "-v"],
                                 cwd=root, env={**os.environ, "GIT_EDITOR": str(editor)},
                                 capture_output=True, text=True, check=False)
            self.assertEqual(run.returncode, 0, run.stderr)
            self.assertIn(private_address(), (root / "verbose-template.txt").read_text())
            committed = subprocess.run(["git", "log", "-1", "--format=%B"], cwd=root,
                                       capture_output=True, text=True, check=True).stdout
            self.assertEqual(committed.strip(), "safe subject")
            message = root / "message.txt"
            message.write_text("safe subject\n# ------------------------ >8 ------------------------\n"
                               + private_address() + "\n")
            rejected = subprocess.run([str(root / ".githooks" / "commit-msg"), str(message)],
                                      cwd=root, capture_output=True, text=True, check=False)
            self.assertEqual(rejected.returncode, 1)
            self.assertNotIn(private_address(), rejected.stdout + rejected.stderr)
            note.write_text("next safe text\n")
            subprocess.run(["git", "add", "note.txt"], cwd=root, check=True)
            patch = subprocess.run(
                ["git", "diff", "--cached", "--no-ext-diff", "--no-textconv", "--no-color"],
                cwd=root, capture_output=True, text=True, check=True,
            ).stdout
            other_marker = ("X ------------------------ >8 ------------------------\n"
                            "X Do not modify or remove the line above.\n"
                            "X Everything below it will be ignored.\n")
            self.assertEqual(_without_verified_verbose_diff("safe subject\n" + other_marker + patch),
                             "safe subject\n" + other_marker + patch)
            editor.write_text('#!/bin/sh\n'
                              + f'sed -i "1i # {private_address()}" "$1"\n'
                              + 'sed -i "1i safe subject" "$1"\n')
            retained = subprocess.run(
                ["git", "-c", "core.hooksPath=.githooks", "commit", "-v",
                 "--cleanup=verbatim"], cwd=root,
                env={**os.environ, "GIT_EDITOR": str(editor)},
                capture_output=True, text=True, check=False,
            )
            self.assertEqual(retained.returncode, 1)
            self.assertNotIn(private_address(), retained.stdout + retained.stderr)
            message.write_text("safe subject\n# Please enter the commit message for your changes. Lines starting\n"
                               "# with '#' will be ignored, and an empty message aborts the commit.\n"
                               "# " + private_address() + "\n")
            forged = subprocess.run([str(root / ".githooks" / "commit-msg"), str(message)],
                                    cwd=root, capture_output=True, text=True, check=False)
            self.assertEqual(forged.returncode, 1)

    def _hook(self, command):
        return subprocess.run([sys.executable, str(self.hook)],
                              input=json.dumps({"tool_input": {"command": command}}),
                              capture_output=True, text=True, check=False)

    def test_claude_hook_checks_comments_and_review_replies(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "body.txt"
            value = private_address()
            path.write_text(value)
            blocked = self._hook(f"gh issue comment 1 --body-file {path}")
            self.assertIn('"permissionDecision": "deny"', blocked.stdout)
            self.assertNotIn(value, blocked.stdout + blocked.stderr)
            review = self._hook('gh pr review 1 --body "' + mailbox("person") + '"')
            self.assertIn('"permissionDecision": "deny"', review.stdout)
            safe = self._hook('gh pr review 1 --body "' + mailbox("noreply") + '"')
            # hook が落ちても stdout は空になるので、終了の値も見る。
            self.assertEqual(safe.returncode, 0)
            self.assertEqual(safe.stdout, "")
            self.assertIn("NOT checked", safe.stderr)
            unreadable = self._hook("gh issue comment 1 --body-file /missing/body.txt")
            self.assertIn('"permissionDecision": "deny"', unreadable.stdout)

    def test_claude_hook_checks_titles_and_api_fields(self):
        value = private_address()
        title = self._hook('gh issue create --title "' + value + '" --body "safe"')
        self.assertIn('"permissionDecision": "deny"', title.stdout)
        api = self._hook('gh api -X POST repos/owner/repo/issues/1/comments -f body="' + value + '"')
        self.assertIn('"permissionDecision": "deny"', api.stdout)
        raw_at = self._hook("gh api -X POST repos/owner/repo/issues/1/comments -f body=@missing-file")
        # 通す形は、hook が落ちても stdout は空になるので、終了の値も見る。
        self.assertEqual(raw_at.returncode, 0)
        self.assertEqual(raw_at.stdout, "")
        typed_at = self._hook("gh api -X POST repos/owner/repo/issues/1/comments -F body=@missing-file")
        self.assertIn('"permissionDecision": "deny"', typed_at.stdout)
        graphql = self._hook("gh api graphql -f 'query=query($id: ID!){node(id: $id){id}}'")
        self.assertEqual(graphql.returncode, 0)
        self.assertEqual(graphql.stdout, "")
        missing = self._hook("gh api -X POST repos/owner/repo/issues/1/comments")
        self.assertIn('"permissionDecision": "deny"', missing.stdout)
        metadata = self._hook("gh issue edit 1 --add-label type:maintenance")
        self.assertEqual(metadata.returncode, 0)
        self.assertEqual(metadata.stdout, "")
        approval = self._hook("gh pr review 1 --approve")
        self.assertEqual(approval.returncode, 0)
        self.assertEqual(approval.stdout, "")
        expanded = self._hook('gh issue comment 1 --body "$BODY"')
        self.assertIn('"permissionDecision": "deny"', expanded.stdout)

    def test_claude_hook_denies_personal_paths_only_in_the_text_that_is_sent(self):
        """送る文に個人の絶対 path の形があれば止める。手元の file の path だけなら止めない。"""
        value = "/" + "home/someone/work/x.log"
        windows = "C:" + "\\Users\\someone\\x.log"
        marker = "個人の絶対 path"
        with tempfile.TemporaryDirectory() as directory:
            local = Path(directory) / "home" / "someone"
            local.mkdir(parents=True)
            clean, flagged = local / "clean.txt", local / "flagged.txt"
            clean.write_text("safe")
            flagged.write_text(f"log: {value}")
            escaped, slashes, nested, lines = (local / f"{name}.json" for name in ("a", "b", "c", "d"))
            escaped.write_text(json.dumps({"body": f"log: {windows}"}))
            slashes.write_text(json.dumps({"body": value}).replace("/", "\\/"))
            nested.write_text(json.dumps({"query": f"mutation {{ a(body: {json.dumps(windows)}) }}"}))
            # `\\` の付いた語の直後や行末の `\\` で改行する文は、復号しないと共有の path に見える。
            # 名前の無い home も、文字列の終わりの引用符を名前と読まない。
            lines.write_text(json.dumps({"body": "target\\debug\nnext \\d\nbuild \\\n--release\nend /" + "home/"}))
            denied = (f'gh issue comment 5 --body "log: {value}"', f"gh issue comment 5 --body-file {flagged}",
                      f'gh issue create --title "{value}" --body safe', f"gh pr create --title t -F {flagged}",
                      f'gh pr review 5 --comment --body "{value}"', f"gh pr edit 5 --body-file={flagged}",
                      f'gh api sample -f body="{value}"', f"gh api sample -F body=@{flagged}",
                      f"gh api sample --input {flagged}", f"gh api sample --input {escaped}",
                      f"gh api sample --input {slashes}", f"gh api graphql --input {nested}",
                      # 復号や、1つに直した形だけでは見つからない書き方。
                      "gh api graphql -f b='" + "\\\\" + "server\\someone'",
                      "gh api sample -f body='" + '{"p": "' + "\\\\" + "server\\backup" + '"}\'',
                      f"gh api graphql -f query='{json.dumps(windows)}'", f"gh issue comment 5 --body '{windows}'",
                      f'gh issue close 5 --comment "{value}"', f'gh pr close 5 -c "{value}"',
                      f'gh pr merge 5 --body "{value}"', f'gh pr merge 5 --subject="{value}"',
                      f"gh pr merge 5 --body-file {flagged}", f'gh pr revert 5 --title "{value}"',
                      f'gh release create v1 --notes "{value}"', f'gh release edit v1 -n "{value}"',
                      f'gh release create v1 -t "{value}"', f"gh release create v1 --notes-file {flagged}",
                      f'gh gist create a.txt --desc "{value}"', f'gh gist edit 5 -d "{value}"',
                      f'gh issue comment 5 --body safe && gh issue comment 6 --body "{value}"',
                      f'gh project item-create 5 --owner o --title t --body "{value}"',
                      f'gh project item-edit --id a --text "{value}"', f'gh label create a -d "{value}"',
                      f'gh repo edit --description="{value}"', f"timeout 9 gh issue comment 5 --body 'log: {value}'",
                      f'x=$(gh project item-create 5 --body "{value}")', f"timeout 9 gh api sample -f body='log: {value}'",
                      f"timeout 9 gh issue comment 5 --body $'log: {value}'", f"timeout 9 gh issue close 5 -c '{value}'",
                      f"timeout 9 gh -R a/b pr create -t '{value}'", f"timeout 9 gh label create a -d '{value}'",
                      f"timeout 9 gh api sample -f 'a[][body]={value}'", f"timeout 9 gh workflow run x.yml -f log-path={value}", f'gh project edit 5 -d "{value}"',
                      f'gh project edit 5 --readme "{value}"', f'x="$(gh pr comment 5 --body "{value}")"',

                      f'gh issue comment 5 --body "log: {value.replace("/", "-")}"',
                      # `<home>` への置き換えでは直らない形。
                      'gh issue comment 5 --body "file://<home>/x.log"',
                      'gh issue comment 5 --body "/' + 'home/<someone>/x.log"',
                      'gh issue comment 5 --body "/' + 'users/someone/projects"',
                      "gh issue comment 5 --body '" + "\\\\" + "server\\someone'")
            passed = (f"gh issue comment 5 --body-file {clean}", f"gh api sample --input {clean}",
                      f"gh pr merge 5 --body-file {clean}", f"gh issue view 5 > {local}/out.txt",
                      f"cd {local} && gh issue comment 5 --body safe", f"gh issue comment 5 -b safe --repo {local}",
                      f"gh release create v1 {local}/a.zip --notes-file {clean}", f"gh pr list --repo {local}",
                      f"gh gist create {local}/a.txt --desc safe",
                      f"gh api sample --input {lines}",
                      f"gh run download 5 --dir {local}", f"gh api sample --cache 1h > {local}/out.json",
                      f'gh search code "{value}"', f"timeout 9 gh issue comment 5 --body safe > {local}/out.txt",
                      f"timeout 9 gh pr view 5 --json body | tee {local}/a",
                      f"gh api sample -F body=@{clean}", f"gh pr view 5 > b && python3 tool.py --text {local}/a",
                      f"echo \"gh pr comment 5 --body 'safe'\" > c; cd {local}; echo \"gh pr view\"",
                      f"gh pr view 5 --json title -t {local}/a", f"timeout 9 gh pr view 5 --json title -t {local}/a",
                      f"gh pr view 5; tool --title {local}/a", f"bash <<'EOF'\ngh pr view 5\nmktemp -d {local}/t\nEOF", f"gh pr view 5 2>&1 | grep -b {local}/a", f"cp {local}/a b; timeout 9 gh pr view 5", f"cat {flagged} ; gh pr view 5 --json body",
                      'gh issue comment 5 --body "<home>/work/x.log"', "gh issue comment 5 --body '<home>\\x.log'",
                      'gh issue comment 5 --body "https://github.com/users/someone/projects/5"')
            for commands, expected in ((denied, True), (passed, False)):
                for command in commands:
                    with self.subTest(command=command, expected=expected):
                        result = self._hook(command)
                        self.assertEqual(result.returncode, 0)
                        output = json.loads(result.stdout)["hookSpecificOutput"] if result.stdout else {}
                        # 理由の文は1回だけ出す。
                        self.assertEqual(output.get("permissionDecisionReason", "").count(marker), int(expected))
                        if expected:
                            self.assertEqual(output["permissionDecision"], "deny")
                            self.assertNotIn("someone", result.stdout + result.stderr)

    def test_claude_hook_is_not_skipped_by_quoted_spelling(self):
        """引用符で `gh` の綴りを崩しても、秘密の検査が抜けない。"""
        value = private_address()
        for command in (f'"g"h issue comment 1 --body "{value}"', f"g''h pr comment 1 --body '{value}'"):
            with self.subTest(command=command.split()[0]):
                blocked = self._hook(command)
                self.assertIn('"permissionDecision": "deny"', blocked.stdout)
                self.assertNotIn(value, blocked.stdout + blocked.stderr)

    def test_claude_hook_is_not_hidden_by_repo_option_placement_or_aliases(self):
        """`-R` の置き方と gh の別名で、秘密の検査が抜けない。"""
        value = private_address()
        for command in (
            f'gh pr -R o/r comment 5 --body "{value}"',
            f'gh -Ro/r pr comment 5 --body "{value}"',
            f'gh issue -R o/r comment 5 --body "{value}"',
            f'gh pr -R o/r review 5 --comment --body "{value}"',
            f'gh -Ro/r issue edit 5 --body "{value}"',
            # gh は `gh --method POST api …` を実行する（`gh -Ro/r api` は gh が拒む）。
            f'gh --method POST api repos/o/r/issues/5/comments -f body="{value}"',
            f'gh -Ro/r api repos/o/r/issues/5/comments -f body="{value}"',
            # 値が先頭の3語に入る形でも、理由の文に値を書き写さない。
            f'gh pr --body "{value}" comment 5',
            f'gh --body "{value}" pr comment 5',
            # 値に秘密が無くても、読めない形は止める（本文を読まずに通さない）。
            'gh pr -R o/r comment 5 --body "safe"',
        ):
            with self.subTest(command=command):
                result = self._hook(command)
                self.assertIn('"permissionDecision": "deny"', result.stdout)
                self.assertNotIn(value, result.stdout + result.stderr)
        for command in (f'gh pr new --title t --body "{value}"',
                        f'gh issue new --title "{value}" --body "safe"'):
            with self.subTest(command=command):
                result = self._hook(command)
                self.assertIn('"permissionDecision": "deny"', result.stdout)
                # 読めない形として止めたのではなく、本文を読んで秘密として止めた。
                self.assertIn("Publication scan blocked GitHub text", result.stdout)
                self.assertNotIn(value, result.stdout + result.stderr)
        for command in ('gh pr comment 5 -R o/r --body "safe"', "gh pr -R o/r list",
                        "gh -Ro/r issue view 5", 'gh pr new --title t --body "safe"'):
            with self.subTest(command=command):
                # hook が落ちても stdout は空になるので、終了の値も見る。
                result = self._hook(command)
                self.assertEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")

    def test_claude_hook_does_not_skip_the_scan_for_help_in_a_value_position(self):
        """値の位置などの `--help`／`-h` で、本文と件名の走査が抜けない。

        下の止める形では、gh はその語を
        値として読むか、後の `--help=false` を採るか、shell が redirect の先として消すので、
        help を出さずに投稿しうる。
        """
        value = private_address()
        for command in (
            f'gh issue comment 5 --body "{value}" --title --help',
            f'gh issue create --title "{value}" --body -h',
            f'gh pr create --title t --body "{value}" --base --help',
            f'gh pr comment 5 -b "{value}" -R -h',
            f'gh issue edit 5 --title "{value}" --add-label --help',
            f'gh pr review 5 --comment -b "{value}" --help --help=false',
            f'gh issue comment 5 --body "{value}" > --help',
        ):
            with self.subTest(command=command):
                result = self._hook(command)
                self.assertIn("Publication scan blocked GitHub text", result.stdout)
                self.assertNotIn(value, result.stdout + result.stderr)
        # 本文が値の位置の `--help` そのものでも、読める本文として走査して通す。
        for command in ("gh issue comment 5 --body --help", "gh pr create --title -h --body safe"):
            with self.subTest(command=command):
                result = self._hook(command)
                self.assertEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")
                self.assertIn("NOT checked", result.stderr)
        # 本当の help は、今のとおり走査せずに通す。
        for command in ("gh issue comment --help", "gh pr create -h", "gh issue comment 5 --help",
                        "gh pr review -h", "gh -R o/r issue edit --help"):
            with self.subTest(command=command):
                result = self._hook(command)
                self.assertEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")
                self.assertNotIn("Publication scan", result.stderr)
        # ほかの option と並べた help は、本文が無ければ止め、`--help` だけで引くよう案内する。
        result = self._hook("gh pr create --fill --help")
        self.assertIn('"permissionDecision": "deny"', result.stdout)
        self.assertIn("--help", result.stdout)
        # shell が `-` で始まる語に書き換えうる語（glob、tilde）があれば、help と見なさない。
        for command in ("gh issue comment 5 --help *", "gh issue comment 5 --help [-]-body=x",
                        "gh issue comment 5 --help ?", "gh issue comment 5 --help ~ ~-",
                        "gh issue comment 5 --help ~+"):
            with self.subTest(command=command):
                result = self._hook(command)
                self.assertIn("was not read as help", result.stdout)
        # 番号・URL・branch 名と並べた help は、今のとおり通す。
        for command in ("gh pr comment https://github.com/o/r/pull/5 --help",
                        "gh pr edit fix/977-x --help"):
            with self.subTest(command=command):
                result = self._hook(command)
                self.assertEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")

    def test_claude_hook_asks_about_spellings_that_cannot_be_checked(self):
        """merge・close・reopen の、確かめられない書き方は人に聞く。値が見つかれば止める。"""
        value = private_address()

        def decided(command):
            result = self._hook(command)
            self.assertEqual(result.returncode, 0)
            self.assertNotIn(value, result.stdout + result.stderr)
            if not result.stdout:
                return None, ""
            output = json.loads(result.stdout)["hookSpecificOutput"]
            return output["permissionDecision"], output["permissionDecisionReason"]

        def asked(command, reason):
            with self.subTest(command=command.replace(value, "VALUE")):
                decision, text = decided(command)
                self.assertEqual(decision, "ask")
                self.assertIn(reason, text)

        # 値で止まらない語は、長さによらず人に聞く。
        for command in ("gh pr close 5 -dcsafe", "gh pr merge 5 -sd", "gh issue close 5 -csafe",
                        "gh pr close 5; ls -rt", "gh pr close 5 -dddcsafe",
                        "gh pr close 5 -ddddcsafe"):
            asked(command, "`-` と英字で始まる3字以上の語")
        for command in (f'gh pr close 5 -c"{value}"', f'gh pr close 5 -ddc"{value}"', f'gh pr close 5 -dddc"{value}"',
                        f'gh pr close 5 -ddddc"{value}"'):
            with self.subTest(command=command.replace(value, "VALUE")):
                self.assertEqual(decided(command)[0], "deny")
        for command in ("gh issue close 5 --comment '- done'", "gh issue close 5 --comment -5度"):
            with self.subTest(command=command):
                self.assertEqual(decided(command), (None, ""))
        self.assertEqual(
            decided(f'gh pr close 5 -dcsafe ; gh issue close 6 --comment "{value}"')[0], "deny")
        # 決めた形でない merge の本文の file は、値が見つからなくても人に聞く。
        merge = "gh pr merge 5 --squash --subject safe"
        with tempfile.TemporaryDirectory() as directory:
            clean, flagged = Path(directory) / "clean.txt", Path(directory) / "body.txt"
            clean.write_text("safe")
            flagged.write_text(value)
            for option in ("--body-file ", "--body-file=", "-F "):
                asked(f"{merge} {option}{clean}", "同じ物かは確かめていない")
            asked(f"{merge} --body-file {clean} --subject -F", "同じ物かは確かめていない")
            asked(f"{merge} -F{clean}", "`-` と英字で始まる3字以上の語")
            for command in (f"{merge} --body-file {flagged}", f"{merge} --body-file={flagged}",
                            f"{merge} -F {flagged}", f"{merge} -F{flagged}",
                            f"{merge} -F{directory}/missing.txt", f"{merge} -F-",
                            # 聞く形があっても、後ろの gh の値で止める。
                            f'{merge} -F {clean} ; gh issue comment 6 --body "{value}"'):
                with self.subTest(command=command.replace(value, "VALUE")):
                    self.assertEqual(decided(command)[0], "deny")

    def test_claude_hook_checks_merge_messages_and_state_change_comments(self):
        """merge の件名・本文と、close・reopen に付けるコメントも走査する。"""
        value = private_address()
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "body.txt"
            path.write_text(value)
            clean = Path(directory) / "clean.txt"
            clean.write_text("safe")
            blocked = [
                f'gh pr merge 5 --squash --subject "{value}" --body safe',
                f'gh pr merge 5 --squash --subject safe --body "{value}"',
                f"gh pr merge 5 --squash --subject safe --body-file {path}",
                f"gh pr merge 5 --squash -t safe -F {path}",
                f'gh pr merge 5 --squash --subject "{value}" --body-file {clean}',
                f'gh pr merge 5 --squash --body "{value}" --subject --help',
                f'gh pr close 5 -dc "{value}"', f'gh pr close 5 -dc"{value}"',
                # 値と展開が両方あれば、同じ gh の中でも、値で止める。
                f'gh issue close 5 --comment "$NOTE {value}"',
                f'gh pr merge 5 --squash --subject "$NOTE" --body-file {path}',
                # 先の gh が ask になる形でも、後ろの gh の値で止める。
                f'gh pr close 5 --comment "$NOTE" ; gh issue comment 6 --body "{value}"',
                f'gh pr close 5 --comment "$NOTE" ; gh issue close 6 --comment "{value}"',
            ]
            # 値は、語のどこに在っても、どの種類でも止める。
            values = (value, mailbox("person"), "token" + ": " + "x" * 12)
            for head in ("issue close", "issue reopen", "pr close", "pr reopen"):
                blocked += [f'gh {head} 5 {option}"{text}"' for text in values
                            for option in ("--comment ", "--comment=", "-c ", "-c")]
            blocked += [f'gh pr merge 5 --squash --subject{sign}"{text}" --body{sign}safe'
                        for text in values for sign in (" ", "=")]
            for command in blocked:
                with self.subTest(command=command):
                    result = self._hook(command)
                    self.assertIn('"permissionDecision": "deny"', result.stdout)
                    self.assertIn("Publication scan blocked GitHub text", result.stdout)
                    for text in values:
                        self.assertNotIn(text, result.stdout + result.stderr)
            # 値が無ければ通す。文を渡さない呼び出しと、後ろに別の command が続く形も通す。
            for command in ("gh pr merge 5 --squash --subject safe --body safe",
                            "gh pr merge 5", "gh pr merge 5 --auto --squash",
                            "gh issue close 5", "gh issue close 5 --reason completed -c safe",
                            "gh issue reopen 5", "gh pr close 5 --delete-branch", "gh pr reopen 5",
                            "gh pr close 5; ls", "gh pr close 5 2>&1"):
                with self.subTest(command=command):
                    result = self._hook(command)
                    self.assertEqual(result.returncode, 0)
                    self.assertEqual(result.stdout, "")
                    self.assertIn("NOT checked", result.stderr)
        # 読めない本文の file は、走査せずに通さない。
        for source in ("/missing/body.txt", "-"):
            with self.subTest(source=source):
                result = self._hook(f"gh pr merge 5 --squash --subject safe --body-file {source}")
                self.assertIn("Publication scan could not inspect GitHub text", result.stdout)
        # 展開されうる字は、書き直させるか、人に聞く。理由の文に、引数の中身を写さない。
        for decision, reason, commands in (
            ("deny", "展開をやめて字のまま書く",
             ("gh issue close 5 --comment '$WORD'", "gh issue close 5 --comment '`WORD'",
              'gh pr merge 5 --squash --subject "$WORD" --body safe',
              'gh pr merge 5 --squash --subject "`WORD`" --body safe',
              "gh pr merge 5 --squash --subject safe --body safe $WORD",
              'gh issue close 5 --comment "`cat WORD`"', 'gh pr close 5 "${WORD[@]}"',
              "gh pr reopen 5 --comment 'uses $WORD'",
              "gh pr reopen 5 --comment '{WORD' ; gh pr close 6 --comment \"$WORD\"")),
            ("ask", "展開された後の字は検査していない",
             (*(f"gh issue close 5 --comment '{mark}WORD'" for mark in "{~*?["),
              "gh pr merge 5 --squash --subject '`WORD` $5' --body safe",
              "gh issue reopen 5 {WORD,safe}", 'gh gist create "$WORD"', 'gh release create v1 --notes "$WORD"')),
        ):
            for command in commands:
                with self.subTest(command=command):
                    result = self._hook(command)
                    self.assertIn(f'"permissionDecision": "{decision}"', result.stdout)
                    self.assertIn(reason, json.loads(result.stdout)["hookSpecificOutput"]["permissionDecisionReason"])
                    self.assertNotIn("WORD", result.stdout + result.stderr)
        # 直に書いた文の `$` は、後ろの字と引用によらず止め、file で渡させる。`query` だけは見ない。
        for text in ("$WORD", '"$1"', '"$@"', '"$*"', '"$#"', "$'\\x41'", '"$日本"', "'$'", "'5 $ です'"):
            for command in (f"gh issue comment 5 --body {text}", f"gh pr create --title {text} --body safe",
                            f"gh api sample -f body={text}"):
                with self.subTest(command=command):
                    output = json.loads(self._hook(command).stdout)["hookSpecificOutput"]
                    self.assertEqual(output["permissionDecision"], "deny")
                    way = "`-F body=@<絶対 path>` で" if command.startswith("gh api") else "`--body-file` に"
                    self.assertIn(f"本文は {way}", output["permissionDecisionReason"])
        self.assertNotIn("展開の後の字", self._hook("gh api graphql -f query='query($n: Int!) { x }'").stdout)
        for command in ("gh pr merge --help", "gh issue close 5 --help"):
            with self.subTest(command=command):
                result = self._hook(command)
                self.assertEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")
                self.assertNotIn("Publication scan", result.stderr)
        # 本文を走査する command の判定は変わらない。
        for command, decision in (('gh issue comment 5 --body "$WORD"', "deny"),
                                  ("gh issue comment 5", "deny"), ('gh pr comment 5 --body "safe?"', None),
                                  ("gh issue edit 5 --add-label safe", None)):
            with self.subTest(command=command):
                result = self._hook(command)
                self.assertEqual(result.returncode, 0)
                if decision is None:
                    self.assertEqual(result.stdout, "")
                else:
                    self.assertIn(f'"permissionDecision": "{decision}"', result.stdout)

    def test_claude_hook_scans_the_arguments_of_every_call(self):
        """どの gh の呼び出しでも、引数の語に値があれば止め、無ければ通す。"""
        for text in (private_address(), mailbox("person"), "token" + ": " + "x" * 12):
            for command in (f'gh sample run "{text}"', f'gh sample run --option "{text}"',
                            f'gh sample run --option="{text}"', f'gh sample "{text}"',
                            f'gh issue comment 5 --body safe --option "{text}"',
                            f'gh issue edit 5 --option "{text}"', f'gh pr review 5 --approve --option "{text}"',
                            f'gh pr merge 5 --option "{text}"', f'gh api sample --option "{text}"'):
                with self.subTest(command=command):
                    result = self._hook(command)
                    self.assertIn('"permissionDecision": "deny"', result.stdout)
                    self.assertIn("Publication scan blocked GitHub text", result.stdout)
                    self.assertNotIn(text, result.stdout + result.stderr)
        # 値が無ければ、展開される字や読めない file を理由に止めない。
        for command in ("gh sample run", 'gh sample list --search "$WORD"', "gh sample run --file /missing/file",
                        "gh sample run -", "gh sample --help", "gh api sample", "gh"):
            with self.subTest(command=command):
                result = self._hook(command)
                self.assertEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")

    def test_claude_hook_asks_about_the_same_spellings_in_other_posts(self):
        """文を送るほかの command と api も、確かめられない書き方は人に聞く。値が見つかれば止める。"""
        value = private_address()
        with tempfile.TemporaryDirectory() as directory:
            clean, flagged = Path(directory) / "clean.txt", Path(directory) / "body.txt"
            clean.write_text("safe")
            flagged.write_text(value)
            relative = os.path.relpath(clean)
            flagged_relative = os.path.relpath(flagged)
            named = Path(directory) / "a=b.txt"
            named.write_text("safe")
            cases = {
                "ask": ("gh pr create -dt safe --body safe", "gh pr create -d --title t -bsafe",
                        "gh api sample -XGET",
                        f"cd . && gh issue comment 5 --body-file {relative}",
                        f"cd . && gh pr create --title t --body-file={relative}",
                        f"c''d . && gh issue comment 5 --body-file {relative}",
                        f"(pushd . ; gh issue edit 5 -F {relative} )",
                        f"cd . && gh api sample --input {relative}",
                        f"cd . && gh api sample --input={relative}",
                        f"cd . && gh api sample --input {os.path.relpath(named)}",
                        f"cd . && gh api sample --input={os.path.relpath(named)}",
                        f"cd . && gh api sample -F body=@{relative}",
                        f"cd . && gh api sample --field=body=@{relative}",
                        "gh pr revert 5 -F " + str(clean), f"gh pr revert 5 --body-file={clean}",
                        "gh release create v1", "gh release new v1 --notes safe",
                        f"gh release create v1 --notes-file {clean}",
                        "gh release edit v1 --draft=false", f"gh release edit v1 -F {clean}"),
                "deny": (f'gh pr create -dt "{value}" --body safe',
                         f'gh pr create --title t --body safe -db"{value}"',
                         f"cd . && gh issue comment 5 --body-file {flagged_relative}",
                         f'gh pr revert 5 --body "{value}"', f"gh pr revert 5 --body-file {flagged}",
                         f'gh release create v1 --notes "{value}"',
                         f"gh release create v1 --notes-file {flagged}",
                         f"gh release new v1 -F {flagged}",
                         f"gh release create v1 --notes-file {directory}/missing.txt",
                         "gh release create v1 --notes-file -",
                         f'gh release edit v1 --notes "{value}"',
                         f"gh release edit v1 --notes-file={flagged}",
                         f"gh issue comment 5 --body-file {directory}",
                         "gh issue comment 5 --body-file /dev/stdin", "gh api sample --input /dev/stdin",
                         "gh api sample -F body=@/dev/stdin"),
                None: ("gh pr create -d -t safe -b safe", "gh issue comment 5 --body '- done'",
                       f"gh issue comment 5 --body-file {relative}",
                       f"cd . && gh issue comment 5 --body-file {clean}",
                       f"cd . && gh api sample --input {clean} -F name=safe",
                       f"cd . && gh api sample --input {named}",
                       "cd . && gh issue comment 5 --body safe",
                       "gh pr revert 5", "gh pr revert 5 --title safe --body safe",
                       "gh release create --help", "gh release edit --help", "gh release list", "gh release view v1"),
            }
            for decision, commands in cases.items():
                for command in commands:
                    with self.subTest(decision=decision, command=command.replace(value, "VALUE")):
                        result = self._hook(command)
                        self.assertEqual(result.returncode, 0)
                        self.assertNotIn(value, result.stdout + result.stderr)
                        if decision is None:
                            self.assertEqual(result.stdout, "")
                        else:
                            self.assertIn(f'"permissionDecision": "{decision}"', result.stdout)

    def test_claude_hook_scans_the_whole_command_when_a_file_is_posted(self):
        """本文を file で渡す投稿は、command の字の全体も走査する。値が無ければ、値の理由では止めない。"""
        value = private_address()
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.txt"
            body.write_text("safe")
            named = Path(directory) / "a=b.txt"
            named.write_text("safe")
            posts = (f"gh issue comment 5 --body-file {body}", f"gh pr edit 5 --body-file={body}",
                     f"gh pr create --title t -F {body}", f"gh api sample --input {body}",
                     f"gh api sample -F body=@{body}", f"gh api sample --field=body=@{body}",
                     f"gh api sample --input {named}", f"gh api sample --input={named}")
            for post in posts:
                for text, denied in ((value, True), ("safe", False)):
                    with self.subTest(post=post, denied=denied):
                        result = self._hook(f"cat > {body} <<'EOF'\n{text}\nEOF\n{post}")
                        self.assertEqual(result.returncode, 0)
                        self.assertNotIn(value, result.stdout + result.stderr)
                        reason = json.loads(result.stdout)["hookSpecificOutput"]["permissionDecisionReason"] \
                            if result.stdout else ""
                        if denied:
                            self.assertIn('"permissionDecision": "deny"', result.stdout)
                        # `named` の投稿は、書いた file と別の file を送る。
                        self.assertEqual("detected value" in reason, denied)
                        self.assertEqual(SPLIT in reason, not denied and str(named) not in post)
            # file を渡さない呼び出しでも、gh の字があれば command の字の全体を走査する。
            for command in (f'echo "{value}" ; gh issue comment 5 --body safe',
                            f'echo "{value}" ; gh issue view 5'):
                with self.subTest(command=command.replace(value, "VALUE")):
                    self._assert_hidden_denial(command, value)

    def _assert_hidden_denial(self, command, value):
        result = self._hook(command)
        self.assertEqual(result.returncode, 0)
        self.assertNotIn(value, result.stdout + result.stderr)
        output = json.loads(result.stdout)["hookSpecificOutput"]
        self.assertEqual(output["permissionDecision"], "deny")
        self.assertIn("detected value", output["permissionDecisionReason"])

    def test_claude_hook_scans_the_whole_command_wherever_gh_appears(self):
        """gh の位置と操作によらず、gh の字があれば command の字の全体を走査する。確認の画面は増やさない。"""
        post = "gh issue comment 5 --body"
        for value in (private_address(), "ghp_" + "x" * 24, "token" + ": " + "x1" * 6):
            for command in (f"timeout 9 {post} '{value}'", f"env -i {post} '{value}'", f"echo 5 | xargs -n1 {post} '{value}'",
                            f"id=\"$(gh api sample -f 'body={value}')\"", f"x=`{post} '{value}'`", f"bash -c \"{post} '{value}'\"",
                            f"timeout 9 {post} \"$(cat <<'EOF'\nsafe\n{value}\nEOF\n)\"",
                            f"timeout 9 gh issue comment 5 --body-file - <<'EOF'\n{value}\nEOF",
                            f"B='{value}'; timeout 9 {post} \"$B\"", f"/usr/bin/gh issue view 5; echo '{value}'"):
                with self.subTest(command=command.replace(value, "VALUE")):
                    self._assert_hidden_denial(command, value)
        address = private_address()
        for command in (f"timeout 9 {post} safe", "timeout 9 gh pr view 5 --json title", f"echo {address}", f"ls gh-pages; echo {address}",
                        f"cat a.gh; echo {address}", f"cat > note.txt <<'EOF'\n{post} {address}\nEOF"):
            with self.subTest(command=command.replace(address, "VALUE")):
                result = self._hook(command)
                self.assertEqual((result.returncode, result.stdout), (0, ""))

    def test_claude_hook_scans_a_heredoc_given_to_a_shell(self):
        """shell が読む heredoc は、本文も走査する。file へ書くだけの本文と、値の無い本文は通す。"""
        value = private_address()
        body = "<<'EOF'\ngh issue comment 5 --body {}\nEOF"
        for head in ("bash {}", "sh -s {}", "/bin/bash {}", "ssh host 'bash -s' {}", "timeout 9 bash {}"):
            with self.subTest(head=head):
                self._assert_hidden_denial(head.format(body.format(value)), value)
        self._assert_hidden_denial(body.format(value).replace("<<'EOF'", "cat <<'EOF' | bash", 1), value)
        self._assert_hidden_denial(f"timeout 9 g\\\nh issue comment 5 --body '{value}'\nbash <<'EOF'\necho\nEOF", value)
        for text in ("cat > /tmp/a.sh {}\nbash /tmp/a.sh", "cat {} |\nbash", "{{ cat {}\n}} | bash"):
            with self.subTest(text=text):
                self._assert_hidden_denial(text.format(body.format(value)), value)
        for command in ("python3 - " + body.format(value) + "\nbash a.sh", "bash " + body.format("safe"), "cat > note.txt " + body.format(value), "cat > a.sh " + body.format(value),
                        f"bash <<'EOF'\necho {value}\nEOF"):
            with self.subTest(command=command.replace(value, "VALUE")):
                result = self._hook(command)
                self.assertEqual((result.returncode, result.stdout), (0, ""))

    def test_claude_hook_gives_the_advice_for_the_value_that_was_found(self):
        """`token` の値で止めたときだけ、`token` 用の直し方を書く。"""
        address, token = private_address(), "x1" * 6
        for value, body, expected in ((address, address, False), (token, f"see token: {token}", True),
                                      (token, f"token:\n{token}", True)):
            with self.subTest(body=body.replace(value, "VALUE")):
                command = f"gh issue create --title safe --body '{body}'"
                self._assert_hidden_denial(command, value)
                reason = json.loads(self._hook(command).stdout)["hookSpecificOutput"]["permissionDecisionReason"]
                self.assertEqual("`token` の後ろの値を消す" in reason, expected)

    def test_claude_hook_scans_decoded_text(self):
        """escape を戻した文と、行の途中の `token` の値も走査する。値が無ければ通す。"""
        token = "token" + ": " + "x" * 12
        address = private_address()
        emoji = chr(0x1F600)
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.txt"
            body.write_text("safe")
            payload = Path(directory) / "payload.json"
            post = f"gh issue comment 5 --body-file {body}"
            for text, denied in ((token, True), (f"done {emoji} tokens", False)):
                for command in (f'echo "{text}" > {body} ; {post}', f"echo {text} > {body} && {post}",
                                f"printf 'safe\\n{text}\\n' > {body}\n{post}",
                                f"cat > {body} <<'EOF'\nsafe {text}\nEOF\n{post}"):
                    with self.subTest(command=command.replace(token, "VALUE")):
                        result = self._hook(command)
                        self.assertEqual(result.returncode, 0)
                        self.assertNotIn(token, result.stdout + result.stderr)
                        reason = json.loads(result.stdout)["hookSpecificOutput"]["permissionDecisionReason"]
                        if denied:
                            self.assertIn('"permissionDecision": "deny"', result.stdout)
                        self.assertEqual("detected value" in reason, denied)
                        self.assertEqual(SPLIT in reason, not denied)
            escaped = "".join(f"\\u{ord(char):04x}" for char in address)
            query = 'mutation { sample(body: "safe\\n%s") }'
            cases = ((json.dumps({"body": token}), True), (json.dumps({"body": "safe\n" + token}), True),
                     (json.dumps({"items": [{"body": "safe\r\n" + token}]}), True),
                     ('{"body": "' + escaped + '"}', True), (json.dumps({"query": query % token}), True),
                     (json.dumps({"body": f"safe\n{emoji} tokens \\d"}), False),
                     (json.dumps({"query": query % "safe"}), False), ("safe", False))
            for text, denied in cases:
                payload.write_text(text)
                for command in (f"gh api sample --input {payload}", f"gh api sample --input={payload}"):
                    with self.subTest(text=text.replace(token, "VALUE"), command=command):
                        result = self._hook(command)
                        self.assertEqual(result.returncode, 0)
                        self.assertEqual('"permissionDecision": "deny"' in result.stdout, denied)
                        if not denied:
                            self.assertEqual(result.stdout, "")
            for text, denied in ((query % token, True), (query % "safe", False)):
                payload.write_text(text)
                for command in (f"gh api graphql -f query='{text}'", f"gh api graphql -F query=@{payload}"):
                    with self.subTest(command=command.replace(token, "VALUE")):
                        result = self._hook(command)
                        self.assertEqual(result.returncode, 0)
                        self.assertEqual('"permissionDecision": "deny"' in result.stdout, denied)

    def test_claude_hook_denies_a_post_whose_file_is_named_before_it(self):
        """投稿に使う file の名前が、最後の投稿より前に投稿のほかでも出れば止める。"""
        with tempfile.TemporaryDirectory() as directory:
            body, other, quoted = (Path(directory) / name for name in ("body.txt", "other.txt", "a\\b.txt"))
            for path in (body, other, quoted):
                path.write_text("safe")
            post = f"gh issue comment 5 --body-file {body}"
            denied = (f"cat {other} > {body} ; {post}", f"cat {other} >{body} && {post}",
                      f"cp {other} {body} && {post}", f"cat > {body} <<'EOF'\nsafe\nEOF\n{post}",
                      f"python3 edit.py {body} && {post}", f"python3 edit.py --input {body} ; {post}",
                      f"{post} ; cp {other} {body} ; {post}", f'cp {other} "{directory}"/body.txt ; {post}',
                      f"wc -m {body} ; {post}",
                      # path の書き方が違っても、file の名前で見る。
                      f"cd {directory} ; cp other.txt body.txt ; {post}", f"cp {other} {directory}//body.txt ; {post}",
                      f"D={directory} ; cp {other} $D/body.txt ; {post}", f"sort {other} -o{body} ; {post}",
                      f"cat {directory}/sub/body.txt ; {post}",
                      f"cp {other} '{quoted}' ; gh issue comment 5 --body-file \"{quoted}\"",
                      # 後ろの区切りが前の語に付いても、投稿を2回と数えない。
                      f"python3 edit.py --input {body} ; {post} --repo o/r; echo done",
                      *(f"cp {other} {body} ; {last}" for last in (
                          f"gh api sample -F body=@{body}", f"gh api sample --field=body=@{body}",
                          f"gh api sample --input {body}", f"gh api sample --input={body}",
                          f"gh pr edit 5 --body-file={body}", f"gh pr create --title t -F {body}",
                          f"gh pr merge 5 --squash --body-file {body}", f'gh issue comment 5 --body-file "{body}"',
                          f"gh release create v1 --notes-file {body}")))
            passed = (post, f"{post} && cat {body}", f"{post} ; {post}", f"cat {other} ; {post}",
                      f"cat {body}.bak ; {post}", f"cat {directory}/my-body.txt ; {post}",
                      f"gh issue view 5 ; {post}", f"cat {body} ; gh issue view 5", f"{post} --repo o/r; echo done",
                      f"gh api sample -F a=@{body} -F b=@{other}", f"gh api sample -F a=@{body} -F b=@{body}",
                      f"for n in 5 6; do gh issue comment 5 --body-file {body} ; done")
            for commands, expected in ((denied, True), (passed, False)):
                for command in commands:
                    with self.subTest(command=command, expected=expected):
                        result = self._hook(command)
                        self.assertEqual(result.returncode, 0)
                        if expected:
                            output = json.loads(result.stdout)["hookSpecificOutput"]
                            self.assertEqual(output["permissionDecision"], "deny")
                            self.assertIn(SPLIT, output["permissionDecisionReason"])
                            self.assertNotIn(directory, result.stdout)
                        else:
                            self.assertEqual(result.stdout, "")

    def test_claude_hook_denies_a_post_cut_inside_a_substitution(self):
        """投稿の引数に、閉じる前に切れた置換があれば止める。囲んだ置換と、投稿でない command は変えない。"""
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.txt"
            body.write_text("safe")
            denied = (f"gh api repos/o/r/issues/$(echo 5 | head -1)/comments -F body=@{body}",
                      f"gh api repos/o/r/issues/$(echo 5 ; echo)/comments --input {body}",
                      f"gh pr edit 5 --add-label $(echo a | head -1) --body-file {body}",
                      f"gh issue edit 5 --add-label $(echo a && echo) --body-file {body}",
                      f"gh issue edit 5 --add-label $((1 | 2)) --body-file {body}",
                      f"gh pr edit 5 --add-label <(echo a | head -1) --body-file {body}",
                      f"gh pr edit 5 --add-label \"$(echo \"a | b\")\" --body-file {body}")
            passed = (f"gh pr edit 5 --add-label \"$(echo a | head -1)\" --body-file {body}",
                      f"gh pr edit 5 --add-label bug --body-file {body}",
                      "gh pr view $(echo 5 | head -1) --json title",
                      "gh api repos/o/r/issues/5 --jq '.labels | map(select(.name | test(\"a\"))) | length'")
            for commands, expected in ((denied, True), (passed, False)):
                for command in commands:
                    with self.subTest(command=command, expected=expected):
                        result = self._hook(command)
                        self.assertEqual(result.returncode, 0)
                        if expected:
                            output = json.loads(result.stdout)["hookSpecificOutput"]
                            self.assertEqual(output["permissionDecision"], "deny")
                            self.assertIn("置換の途中で切れて", output["permissionDecisionReason"])
                            self.assertNotIn(directory, result.stdout)
                        else:
                            self.assertEqual(result.stdout, "")

    def _decision(self, command):
        result = self._hook(command)
        self.assertEqual(result.returncode, 0)
        return "deny" if '"permissionDecision": "deny"' in result.stdout else result.stdout

    def test_claude_hook_blocks_api_text_whatever_the_value_looks_like(self):
        """`token` の語があれば、値の字の種類と置き場によらず止める。"""
        name = "token"
        query = "query($" + name + ": String!) { f(x: $" + name + ") { id } }"
        prose = "設定の " + name + ": 認証に使う文字列を書く"
        with tempfile.TemporaryDirectory() as directory:
            payload = Path(directory) / "payload.json"
            for value in ("abcdefghijkl", "123456789012", "aB3!xY9#kQ2&mN", "abcd efgh ijkl"):
                for data in ({"query": query, "variables": {name: value}}, {"query": query, name: value},
                             {"body": f"{value}（{prose}）"}, {"body": f"{prose}\n\n次の行\n{value}"}):
                    payload.write_text(json.dumps(data, ensure_ascii=False))
                    with self.subTest(data=data):
                        self.assertEqual(self._decision(f"gh api sample --input {payload}"), "deny")

    def test_claude_hook_reads_names_in_a_line(self):
        """行の途中の `token` の語の後ろが、値らしい字なら止め、普通の文なら通す。"""
        name = "token"
        value = "x1" * 6
        texts = [(f"safe, {name}: {value}", True), (f"この{name}: {value}", True), (f"safe {name}={value}", True)]
        texts += [(f"safe {name}: {left}{value}{right}", True) for left, right in (
            ("`", "`"), ("**", "**"), ('"', '"'), ("(", ")"), ('["', '"]'), ("<", ">"), ("「", "」"))]
        texts += [(f"safe {name}: {word}", False) for word in (
            "required for login", "placeholder", "認証に使う文字列", "2026-12-24 まで", "$0.000015",
            "https://example.com/issues/963", "x1x1")]
        texts += [(f"https://example.com/?{name}=&page=12", False), (f"max_{name}: 4096", False),
                  (f"max_{name}: required for login", False)]
        texts += [(f"safe {left}{name}: {value}", True) for left in ("GITHUB_", "api-", "x_y-")]
        with tempfile.TemporaryDirectory() as directory:
            body = Path(directory) / "body.txt"
            for text, denied in texts:
                body.write_text(text)
                inline = (f"gh issue comment 5 --body '{text}'", f"gh api sample -f body='{text}'",
                          f"gh pr create --title '{text}' --body safe")
                for command in (*inline, f"gh issue comment 5 --body-file {body}",
                                f"gh api sample -F body=@{body}", f"gh issue list --search '{text}'"):
                    # 直に書いた文の `$` は、値かによらず止める。
                    stopped = denied or ("$" in text and command in inline)
                    with self.subTest(command=command, text=text):
                        self.assertEqual(self._decision(command), "deny" if stopped else "")
            body.write_text(f"safe {name}: {value}")
            reason = self._hook(f"gh issue comment 5 --body-file {body}").stdout
            self.assertIn("言い換える", json.loads(reason)["hookSpecificOutput"]["permissionDecisionReason"])

    def test_claude_hook_asks_about_content_it_does_not_read(self):
        """中身を読まない file と引数に無い題名は人に聞く。値が見つかった物は止める。"""
        value = private_address()
        tick = chr(96)
        cases = {
            "ask": ("gh gist create sample.txt", "gh release create v1 -d /" + "home/someone/a.zip", "gh gist new sample.txt", "gh gist create -",
                    "gh gist edit 5 sample.txt", "gh gist edit 5 --add sample.txt",
                    "gh release upload v1 sample.txt",
                    "gh issue create --title t --body safe --attach sample.png",
                    "gh issue comment 5 --body safe --attach=sample.png",
                    "gh pr create --body safe", "gh pr create --fill --body safe", "gh pr new -f -b safe",
                    f'gh api sample -f body="{tick}date{tick}"'),
            "deny": (f'gh issue comment 5 --body "{tick}date{tick}"', f"gh issue comment 5 --body {tick}date{tick}",
                     f'gh pr create --title "{tick}date{tick}" --body safe',
                     f'gh issue edit 5 --title "it\'s {tick}date{tick}"',
                     f'gh gist create sample.txt --desc "{value}"', f'gh release upload v1 "sample.txt#{value}"',
                     f'gh issue create --title t --body safe --attach "sample.png#{value}"',
                     f'gh pr create --fill --body "{value}"',
                     f'gh issue comment 5 --body "{tick}date{tick} {value}"'),
            None: ("gh gist list", "gh gist view 5", "gh gist create --help", "gh release upload --help",
                   "gh pr create --title t --body safe", "gh pr create --help",
                   f"gh issue comment 5 --body 'use {tick}date{tick}'",
                   f'gh issue comment 5 --body "use \\{tick}date\\{tick}"',
                   f"echo {tick}date{tick} ; gh issue comment 5 --body safe",
                   f"cat <<'EOF'\n{tick}date{tick}\nEOF\ngh issue comment 5 --body 'use {tick}date{tick}'"),
        }
        for decision, commands in cases.items():
            for command in commands:
                with self.subTest(decision=decision, command=command.replace(value, "VALUE")):
                    result = self._hook(command)
                    self.assertEqual(result.returncode, 0)
                    self.assertNotIn(value, result.stdout + result.stderr)
                    if decision is None:
                        self.assertEqual(result.stdout, "")
                    else:
                        self.assertIn(f'"permissionDecision": "{decision}"', result.stdout)


if __name__ == "__main__":
    unittest.main()
