"""Diagnostic: writes variants of tests/data/fs-tasks (board.toml with parts removed) into var-<name>/ ."""
import re, shutil, sys, os

src = "tests/data/fs-tasks"
text = open(f"{src}/forms/board.toml", encoding="utf-8").read()
lines = text.split("\n")
blocks, cur = [], []
for ln in lines:
    if ln.startswith("[[") and cur:
        blocks.append(cur); cur = []
    cur.append(ln)
blocks.append(cur)

def kind(b):
    return b[0].strip()

def place_id(b):
    for l in b:
        m = re.match(r'elem = "(block:[^"]*)"', l)
        if m: return m.group(1)
    return ""

# group binds with their place
groups, g = [], None
for b in blocks:
    k = kind(b)
    if k == "[[page.place]]":
        g = [b]; groups.append(("place", place_id(b), g))
    elif k == "[[page.place.bind]]" and g is not None:
        g.append(b)
    else:
        g = None
        groups.append((k, "", [b]))

def build(drop):
    out = []
    for k, pid, bs in groups:
        if drop(k, pid): continue
        for b in bs: out += b
    return "\n".join(out)

variants = {
    "base": lambda k, p: False,
    "nomenu": lambda k, p: k.startswith("[[menu"),
    "nosidebar": lambda k, p: p == "block:board/side",
    "nomain": lambda k, p: p == "block:board/main",
    "nodetail": lambda k, p: p == "block:board/detail",
    "nopartial": lambda k, p: p in ("block:board/partial", "block:board/empty"),
    "noactions": lambda k, p: k == "[[action]]",
    "onlymain": lambda k, p: k.startswith("[[menu") or k == "[[action]]" or (k == "place" and p != "block:board/main"),
    "onlyside": lambda k, p: k.startswith("[[menu") or k == "[[action]]" or (k == "place" and p != "block:board/side"),
    "onlydetail": lambda k, p: k.startswith("[[menu") or k == "[[action]]" or (k == "place" and p != "block:board/detail"),
    "onlymenu": lambda k, p: k == "place" or k == "[[action]]",
    "nothing": lambda k, p: k.startswith("[[menu") or k == "[[action]]" or k == "place",
}
for name, drop in variants.items():
    d = f"var-{name}"
    shutil.rmtree(d, ignore_errors=True)
    shutil.copytree(src, d)
    open(f"{d}/forms/board.toml", "w", encoding="utf-8").write(build(drop))
    print(name, len(build(drop)))
