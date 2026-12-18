#!/usr/bin/env python3
"""HTMLのローカル参照を検査する（配布用のZIPは作らない。ガイド集はウェブ版で読める）。"""
from pathlib import Path
from html.parser import HTMLParser
from urllib.parse import unquote, urlsplit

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
    check_count=0
    for f in OUT.glob('*.html'):
        parser=Links(); parser.feed(f.read_text())
        assert len(parser.ids)==len(set(parser.ids)),(f.name,'duplicate id')
        for ref in parser.refs:
            u=urlsplit(ref)
            if u.scheme or ref.startswith('//'): continue
            p=(f.parent/unquote(u.path)).resolve() if u.path else f
            assert p.exists(),(f.name,ref)
            if u.fragment and p.suffix=='.html':
                target=Links(); target.feed(p.read_text())
                assert unquote(u.fragment) in target.ids,(f.name,ref)
            check_count+=1
    print(f'HTML references checked: {check_count}')


if __name__=='__main__': main()
