"""Asks for approval when a file tool reaches outside the project.

The sandbox covers shell commands only. Claude Code's own scratch folder, and its notes and
transcripts for this project, don't need approval.
"""

import json
import os
import re
import sys

call = json.load(sys.stdin)
project = os.path.realpath(os.environ["CLAUDE_PROJECT_DIR"])
given = call["tool_input"]
path = given.get("file_path") or given.get("notebook_path") or given.get("path") or project
# Follows links and "..", so neither leads outside unnoticed.
path = os.path.realpath(os.path.join(call.get("cwd") or project, os.path.expanduser(path)))
notes = os.path.expanduser("~/.claude/projects/" + re.sub(r"[^A-Za-z0-9]", "-", project))
free = [project, os.path.realpath(notes), f"/private/tmp/claude-{os.getuid()}"]
# A search pattern can name another folder too.
pattern = given.get("pattern", "") if call["tool_name"] == "Glob" else ""
escapes = pattern.startswith(("/", "~")) or ".." in pattern.split("/")

if escapes or not any(path == folder or path.startswith(folder + "/") for folder in free):
    reason = f"{call['tool_name']} reaches outside the project: {pattern if escapes else path}"
    answer = {"hookEventName": "PreToolUse", "permissionDecision": "ask", "permissionDecisionReason": reason}
    print(json.dumps({"hookSpecificOutput": answer}))
