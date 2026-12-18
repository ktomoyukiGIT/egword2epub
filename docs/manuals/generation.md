# 制作ガイドの更新

出力先は`docs/manuals/`です。操作・事前編集・検証記録の正本はMarkdown、注記の正本は`catalog.py`です。`catalog.json`・CSV・注記Markdown・HTML・PDF・実生成EPUBは生成物です。アプリ本体のソースは変更しません。

## 必要なもの

- プロジェクトをビルドできるRustとPython 3（標準ライブラリのみ）
- Node.js、`marked`、`playwright`、Google Chrome
- PDFのリンク処理にはpypdf、描画検査にはPopplerまたはPyMuPDF

Nodeの依存は、既定でCodexの同梱ランタイムのnode_modulesを使用します。別の環境では依存を任意の場所へインストールし、そのnode_modulesの絶対パスを`MANUAL_NODE_MODULES`へ指定してください。Chromeのパスは`MANUAL_CHROME`で変更できます。シェル変数の設定はお使いのシェルに合わせてください。

```sh
cargo build -p egword2epub-rs
cargo test -p egword_core
python3 tools/manuals/verify.py
node tools/manuals/build.mjs
python3 tools/manuals/finish_pdf.py
node tools/manuals/check.mjs
python3 tools/manuals/package.py
```

依存関係があるため上から順に実行します。`build.mjs --no-screenshots`は画面例が既にある場合にHTML・PDFだけを作り直します。画面例は`app/dist`を使うので、本体を改修した場合は通常の手順で配信用ファイルをビルドし、現行版と一致させてから生成します。画面撮影では、画面の版の表示がcore/Cargo.tomlの版と同じことを確かめます。

## 検証と作業ファイル

`verify.py`は掲載例を変換し、XHTML断片、警告、XML整形式、ID重複、相対リンク・画像・フラグメント、mimetypeを検査します。EPUBCheckを代行しません。別形式の検査は変換成功と構造検査までで、完全な表示一致の検査ではありません。

`check.mjs`は生成後の4文書を1280pxと390pxで開き、選定した濃藍、画像の読み込み、横へのはみ出し、注記検索、スマートフォンの目次を検査します。点検画像と結果は`tmp/manuals/`へ保存します。

`finish_pdf.py`は印刷時の一時ローカルURLを除き、別冊PDFや同梱データへの相対リンクへ変換します。PDFを移動するときはフォルダ構成を保ちます。PDFビューアによっては外部ファイルを開く確認が表示されます。

`tmp/manuals/`には展開したEPUBと別形式例が入ります。リポジトリには含めません。`.gitignore`へ指定してあります。`package.py`は生成文書のローカルリンクと、ページ内リンクの行き先を検査します。配布用のZIPは作りません（ウェブ版で読めるため）。

PDFを開き、表・コード・日本語・ページ番号・途中で切れた説明がないか確認します。自動生成した表示例は頁の一部なので、長い項目のすべてを一枚で確認したとは扱わないでください。印刷時にはdetailsを開き、Webで絞り込み中でも全項目をPDFへ含めます。
