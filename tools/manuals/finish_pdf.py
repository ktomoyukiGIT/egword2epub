#!/usr/bin/env python3
"""印刷時の一時サーバーURLを、配布先でも開ける相対リンクへ直す。"""
from pathlib import Path
from urllib.parse import unquote, urlsplit, urlunsplit
from pypdf import PdfReader, PdfWriter
from pypdf.generic import NameObject, TextStringObject, DictionaryObject, ArrayObject, NumberObject

OUT=Path(__file__).resolve().parents[2]/'docs/manuals'
PDFS={
    'user-manual.html':'egword2EPUB_操作マニュアル.pdf',
    'annotation-reference.html':'egword2EPUB_対応注記リファレンス.pdf',
    'egword-preparation.html':'egwordUniversal2_事前編集ガイド.pdf',
    'verification.html':'egword2EPUB_検証記録.pdf',
}


def main():
    for pdf in OUT.glob('*.pdf'):
        reader=PdfReader(pdf)
        writer=PdfWriter()
        writer.clone_document_from_reader(reader)
        count=0
        for page in writer.pages:
            for ref in page.get('/Annots',[]):
                annot=ref.get_object()
                action=annot.get('/A')
                if not action: continue
                action=action.get_object()
                uri=str(action.get('/URI',''))
                u=urlsplit(uri)
                if u.hostname not in ['127.0.0.1','localhost']: continue
                prefix='/docs/manuals/'
                assert u.path.startswith(prefix),(pdf.name,uri)
                relative=unquote(u.path[len(prefix):])
                assert (OUT/relative).exists(),(pdf.name,relative)
                if relative in PDFS:
                    # The other book opens at its first page, independently of the build server.
                    annot[NameObject('/A')]=DictionaryObject({
                        NameObject('/S'):NameObject('/GoToR'),
                        NameObject('/F'):TextStringObject(PDFS[relative]),
                        NameObject('/D'):ArrayObject([NumberObject(0),NameObject('/Fit')]),
                    })
                else:
                    action[NameObject('/URI')]=TextStringObject(urlunsplit(('','',relative,u.query,u.fragment)))
                count+=1
        tmp=pdf.with_suffix('.final.pdf')
        with tmp.open('wb') as f: writer.write(f)
        tmp.replace(pdf)
        # Check the saved document, rather than only the in-memory actions.
        final=PdfReader(pdf)
        assert len(final.pages)==len(reader.pages)
        for page in final.pages:
            for ref in page.get('/Annots',[]):
                action=ref.get_object().get('/A')
                if action:
                    uri=str(action.get_object().get('/URI',''))
                    assert '127.0.0.1' not in uri and 'localhost' not in uri
        print(f'{pdf.name}: {count} local links made portable')


if __name__=='__main__': main()
