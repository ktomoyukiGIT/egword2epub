#!/usr/bin/env python3
"""HTMLのローカル参照を検査し、配布ZIPとSHA-256を更新する。"""
from pathlib import Path
from html.parser import HTMLParser
from urllib.parse import unquote, urlsplit
import hashlib
import zipfile

ROOT=Path(__file__).resolve().parents[2]
OUT=ROOT/'docs/manuals'


class Links(HTMLParser):
    def __init__(self):
        super().__init__(); self.refs=[]; self.ids=[]
    def handle_starttag(self,tag,attrs):
        a=dict(attrs)
        if 'id' in a: self.ids.append(a['id'])
        for k in ['src','href']:
            if k in a: self.refs.append(a[k])


def main():
    name='egword2EPUB_Documents_0.3.1.zip'
    # The ZIP points to itself on the landing page and is created after inspection.
    check_count=0
    for f in OUT.glob('*.html'):
        parser=Links(); parser.feed(f.read_text())
        assert len(parser.ids)==len(set(parser.ids)),(f.name,'duplicate id')
        for ref in parser.refs:
            u=urlsplit(ref)
            if u.scheme or ref.startswith('//'): continue
            p=(f.parent/unquote(u.path)).resolve() if u.path else f
            if p==OUT/name: continue
            assert p.exists(),(f.name,ref)
            if u.fragment and p.suffix=='.html':
                target=Links(); target.feed(p.read_text())
                assert unquote(u.fragment) in target.ids,(f.name,ref)
            check_count+=1
    files=sorted(p for p in OUT.rglob('*') if p.is_file() and p.name!=name and not p.name.endswith('.sha256') and not p.name.startswith('.'))
    with zipfile.ZipFile(OUT/name,'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
        for p in files: z.write(p,'egword2EPUB_Documents_0.3.1/'+str(p.relative_to(OUT)))
    digest=hashlib.sha256((OUT/name).read_bytes()).hexdigest()
    (OUT/(name+'.sha256')).write_text(f'{digest}  {name}\n')
    print(f'HTML references checked: {check_count}; packaged {len(files)} files; SHA-256 {digest}')


if __name__=='__main__': main()
