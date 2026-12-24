#!/usr/bin/env python3
"""掲載例を現行CLIで生成し、XML・参照・記載した出力を検査する。"""
from pathlib import Path
import json
import csv
from datetime import datetime
import subprocess
import xml.etree.ElementTree as ET
import zipfile
from urllib.parse import unquote, urlsplit
from catalog import CASES

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs/manuals"
SAMPLES = OUT / "samples"
CLI = ROOT / "target/debug/egword2epub-rs"
# 版の番号は core/Cargo.toml から
VERSION = next(l.split('"')[1] for l in (ROOT / "core/Cargo.toml").read_text().splitlines() if l.startswith('version'))


def validate_epub(path):
    with zipfile.ZipFile(path) as z:
        assert z.namelist()[0] == "mimetype"
        assert z.read("mimetype") == b"application/epub+zip"
        assert z.getinfo("mimetype").compress_type == zipfile.ZIP_STORED
        trees = {n: ET.fromstring(z.read(n)) for n in z.namelist()
                 if n.endswith((".xhtml", ".opf", ".xml"))}
        for name, tree in trees.items():
            ids = [e.attrib['id'] for e in tree.iter() if 'id' in e.attrib]
            assert len(ids) == len(set(ids)), (path.name, name, "duplicate id")
            for e in tree.iter():
                for attr in ['href', 'src', '{http://www.w3.org/1999/xlink}href']:
                    ref = e.get(attr)
                    if not ref:
                        continue
                    u = urlsplit(ref)
                    if u.scheme or ref.startswith('//'):
                        continue
                    target = str(Path(name).parent / unquote(u.path)) if u.path else name
                    assert target in z.namelist(), (path.name, name, ref)
                    if u.fragment and target in trees:
                        assert any(x.get('id') == unquote(u.fragment) for x in trees[target].iter()), (path.name, ref)


def convert(src, config, out):
    cp = subprocess.run([str(CLI), str(src), str(SAMPLES), str(out), '--config', str(config)],
                        capture_output=True, text=True)
    assert cp.returncode == 0, (src, cp.stderr)
    validate_epub(out)
    return cp.stderr.strip()


def main():
    ref = OUT / 'reference'
    ref.mkdir(exist_ok=True)
    reports = []
    for case in CASES:
        id = case['id']
        # cover must remain an image-only page; others receive a structural chapter.
        prefix = '' if id == 'cover' else '［＃章：検証例］\n'
        raw = prefix + case['text'] + '\n'
        src = ref / f'{id}.txt'
        src.write_text(raw, encoding='utf-8')
        conf = ref / f'{id}.toml'
        conf.write_text('writing_mode = "vertical"\n' + case['config'] + '\n[book]\ntitle = "注記の検証例"\nidentifier = "urn:uuid:f5d6faaa-e376-40f2-8cd1-0b42d73b7e18"\n', encoding='utf-8')
        epub = ref / f'{id}.epub'
        warns = convert(src, conf, epub)
        assert bool(warns) == case['warnings'], (id, warns)
        with zipfile.ZipFile(epub) as z:
            page = case['page']
            if page == 'cover.xhtml' and 'OEBPS/'+page not in z.namelist():
                page = next(n.split('/')[-1] for n in z.namelist() if n.endswith('.xhtml') and b'epub:type="cover"' in z.read(n))
                case['page'] = page
            x = z.read('OEBPS/' + page).decode()
            assert case['needle'] in x, (id, case['needle'], x)
            for n in z.namelist():
                if n.startswith('OEBPS/'):
                    dest = ROOT / 'tmp/manuals/render' / id / n[len('OEBPS/'):]
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    dest.write_bytes(z.read(n))
        # Additional spellings are converted separately without crowding the distribution.
        variant_results = []
        for i, text in enumerate(case['variants']):
            p = ROOT / 'tmp/manuals' / f'{id}-{i}.txt'
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(prefix + text + '\n', encoding='utf-8')
            vout = p.with_suffix('.epub')
            w = convert(p, conf, vout)
            assert not w, (id, i, w)
            variant_results.append('変換成功・警告0件・XMLとリンク検査成功')
        reports.append(dict(id=id, page=case['page'], warning=warns, variants=variant_results,
                            checks='構文変換・期待するXHTML断片・XML整形式・重複ID・ローカル参照・mimetype'))
    practice_warning = convert(SAMPLES/'practice.txt', SAMPLES/'practice.toml', SAMPLES/'practice.epub')
    assert not practice_warning, practice_warning
    # Portable project sample: no user-specific absolute paths; body and config are embedded.
    q = lambda s: json.dumps(s, ensure_ascii=False)
    work = ('egword2epub_work = 1\napp = '+q(VERSION)+'\n\n[text]\nname = "practice.txt"\n'
            'encoding = "utf-8"\ncrlf = false\n\n[text.source]\npath = ""\nrel = "practice.txt"\n\n'
            '[images]\npath = ""\nrel = "."\n\n[config]\nname = "practice.toml"\ntext = '
            +q((SAMPLES/'practice.toml').read_text(encoding='utf-8'))+'\n\n[body]\ntext = '
            +q((SAMPLES/'practice.txt').read_text(encoding='utf-8'))+'\n')
    (SAMPLES/'practice.e2eproj').write_text(work, encoding='utf-8')
    head = subprocess.check_output(['git','rev-parse','HEAD'], cwd=ROOT, text=True).strip()
    data = dict(date=datetime.now().astimezone().date().isoformat(), version=VERSION, commit=head, entries=len(CASES),
                variants=sum(len(c['variants']) for c in CASES), results=reports)
    (OUT/'verification.json').write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
    (OUT/'catalog.json').write_text(json.dumps(CASES,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
    with (OUT/'annotation-support.csv').open('w',encoding='utf-8-sig',newline='') as f:
        w=csv.writer(f, lineterminator="\n")
        w.writerow(['ID','分類','注記名','由来','入力例','効果','注意','実装','別形式数','検証'])
        for c in CASES:
            w.writerow([c['id'],c['category'],c['title'],c['origin'],c['text'],c['effect'],c['caution'],c['source'],len(c['variants']),'意図した警告' if c['warnings'] else '変換成功・警告0件'])
    print(f"{len(CASES)} entries, {data['variants']} variants, practice: passed")


if __name__ == '__main__':
    main()
