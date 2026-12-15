#!/usr/bin/env python3
"""Inventaris paritas WinBox dari descriptor .jg nyata (clean-room, read-only).

Parser literal mirip-JavaScript: tokenizer (regex) + recursive descent.
TIDAK memakai eval/exec. Toleran terhadap: string kutip tunggal/ganda +
escape, key tanpa kutip (termasuk key numerik), trailing comma, angka
int/float/hex/negatif/eksponen, true/false/null/undefined, identifier
telanjang sebagai nilai (diperlakukan string), komentar // dan /* */,
BOM, dan titik-koma penutup. Key duplikat: nilai terakhir menang
(semantik JS), jumlahnya dicatat per file.

Definisi hitungan (transparan, sama di MD & JSON):
- menu   : elemen dict tingkat atas array .jg (name/group/c[]; group boleh
           tidak ada -> "(top-level, tanpa group)").
- form   : elemen dict langsung di c[] sebuah menu (title/name, type, path,
           request bila ada).
- field  : node turunan form (semua kontainer: c/panes/request/views/
           status/model/graphs) yang punya 'id' DAN 'type' string.
           [TEROBSERVASI] pemisahannya bersih di data nyata: semua node
           ber-id+type adalah field UI, sedangkan semua node ber-id tanpa
           type adalah referensi (values.filters/params, link, bools) dan
           TIDAK dihitung field. Node struktural tanpa id (tab/separator/
           group/status/...) tercatat di c_node_count. field_count =
           kemunculan node field; field_unique_count = beda (id,type,name)
           per form (views bisa mengulang field yang sama).
- tipe node unik  : semua nilai 'type' string di seluruh pohon terparse.
- tipe field unik : 'type' dari node field (ber-id+type, turunan form).
- tipe form unik  : 'type' dari form langsung.

Keluaran: INVENTARIS-PARITAS.md + inventaris.json di folder script ini.
File .jg hanya dibaca, tidak pernah diubah.
"""
from __future__ import annotations

import json
import re
import sys
from collections import Counter, OrderedDict
from pathlib import Path

sys.setrecursionlimit(100000)

BASE = Path(__file__).resolve().parent
JG_DIR = BASE / "jg"
VERSIONS = ["7.25.2", "7.19.6", "6.49.23"]  # urutan tampil; yg ada di disk saja
NO_GROUP = "(top-level, tanpa group)"
FORM_LIKE = {"map", "item", "query", "action", "setup"}

# ---------------------------------------------------------------- tokenizer
TOKEN_RE = re.compile(
    r"""
      (?P<ws>\s+)
    | (?P<comment>//[^\n]*|/\*[\s\S]*?\*/)
    | (?P<string>'(?:\\[\s\S]|[^'\\])*'|"(?:\\[\s\S]|[^"\\])*")
    | (?P<number>-?(?:0[xX][0-9a-fA-F]+|\d+(?:\.\d+)?(?:[eE][+-]?\d+)?|\.\d+(?:[eE][+-]?\d+)?))
    | (?P<ident>[A-Za-z_$][A-Za-z0-9_$]*)
    | (?P<punct>[{}\[\]:,;])
    """,
    re.VERBOSE,
)

ESCAPES = {"n": "\n", "r": "\r", "t": "\t", "b": "\b", "f": "\f",
           "v": "\v", "0": "\0", "\\": "\\", "'": "'", '"': '"', "/": "/"}


class ParseError(Exception):
    pass


def decode_string(raw: str) -> str:
    body = raw[1:-1]
    if "\\" not in body:
        return body
    out, i = [], 0
    while i < len(body):
        ch = body[i]
        if ch != "\\" or i + 1 >= len(body):
            out.append(ch)
            i += 1
            continue
        nxt = body[i + 1]
        if nxt == "u" and i + 5 < len(body) + 1 and len(body) >= i + 6:
            try:
                out.append(chr(int(body[i + 2:i + 6], 16)))
                i += 6
                continue
            except ValueError:
                pass
        if nxt == "x" and len(body) >= i + 4:
            try:
                out.append(chr(int(body[i + 2:i + 4], 16)))
                i += 4
                continue
            except ValueError:
                pass
        out.append(ESCAPES.get(nxt, nxt))
        i += 2
    return "".join(out)


def tokenize(text: str, fname: str):
    """-> list of (kind, value, pos). kind: string/number/ident/punct."""
    if text.startswith("\ufeff"):
        text = text[1:]
    tokens, pos, n = [], 0, len(text)
    while pos < n:
        m = TOKEN_RE.match(text, pos)
        if not m:
            line = text.count("\n", 0, pos) + 1
            col = pos - (text.rfind("\n", 0, pos))
            raise ParseError(
                f"{fname}: karakter tak dikenal {text[pos]!r} di baris {line} "
                f"kolom {col} (offset {pos}), konteks: {text[max(0,pos-40):pos+40]!r}")
        pos = m.end()
        kind = m.lastgroup
        if kind in ("ws", "comment"):
            continue
        raw = m.group()
        if kind == "string":
            tokens.append(("string", decode_string(raw), m.start()))
        elif kind == "number":
            if re.fullmatch(r"-?0[xX][0-9a-fA-F]+", raw):
                val = int(raw, 16)
            elif re.search(r"[.eE]", raw):
                val = float(raw)
            else:
                val = int(raw)
            tokens.append(("number", val, m.start()))
        else:
            tokens.append((kind, raw, m.start()))
    tokens.append(("eof", None, n))
    return tokens


class Parser:
    def __init__(self, tokens, text, fname):
        self.toks, self.i = tokens, 0
        self.text, self.fname = text, fname
        self.duplicate_keys = 0

    def peek(self):
        return self.toks[self.i]

    def next(self):
        tok = self.toks[self.i]
        self.i += 1
        return tok

    def error(self, msg):
        kind, val, pos = self.peek()
        line = self.text.count("\n", 0, pos) + 1
        col = pos - (self.text.rfind("\n", 0, pos))
        raise ParseError(
            f"{self.fname}: {msg}; ketemu {kind} {val!r} di baris {line} "
            f"kolom {col} (offset {pos}), konteks: "
            f"{self.text[max(0,pos-40):pos+40]!r}")

    def expect_punct(self, ch):
        kind, val, _ = self.peek()
        if kind != "punct" or val != ch:
            self.error(f"mengharapkan {ch!r}")
        self.next()

    def parse(self):
        value = self.parse_value()
        while self.peek()[:2] == ("punct", ";"):
            self.next()
        if self.peek()[0] != "eof":
            self.error("sisa token sesudah nilai tingkat atas")
        return value

    def parse_value(self):
        kind, val, _ = self.peek()
        if kind == "punct" and val == "{":
            return self.parse_object()
        if kind == "punct" and val == "[":
            return self.parse_array()
        if kind in ("string", "number"):
            self.next()
            return val
        if kind == "ident":
            self.next()
            return {"true": True, "false": False,
                    "null": None, "undefined": None}.get(val, val)
        self.error("mengharapkan nilai")

    def parse_array(self):
        self.expect_punct("[")
        items = []
        while True:
            kind, val, _ = self.peek()
            if kind == "punct" and val == "]":
                self.next()
                return items
            items.append(self.parse_value())
            kind, val, _ = self.peek()
            if kind == "punct" and val == ",":
                self.next()  # trailing comma ditoleransi loop berikutnya
                continue
            if kind == "punct" and val == "]":
                continue
            self.error("mengharapkan ',' atau ']' di array")

    def parse_object(self):
        self.expect_punct("{")
        obj = {}
        while True:
            kind, val, _ = self.peek()
            if kind == "punct" and val == "}":
                self.next()
                return obj
            if kind in ("ident", "string"):
                key = str(val)
                self.next()
            elif kind == "number":
                key = str(int(val)) if float(val).is_integer() else str(val)
                self.next()
            else:
                self.error("mengharapkan key object")
            self.expect_punct(":")
            if key in obj:
                self.duplicate_keys += 1
            obj[key] = self.parse_value()
            kind, val, _ = self.peek()
            if kind == "punct" and val == ",":
                self.next()
                continue
            if kind == "punct" and val == "}":
                continue
            self.error("mengharapkan ',' atau '}' di object")


def parse_jg(path: Path):
    text = path.read_text(encoding="utf-8", errors="strict")
    parser = Parser(tokenize(text, path.name), text, path.name)
    return parser.parse(), parser.duplicate_keys


# ---------------------------------------------------------------- ekstraksi
def iter_all_dicts(root):
    stack = [root]
    while stack:
        node = stack.pop()
        if isinstance(node, dict):
            yield node
            stack.extend(node.values())
        elif isinstance(node, list):
            stack.extend(node)


def c_descendants(form: dict):
    """(node, depth) untuk semua dict turunan form lewat rantai c[] saja."""
    out = []
    stack = [(ch, 1) for ch in reversed(form.get("c") or [])
             if isinstance(ch, dict)]
    while stack:
        node, depth = stack.pop()
        out.append((node, depth))
        for ch in reversed(node.get("c") or []):
            if isinstance(ch, dict):
                stack.append((ch, depth + 1))
    return out


def form_fields(form: dict):
    """Field = turunan form ber-id+type. -> [{name,type,id,depth,via}].

    via = rantai key non-'c' dari form ke node ('c' bila murni rantai c[]),
    supaya asal field (panes/request/views/...) tetap bisa diaudit.
    """
    out = []
    stack = [(form, 0, ())]
    while stack:
        node, depth, via = stack.pop()
        if node is not form and "id" in node and isinstance(node.get("type"), str):
            out.append({"name": node.get("name"), "type": node["type"],
                        "id": node["id"], "depth": depth,
                        "via": ".".join(via) if via else "c"})
        for key in reversed(list(node.keys())):
            val = node[key]
            nvia = via if key == "c" else via + (key,)
            if isinstance(val, dict):
                stack.append((val, depth + 1, nvia))
            elif isinstance(val, list):
                for ch in reversed(val):
                    if isinstance(ch, dict):
                        stack.append((ch, depth + 1, nvia))
    return out


def extract_version(vdir: Path) -> dict:
    files, menus = [], []
    node_types, field_types, form_types = Counter(), Counter(), Counter()
    total_fields = total_named = total_c_nodes = total_fields_unique = 0
    fields_by_via = Counter()
    id_nodes_all = typed_id_nodes_all = nested_form_like = 0
    errors = []

    for path in sorted(vdir.glob("*.jg")):
        rec = {"file": path.name, "bytes": path.stat().st_size,
               "status": "ok", "error": None, "top_level_items": 0,
               "menus": 0, "duplicate_keys": 0}
        try:
            data, dup = parse_jg(path)
        except Exception as exc:  # dicatat jujur, file lain tetap jalan
            rec["status"], rec["error"] = "ERROR", str(exc)
            errors.append({"file": path.name, "error": str(exc)})
            files.append(rec)
            continue
        rec["duplicate_keys"] = dup
        if not isinstance(data, list):
            rec["status"] = "ERROR"
            rec["error"] = f"tingkat atas bukan array: {type(data).__name__}"
            errors.append({"file": path.name, "error": rec["error"]})
            files.append(rec)
            continue
        rec["top_level_items"] = len(data)

        for node in iter_all_dicts(data):
            t = node.get("type")
            if isinstance(t, str):
                node_types[t] += 1
            if "id" in node:
                id_nodes_all += 1
                if isinstance(node.get("type"), str):
                    typed_id_nodes_all += 1

        for item in data:
            if not isinstance(item, dict):
                continue
            rec["menus"] += 1
            menu = {
                "name": item.get("name") or item.get("title") or "(tanpa nama)",
                "title": item.get("title"),
                "group": item.get("group") or NO_GROUP,
                "file": path.name,
                "forms": [],
            }
            for key in ("icon", "prio", "groupIcon", "pred"):
                if key in item:
                    menu[key] = item[key]
            for form in item.get("c") or []:
                if not isinstance(form, dict):
                    continue
                ftype = form.get("type") if isinstance(form.get("type"), str) else None
                if ftype:
                    form_types[ftype] += 1
                desc = c_descendants(form)
                for node, depth in desc:
                    if depth >= 2 and node.get("type") in FORM_LIKE:
                        nested_form_like += 1
                fields = form_fields(form)
                for f in fields:
                    field_types[f["type"]] += 1
                    fields_by_via[f["via"]] += 1
                fields_unique = len({(str(f["id"]), f["type"], f["name"])
                                     for f in fields})
                named = sum(1 for f in fields if f["name"])
                frec = {
                    "title": form.get("title") or form.get("name") or "(tanpa judul)",
                    "name": form.get("name"),
                    "type": ftype,
                    "path": form.get("path"),
                    "field_count": len(fields),
                    "field_unique_count": fields_unique,
                    "named_field_count": named,
                    "c_node_count": len(desc),
                    "field_types": dict(sorted(Counter(
                        f["type"] for f in fields if f["type"]).items())),
                    "fields": fields,
                }
                if "request" in form:
                    frec["request"] = form["request"]
                menu["forms"].append(frec)
                total_fields += len(fields)
                total_fields_unique += fields_unique
                total_named += named
                total_c_nodes += len(desc)
            menus.append(menu)
        files.append(rec)

    groups = OrderedDict()
    for m in menus:
        groups.setdefault(m["group"], []).append(m)
    menu_keys = Counter((m["group"], m["name"]) for m in menus)

    return {
        "version": vdir.name,
        "files": files,
        "errors": errors,
        "summary": {
            "files": len(files),
            "files_ok": sum(1 for f in files if f["status"] == "ok"),
            "files_error": sum(1 for f in files if f["status"] != "ok"),
            "menus": len(menus),
            "groups": len(groups),
            "forms": sum(len(m["forms"]) for m in menus),
            "fields": total_fields,
            "fields_unique_per_form_sum": total_fields_unique,
            "fields_named": total_named,
            "fields_by_via": dict(sorted(fields_by_via.items())),
            "c_nodes_in_forms": total_c_nodes,
            "unique_node_types": len(node_types),
            "unique_field_types": len(field_types),
            "unique_form_types": len(form_types),
            "id_nodes_all": id_nodes_all,
            "typed_id_nodes_all": typed_id_nodes_all,
            "id_reference_nodes_no_type": id_nodes_all - typed_id_nodes_all,
            "fields_not_under_any_form": typed_id_nodes_all - total_fields,
            "nested_form_like_nodes": nested_form_like,
            "duplicate_menu_keys": {f"{g} > {n}": c for (g, n), c
                                    in sorted(menu_keys.items()) if c > 1},
        },
        "node_types": dict(sorted(node_types.items())),
        "field_types": dict(sorted(field_types.items())),
        "form_types": dict(sorted(form_types.items())),
        "groups": {g: [m["name"] for m in ms] for g, ms in groups.items()},
        "menus": menus,
    }


def compare(new: dict, old: dict) -> dict:
    def menu_keys(v):
        return {(m["group"], m["name"]) for m in v["menus"]}

    def form_keys(v):
        out = set()
        for m in v["menus"]:
            for f in m["forms"]:
                path = tuple(f["path"]) if isinstance(f["path"], list) else f["path"]
                out.add((m["name"], f["title"], f["type"], str(path)))
        return out

    def diff(a, b):
        return {"only_in_new": sorted(a - b), "only_in_old": sorted(b - a),
                "common": len(a & b)}

    mk_new, mk_old = menu_keys(new), menu_keys(old)
    fk_new, fk_old = form_keys(new), form_keys(old)
    return {
        "new_version": new["version"], "old_version": old["version"],
        "menus": {
            "only_in_new": [f"{g} > {n}" for g, n in sorted(mk_new - mk_old)],
            "only_in_old": [f"{g} > {n}" for g, n in sorted(mk_old - mk_new)],
            "common": len(mk_new & mk_old),
        },
        "forms_by_menu_title_type_path": {
            "only_in_new_count": len(fk_new - fk_old),
            "only_in_old_count": len(fk_old - fk_new),
            "common": len(fk_new & fk_old),
        },
        "node_types": diff(set(new["node_types"]), set(old["node_types"])),
        "field_types": diff(set(new["field_types"]), set(old["field_types"])),
        "form_types": diff(set(new["form_types"]), set(old["form_types"])),
        "files": diff({f["file"] for f in new["files"]},
                      {f["file"] for f in old["files"]}),
    }


# ---------------------------------------------------------------- markdown
def fmt_path(path) -> str:
    return f"path={path}" if path is not None else "path=-"


def md_escape(s) -> str:
    return str(s).replace("|", "\\|")


def render_md(data: dict) -> str:
    L = []
    L.append("# Inventaris Paritas SMI WinBox — dari descriptor .jg nyata")
    L.append("")
    L.append("[TEROBSERVASI] Dihasilkan `ekstrak_inventaris.py` (parser tokenizer + "
             "recursive descent, tanpa eval/exec) dari file .jg apa adanya di "
             "`jg/<versi>/`. File .jg hanya dibaca.")
    L.append("")
    L.append("**Definisi hitungan:** menu = elemen dict tingkat atas array .jg; "
             "form = dict langsung di `c[]` menu; field = node turunan form "
             "(kontainer c/panes/request/views/status/model/graphs) yang punya "
             "`id` DAN `type` — node ber-id tanpa type adalah referensi "
             "(values.filters/params, link, bools), tidak dihitung field; node "
             "struktural tab/separator/group/status tanpa id tercatat sebagai "
             "c-node. Jumlah field = kemunculan node field (views dapat "
             "mengulang field sama; hitungan unik per form ada di JSON). "
             "Tipe node unik = semua nilai `type` di seluruh pohon; tipe field "
             "unik = `type` node field. Group kosong ditampilkan sebagai "
             f"`{NO_GROUP}`.")
    L.append("")

    L.append("## Ringkasan per versi")
    L.append("")
    L.append("| Versi | File (ok/error) | Menu | Group | Form | Field (id+type) | "
             "Field bernama | C-node di form | Tipe node unik | Tipe field unik | "
             "Tipe form unik |")
    L.append("|---|---|---|---|---|---|---|---|---|---|---|")
    for v in data["versions"]:
        s = v["summary"]
        L.append(f"| {v['version']} | {s['files']} ({s['files_ok']}/{s['files_error']}) "
                 f"| {s['menus']} | {s['groups']} | {s['forms']} | {s['fields']} "
                 f"| {s['fields_named']} | {s['c_nodes_in_forms']} "
                 f"| {s['unique_node_types']} | {s['unique_field_types']} "
                 f"| {s['unique_form_types']} |")
    L.append("")
    for v in data["versions"]:
        s = v["summary"]
        L.append(f"- {v['version']}: node ber-id {s['id_nodes_all']} = field "
                 f"ber-id+type {s['typed_id_nodes_all']} + referensi ber-id tanpa "
                 f"type {s['id_reference_nodes_no_type']}; field di luar form "
                 f"{s['fields_not_under_any_form']}; field per kontainer "
                 f"{s['fields_by_via']}; unik per form (jumlah) "
                 f"{s['fields_unique_per_form_sum']}; node form-like bersarang di "
                 f"bawah form {s['nested_form_like_nodes']}; menu duplikat "
                 f"(group>name sama, varian pred syscap): "
                 f"{s['duplicate_menu_keys'] or 'tidak ada'}.")
    L.append("")

    L.append("## Status parse per file")
    L.append("")
    for v in data["versions"]:
        L.append(f"### {v['version']}")
        L.append("")
        L.append("| File | Byte | Status | Item tingkat atas | Menu | Key duplikat |")
        L.append("|---|---|---|---|---|---|")
        for f in v["files"]:
            status = f["status"] if not f["error"] else f"ERROR: {md_escape(f['error'])}"
            L.append(f"| {f['file']} | {f['bytes']} | {status} | "
                     f"{f['top_level_items']} | {f['menus']} | {f['duplicate_keys']} |")
        L.append("")

    for v in data["versions"]:
        L.append(f"## Tipe unik — {v['version']}")
        L.append("")
        for label, key in (("Tipe form", "form_types"),
                           ("Tipe field (ber-id)", "field_types"),
                           ("Tipe node (semua)", "node_types")):
            items = v[key]
            L.append(f"**{label} ({len(items)}):** " +
                     ", ".join(f"`{t}`×{c}" for t, c in items.items()))
            L.append("")

    for v in data["versions"]:
        L.append(f"## Checklist paritas — {v['version']} "
                 f"({v['summary']['menus']} menu, {v['summary']['forms']} form, "
                 f"{v['summary']['fields']} field)")
        L.append("")
        groups = OrderedDict()
        for m in v["menus"]:
            groups.setdefault(m["group"], []).append(m)
        for group in sorted(groups, key=lambda g: (g == NO_GROUP, g.lower())):
            L.append(f"### Group: {group}")
            L.append("")
            for m in groups[group]:
                L.append(f"#### {group} > {m['name']}  "
                         f"(`{m['file']}`, {len(m['forms'])} form)")
                L.append("")
                if not m["forms"]:
                    L.append("- [ ] (menu tanpa form langsung di c[])")
                for f in m["forms"]:
                    L.append(f"- [ ] **{md_escape(f['title'])}** "
                             f"(type={f['type']}, {fmt_path(f['path'])}, "
                             f"{f['field_count']} field, {f['c_node_count']} c-node)")
                L.append("")

    for comp in data["comparisons"]:
        L.append(f"## Perbandingan {comp['new_version']} vs {comp['old_version']}")
        L.append("")
        L.append("[TEROBSERVASI] Set file .jg antar versi tidak sama (paket yang "
                 "tersedia beda), jadi selisih menu sebagian berasal dari paket "
                 "tambahan, bukan semata evolusi RouterOS. Kunci menu = "
                 "group>name; varian menu se-nama beda pred syscap terhitung "
                 "satu kunci di perbandingan ini.")
        L.append("")
        m = comp["menus"]
        L.append(f"**Menu:** sama {m['common']}; hanya di {comp['new_version']} "
                 f"{len(m['only_in_new'])}; hanya di {comp['old_version']} "
                 f"{len(m['only_in_old'])}.")
        L.append("")
        L.append(f"Menu baru di {comp['new_version']} (vs {comp['old_version']}):")
        L.append("")
        L += [f"- {x}" for x in m["only_in_new"]] or ["- (tidak ada)"]
        L.append("")
        L.append(f"Menu hanya di {comp['old_version']} (hilang/berubah nama di "
                 f"{comp['new_version']}):")
        L.append("")
        L += [f"- {x}" for x in m["only_in_old"]] or ["- (tidak ada)"]
        L.append("")
        fc = comp["forms_by_menu_title_type_path"]
        L.append(f"**Form (kunci menu+title+type+path):** sama {fc['common']}; "
                 f"hanya di {comp['new_version']} {fc['only_in_new_count']}; "
                 f"hanya di {comp['old_version']} {fc['only_in_old_count']}.")
        L.append("")
        for label, key in (("Tipe node", "node_types"),
                           ("Tipe field", "field_types"),
                           ("Tipe form", "form_types"),
                           ("File .jg", "files")):
            d = comp[key]
            L.append(f"**{label}:** sama {d['common']}; baru di "
                     f"{comp['new_version']}: "
                     f"{', '.join('`'+x+'`' for x in d['only_in_new']) or '(tidak ada)'}; "
                     f"hanya di {comp['old_version']}: "
                     f"{', '.join('`'+x+'`' for x in d['only_in_old']) or '(tidak ada)'}.")
            L.append("")

    L.append("## Error parse")
    L.append("")
    any_err = False
    for v in data["versions"]:
        for e in v["errors"]:
            any_err = True
            L.append(f"- {v['version']}/{e['file']}: {e['error']}")
    if not any_err:
        L.append("- Tidak ada: semua file .jg berhasil di-parse.")
    L.append("")
    return "\n".join(L)


def main() -> int:
    versions = []
    for name in VERSIONS:
        vdir = JG_DIR / name
        if vdir.is_dir():
            versions.append(extract_version(vdir))
    # versi lain di disk yang belum dikenal: tetap ikut, sesudah yang dikenal
    known = {v["version"] for v in versions}
    for vdir in sorted(p for p in JG_DIR.iterdir() if p.is_dir()):
        if vdir.name not in known:
            versions.append(extract_version(vdir))

    by_name = {v["version"]: v for v in versions}
    comparisons = []
    if "7.25.2" in by_name and "6.49.23" in by_name:
        comparisons.append(compare(by_name["7.25.2"], by_name["6.49.23"]))
    if "7.25.2" in by_name and "7.19.6" in by_name:
        comparisons.append(compare(by_name["7.25.2"], by_name["7.19.6"]))
    if "7.19.6" in by_name and "6.49.23" in by_name:
        comparisons.append(compare(by_name["7.19.6"], by_name["6.49.23"]))

    data = {
        "generated_by": "ekstrak_inventaris.py",
        "label": "[TEROBSERVASI] dari file .jg di jg/<versi>/ (read-only)",
        "definitions": {
            "menu": "elemen dict tingkat atas array .jg",
            "form": "dict langsung di c[] menu",
            "field": "node turunan form (semua kontainer) ber-id+type; "
                     "ber-id tanpa type = referensi, bukan field",
            "node_types": "semua nilai type string di seluruh pohon terparse",
            "field_types": "type dari node field ber-id+type",
        },
        "versions": versions,
        "comparisons": comparisons,
    }
    (BASE / "inventaris.json").write_text(
        json.dumps(data, ensure_ascii=False, indent=1), encoding="utf-8")
    (BASE / "INVENTARIS-PARITAS.md").write_text(render_md(data), encoding="utf-8")

    for v in versions:
        s = v["summary"]
        print(f"{v['version']}: file={s['files']} ok={s['files_ok']} "
              f"error={s['files_error']} menu={s['menus']} group={s['groups']} "
              f"form={s['forms']} field={s['fields']} "
              f"field_unik={s['fields_unique_per_form_sum']} "
              f"field_bernama={s['fields_named']} c_node={s['c_nodes_in_forms']} "
              f"tipe_node={s['unique_node_types']} "
              f"tipe_field={s['unique_field_types']} "
              f"tipe_form={s['unique_form_types']} "
              f"ref_id_tanpa_type={s['id_reference_nodes_no_type']} "
              f"field_luar_form={s['fields_not_under_any_form']} "
              f"nested_form_like={s['nested_form_like_nodes']}")
        for e in v["errors"]:
            print(f"  ERROR {e['file']}: {e['error']}")
    for comp in comparisons:
        print(f"compare {comp['new_version']} vs {comp['old_version']}: "
              f"menu_baru={len(comp['menus']['only_in_new'])} "
              f"menu_hilang={len(comp['menus']['only_in_old'])} "
              f"menu_sama={comp['menus']['common']} "
              f"tipe_node_baru={comp['node_types']['only_in_new']} "
              f"tipe_field_baru={comp['field_types']['only_in_new']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
