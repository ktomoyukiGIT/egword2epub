# EPUB の品質検査（開発用）

書き出した EPUB を、EPUBCheck・Ace・Chrome での実測の三つで確かめる道具です。アプリには入れません。使わなくても、変換やテストはこれまで通り動きます。
検査する原稿は、`fixtures/` の自作の架空の原稿と `sample/` だけです。検査の途中で、依存を取ってきたり更新したりはしません。

## 準備（一度だけ）

Node 22 以上、Python 3.11 以上、Java、Rust、Chrome が要ります。リポジトリのいちばん上で実行します。

```bash
PUPPETEER_SKIP_DOWNLOAD=true npm ci --prefix tools/quality --ignore-scripts --no-audit --no-fund
```

EPUBCheck は[公式の 5.4.0](https://github.com/w3c/epubcheck/releases/tag/v5.4.0)の ZIP を `target/quality-tools/` に置き、ハッシュを確かめてから展開します（JAR だけでなく lib も要ります）。

```
SHA-256: 33350c61038e71dfb3d45a76aed04bf5481e6d5500cb780f6e98db8bbd15a28c
```

## 実行

```bash
python3 tools/quality/test_epub_validation.py
```

```bash
python3 tools/quality/epubcheck.py target/quality-tools/epubcheck-5.4.0/epubcheck.jar --offline --self-test
```

```bash
python3 tools/quality/ace.py --browser '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' --offline --self-test --baseline tools/quality/ace-baseline.json
```

組版の測定には、上の検査が作った見本（`target/epubcheck/実行ID/samples/`）を渡します。Chrome がほかの場所にあるときは、環境変数 `CHROME` で指定します。

```bash
node tools/quality/typography.cjs target/epubcheck/実行ID/samples/structure-vertical.epub target/epubcheck/実行ID/samples/structure-horizontal.epub target/typography
```

- **epubcheck.py**：7 冊を検査し、警告も不合格にします。`--self-test` は、わざと参照を壊した本で RSC-007 が出ることを確かめます。CI でも動きます。
- **ace.py**：アクセシビリティの検査です。ふだんはレポートだけで、指摘があっても終了コードは 0 です。`--self-test` は、代替テキストを消した本で image-alt が出ることを確かめます。`--baseline` を付けると、新しい指摘・増えた指摘を不合格にします。`--fail-on-findings` ですべての指摘を不合格にします。
- **typography.cjs**：縦書き・横書き、画面 2 種、文字 3 種、行の長さ 3 種の 36 通りで、禁則、「……」「――」の分断、左右のルビの位置、異体字・拡張漢字、縦中横、圏点、割注、注番号を測ります。

## 結果の読み方

実行ごとに新しいフォルダ（`target/epubcheck/`・`target/ace/`）を作り、対象の EPUB、生の JSON、記録、版、ハッシュ、終了コード、時間を残します。

- `pass`：検査が終わり、指摘なし。`findings`：検査が終わり、指摘あり
- `tool_error`・`timeout`・`invalid_report`：検査が終わっていない。合格には数えない。重いビルドなどと同時に動かすと、Ace が Chrome の起動を待ちきれず `tool_error` になることがあるので、単独で動かし直す
- `execution_ok`（検査が終わった）、`ok`（指摘ゼロ）、`baseline_ok`（既知の指摘だけ）は、それぞれ別のことです

Chrome での実測なので、読書アプリでの見え方を保証するものではありません。Ace の合格も、アクセシビリティの基準への適合を意味しません。上流の Ace はブラウザの sandbox を切って動かすため、出どころのわからない EPUB の検査には使わないでください。

## 権利と更新

SoraEPUB から転用したもの：[LICENSE-SoraEPUB.txt](LICENSE-SoraEPUB.txt)（MIT）。検査の道具そのものは、Ace が MIT、axe の派生が MPL-2.0、EPUBCheck が BSD-3-Clause で、同梱の依存には別の条件があります。アプリや公開用の ZIP には入れないでください。一覧は `node tools/quality/license-inventory.mjs` で出せます。

版を上げるときは、前後の指摘を比べてください。指摘が増えたという理由だけで `ace-baseline.json` を広げないでください。
