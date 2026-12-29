#!/usr/bin/env python3
"""Read one EPUB at a time in memory. Write only private aggregate evidence.

A structurally readable spine is never a training authorization. This tool
does not open a learner, and never emits book passages, titles or file paths.
"""
from collections import Counter
from hashlib import sha256
from io import BytesIO
import json
import posixpath
import subprocess
import sys
from urllib.parse import unquote, urlsplit
import xml.etree.ElementTree as ET
import zipfile

class Hold(Exception):
    pass

def xml(archive, path):
    entry = archive.getinfo(path)
    if entry.file_size > 16 * 1024 * 1024 or entry.flag_bits & 1:
        raise Hold("oversize_or_protected_entry")
    data = archive.read(entry)
    if b"<!ENTITY" in data.upper() or b"\0" in data:
        raise Hold("unsupported_xml")
    return ET.fromstring(data)

def inspect(data, auditor):
    with zipfile.ZipFile(BytesIO(data)) as z:
        names = set(z.namelist())
        if len(names) != len(z.infolist()):
            raise Hold("duplicate_path")
        if "META-INF/encryption.xml" in names:
            raise Hold("encryption_or_font_obfuscation")
        containers = xml(z, "META-INF/container.xml").findall(".//{*}rootfile")
        if len(containers) != 1:
            raise Hold("alternate_or_missing_package")
        package = containers[0].attrib["full-path"]
        opf = xml(z, package)
        meta = opf.find("{*}metadata")
        if meta is None or not (meta.findtext("{*}title") or "").strip():
            raise Hold("missing_internal_title")
        manifest = {}
        for item in opf.findall("{*}manifest/{*}item"):
            ident = item.attrib["id"]
            if ident in manifest:
                raise Hold("duplicate_id")
            manifest[ident] = item.attrib
        spine = opf.findall("{*}spine/{*}itemref")
        if not spine:
            raise Hold("missing_reading_order")
        seen, paragraphs = set(), []
        digest = sha256()
        uncertain = Counter()
        for ref in spine:
            entry = manifest[ref.attrib["idref"]]
            target = urlsplit(entry["href"])
            path = posixpath.normpath(posixpath.join(posixpath.dirname(package), unquote(target.path)))
            if target.scheme or target.netloc or path.startswith(("../", "/")) or path in seen:
                raise Hold("external_or_repeated_spine_item")
            seen.add(path)
            if entry["media-type"] != "application/xhtml+xml":
                raise Hold("unsupported_spine_type")
            root = xml(z, path)
            body = root.find("{*}body")
            if body is None:
                raise Hold("no_body")
            if ref.get("linear") == "no":
                uncertain["nonlinear"] += 1
            for node in body.iter():
                if node.tag.rsplit("}",1)[-1] in {"script","audio","video","svg","math","img","image"}:
                    uncertain["nonprose_elements"] += 1
            for p in body.iterfind(".//{*}p"):
                # Joining inline runs must not insert spaces into an emphasized
                # word. Hold paragraphs whose inline elements might hide text.
                if any(n.tag.rsplit("}",1)[-1] not in {"p","span","em","strong","i","b","small","u","sup","sub","a"} for n in p.iter()):
                    uncertain["complex_paragraph"] += 1
                    continue
                text = " ".join("".join(p.itertext()).split())
                if text:
                    if "\ufffd" in text or "\u00ad" in text:
                        uncertain["encoding_or_hyphen"] += 1
                        continue
                    paragraphs.append(text)
                    digest.update(text.casefold().encode()+b"\n")
        if not paragraphs:
            raise Hold("no_prose_paragraphs")
        result = subprocess.run([auditor], input="\n\n".join(paragraphs), text=True,
                                stdout=subprocess.PIPE, check=True)
        report = json.loads(result.stdout)
        if report["paragraphs"] != len(paragraphs):
            raise Hold("paragraph_count_changed")
        return dict(spine=len(seen), prose_hash=digest.hexdigest(), review_flags=uncertain,
                    screen=report, status="screened_only")

def audit(stream, auditor):
    n = 0
    while True:
        line = stream.readline()
        if not line:
            raise ValueError("incomplete library transfer")
        header = json.loads(line)
        if "end" in header:
            if header["end"] != n:
                raise ValueError("inventory count mismatch")
            print(json.dumps({"received":n}),flush=True)
            return
        n += 1
        if "held" in header:
            print(json.dumps(header),flush=True)
            continue
        data = stream.read(header["size"])
        if len(data) != header["size"]:
            raise ValueError("incomplete ebook transfer")
        row = dict(ordinal=n, file_hash=sha256(data).hexdigest())
        try:
            row.update(inspect(data, auditor))
        except Hold as e:
            row["held"] = str(e)
        except (ET.ParseError, KeyError, zipfile.BadZipFile, UnicodeError, ValueError, RuntimeError) as e:
            row["held"] = type(e).__name__
        del data
        print(json.dumps(row),flush=True)

if __name__ == "__main__":
    audit(sys.stdin.buffer,sys.argv[1])
