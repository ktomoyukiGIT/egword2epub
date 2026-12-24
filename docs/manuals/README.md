# egword2EPUB 制作ガイド集

対象0.7.1 ／ 2026年12月24日版。

配色は「濃藍」です。見出し・目次は`#1F3A60`、補助色は`#5D6D83`、コード欄や表の淡色は`#EDF2F8`を使い、HTMLとPDFで統一しています。

**[ガイド集を開く（HTML）](index.html)**　ウェブでは <https://ktomoyukigit.github.io/egword2epub/manuals/> で読めます。

| 文書 | 閲覧用 | 編集用 | 印刷用 |
|---|---|---|---|
| 操作マニュアル | [HTML](user-manual.html) | [Markdown](user-manual.md) | [PDF](egword2EPUB_操作マニュアル.pdf) |
| 対応注記リファレンス | [HTML](annotation-reference.html) | [Markdown](annotation-reference.md) | [PDF](egword2EPUB_対応注記リファレンス.pdf) |
| egword Universal 2 事前編集ガイド | [HTML](egword-preparation.html) | [Markdown](egword-preparation.md) | [PDF](egwordUniversal2_事前編集ガイド.pdf) |
| 検証記録 | [HTML](verification.html) | [Markdown](verification.md) | [PDF](egword2EPUB_検証記録.pdf) |

[注記対応一覧CSV](annotation-support.csv) ／ [注記編集データJSON](catalog.json) ／ [機械可読の検証記録](verification.json) ／ [教材](samples/)

今回の更新では、作業ファイルと再取り込み、章・ルビ・傍点・誌名の整理、校正10項目と0.7.1の引用処理を詳しくしました。[整理前の練習原稿](samples/tidy-before.txt)と[見本の作業ファイル](samples/practice.e2eproj)から新しい操作を試せます。

リポジトリを手元に置けば、このフォルダの`index.html`をブラウザで開いてオフラインでも読めます。assets・reference・samplesとHTMLの相対位置を保ってください。主な章目次はJavaScriptなしでも利用できます。検索と狭い画面の目次開閉にはJavaScriptを使用します。

教材の原稿・図版は本資料のために作成した創作です。egwordの実書き出し記録ではありません。画像はSVGで、すぐに練習できます。既存の`sample/`の漱石の原稿とは別の教材です。

文書作成時の参照・検証範囲は[検証記録](verification.md)、再生成手順は[文書の再生成手順](generation.md)を参照してください。生成物の置き場所をまとめるため、PDFもこのフォルダへ同梱しています。
