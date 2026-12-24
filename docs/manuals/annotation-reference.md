# egword2EPUB 対応注記リファレンス

対象：0.7.1 ／ 2026年12月24日。入力例は現行CLIで実変換したものです。


## ルビ

### 範囲を明示するルビ

分類：ルビ ／ 由来：青空文庫

指定した範囲に読みを付けます。

```text
｜取り扱い《とりあつかい》を読む。
```

![実生成EPUBの表示例](assets/ruby-explicit.png)

注意：全角｜を使います。かな・英字・混じり語や、漢字の途中から付ける場合に必要です。

別形式：

```text
｜にんにく《ガーリック》
```

[入力原稿](reference/ruby-explicit.txt) ／ [設定](reference/ruby-explicit.toml) ／ [実生成EPUB](reference/ruby-explicit.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 開始記号を省略するルビ

分類：ルビ ／ 由来：青空文庫

直前の連続した漢字へルビを付けます。

```text
紫陽花《あじさい》を見る。
```

![実生成EPUBの表示例](assets/ruby-implicit.png)

注意：意図より長い漢字列へ付く場合は｜で範囲を示します。

[入力原稿](reference/ruby-implicit.txt) ／ [設定](reference/ruby-implicit.toml) ／ [実生成EPUB](reference/ruby-implicit.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 後置のルビ

分類：ルビ ／ 由来：青空文庫

対象文字の脇へ読み、または小さな注記を表示します。

```text
青空［＃「青空」に「あおぞら」のルビ］。
```

![実生成EPUBの表示例](assets/ruby-postfix.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

[入力原稿](reference/ruby-postfix.txt) ／ [設定](reference/ruby-postfix.toml) ／ [実生成EPUB](reference/ruby-postfix.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左にルビ

分類：ルビ ／ 由来：青空文庫

対象文字の脇へ読み、または小さな注記を表示します。

```text
青空［＃「青空」の左に「あおぞら」のルビ］。
```

![実生成EPUBの表示例](assets/ruby-left.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。左は横書きでは下です。表示位置・形は読書アプリのCSS対応とフォントに依存します。

[入力原稿](reference/ruby-left.txt) ／ [設定](reference/ruby-left.toml) ／ [実生成EPUB](reference/ruby-left.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 後置の注記

分類：ルビ ／ 由来：青空文庫

対象文字の脇へ読み、または小さな注記を表示します。

```text
誤字［＃「誤字」に「ママ」の注記］。
```

![実生成EPUBの表示例](assets/ruby-note.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

[入力原稿](reference/ruby-note.txt) ／ [設定](reference/ruby-note.toml) ／ [実生成EPUB](reference/ruby-note.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に注記

分類：ルビ ／ 由来：青空文庫

対象文字の脇へ読み、または小さな注記を表示します。

```text
誤字［＃「誤字」の左に「ママ」の注記］。
```

![実生成EPUBの表示例](assets/ruby-note-left.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。左は横書きでは下です。表示位置・形は読書アプリのCSS対応とフォントに依存します。

[入力原稿](reference/ruby-note-left.txt) ／ [設定](reference/ruby-note-left.toml) ／ [実生成EPUB](reference/ruby-note-left.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 《》を文字として表示

分類：ルビ ／ 由来：共通

二重の括弧を一重の《庭の記録》に変換します。

```text
《《庭の記録》》を読む。
```

![実生成EPUBの表示例](assets/periodical.png)

注意：漢字の直後の一重《》はルビになり得ます。

[入力原稿](reference/periodical.txt) ／ [設定](reference/periodical.toml) ／ [実生成EPUB](reference/periodical.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 拡張漢字のルビ

分類：ルビ ／ 由来：青空文庫

拡張漢字を含む連続した漢字全体へルビを付けます。

```text
𠮷野家《よしのや》へ。
```

![実生成EPUBの表示例](assets/ruby-extended.png)

注意：0.6.1以降。字形は端末のフォントに依存します。部分だけに付けるときは｜を使います。

[入力原稿](reference/ruby-extended.txt) ／ [設定](reference/ruby-extended.toml) ／ [実生成EPUB](reference/ruby-extended.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 互換漢字のルビ

分類：ルビ ／ 由来：青空文庫

互換漢字も親文字の範囲に含めます。

```text
山﨑《やまざき》氏。
```

![実生成EPUBの表示例](assets/ruby-compatible.png)

注意：通常の漢字と同様に扱いますが、フォントの字形まで固定する指定ではありません。

[入力原稿](reference/ruby-compatible.txt) ／ [設定](reference/ruby-compatible.toml) ／ [実生成EPUB](reference/ruby-compatible.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 異体字セレクタ付きのルビ

分類：ルビ ／ 由来：青空文庫

異体字を選ぶ符号を親文字と一緒に扱います。

```text
この葛󠄀城《かつらぎ》市。
```

![実生成EPUBの表示例](assets/ruby-variation.png)

注意：異体字セレクタは画面上では見えない場合があります。対応フォントのある端末で字形も確認してください。

[入力原稿](reference/ruby-variation.txt) ／ [設定](reference/ruby-variation.toml) ／ [実生成EPUB](reference/ruby-variation.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 傍点

### egwordが出力する傍点

分類：傍点 ／ 由来：egword／このアプリ

点の数だけ直前の文字へ傍点を付けます。

```text
たしか《﹅﹅﹅》な記録。
```

![実生成EPUBの表示例](assets/egword-dots.png)

注意：﹅は通常の点や読点とは別の文字です。点数と対象を照合してください。

別形式：

```text
｜たしか《﹅》
```

[入力原稿](reference/egword-dots.txt) ／ [設定](reference/egword-dots.toml) ／ [実生成EPUB](reference/egword-dots.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 傍点

分類：傍点 ／ 由来：青空文庫

対象を傍点として表示します。

```text
庭の記録［＃「庭の記録」に傍点］を読む。
```

![実生成EPUBの表示例](assets/decoration-00.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃傍点］庭の記録［＃傍点終わり］
```

[入力原稿](reference/decoration-00.txt) ／ [設定](reference/decoration-00.toml) ／ [実生成EPUB](reference/decoration-00.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に傍点

分類：傍点 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に傍点］。
```

![実生成EPUBの表示例](assets/left-00.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に傍点］庭の記録［＃左に傍点終わり］
```

[入力原稿](reference/left-00.txt) ／ [設定](reference/left-00.toml) ／ [実生成EPUB](reference/left-00.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 白ゴマ傍点

分類：傍点 ／ 由来：青空文庫

対象を白ゴマ傍点として表示します。

```text
庭の記録［＃「庭の記録」に白ゴマ傍点］を読む。
```

![実生成EPUBの表示例](assets/decoration-01.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃白ゴマ傍点］庭の記録［＃白ゴマ傍点終わり］
```

[入力原稿](reference/decoration-01.txt) ／ [設定](reference/decoration-01.toml) ／ [実生成EPUB](reference/decoration-01.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に白ゴマ傍点

分類：傍点 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に白ゴマ傍点］。
```

![実生成EPUBの表示例](assets/left-01.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に白ゴマ傍点］庭の記録［＃左に白ゴマ傍点終わり］
```

[入力原稿](reference/left-01.txt) ／ [設定](reference/left-01.toml) ／ [実生成EPUB](reference/left-01.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 丸傍点

分類：傍点 ／ 由来：青空文庫

対象を丸傍点として表示します。

```text
庭の記録［＃「庭の記録」に丸傍点］を読む。
```

![実生成EPUBの表示例](assets/decoration-02.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃丸傍点］庭の記録［＃丸傍点終わり］
```

[入力原稿](reference/decoration-02.txt) ／ [設定](reference/decoration-02.toml) ／ [実生成EPUB](reference/decoration-02.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に丸傍点

分類：傍点 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に丸傍点］。
```

![実生成EPUBの表示例](assets/left-02.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に丸傍点］庭の記録［＃左に丸傍点終わり］
```

[入力原稿](reference/left-02.txt) ／ [設定](reference/left-02.toml) ／ [実生成EPUB](reference/left-02.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 白丸傍点

分類：傍点 ／ 由来：青空文庫

対象を白丸傍点として表示します。

```text
庭の記録［＃「庭の記録」に白丸傍点］を読む。
```

![実生成EPUBの表示例](assets/decoration-03.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃白丸傍点］庭の記録［＃白丸傍点終わり］
```

[入力原稿](reference/decoration-03.txt) ／ [設定](reference/decoration-03.toml) ／ [実生成EPUB](reference/decoration-03.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に白丸傍点

分類：傍点 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に白丸傍点］。
```

![実生成EPUBの表示例](assets/left-03.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に白丸傍点］庭の記録［＃左に白丸傍点終わり］
```

[入力原稿](reference/left-03.txt) ／ [設定](reference/left-03.toml) ／ [実生成EPUB](reference/left-03.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 黒三角傍点

分類：傍点 ／ 由来：青空文庫

対象を黒三角傍点として表示します。

```text
庭の記録［＃「庭の記録」に黒三角傍点］を読む。
```

![実生成EPUBの表示例](assets/decoration-04.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃黒三角傍点］庭の記録［＃黒三角傍点終わり］
```

[入力原稿](reference/decoration-04.txt) ／ [設定](reference/decoration-04.toml) ／ [実生成EPUB](reference/decoration-04.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に黒三角傍点

分類：傍点 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に黒三角傍点］。
```

![実生成EPUBの表示例](assets/left-04.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に黒三角傍点］庭の記録［＃左に黒三角傍点終わり］
```

[入力原稿](reference/left-04.txt) ／ [設定](reference/left-04.toml) ／ [実生成EPUB](reference/left-04.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 白三角傍点

分類：傍点 ／ 由来：青空文庫

対象を白三角傍点として表示します。

```text
庭の記録［＃「庭の記録」に白三角傍点］を読む。
```

![実生成EPUBの表示例](assets/decoration-05.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃白三角傍点］庭の記録［＃白三角傍点終わり］
```

[入力原稿](reference/decoration-05.txt) ／ [設定](reference/decoration-05.toml) ／ [実生成EPUB](reference/decoration-05.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に白三角傍点

分類：傍点 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に白三角傍点］。
```

![実生成EPUBの表示例](assets/left-05.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に白三角傍点］庭の記録［＃左に白三角傍点終わり］
```

[入力原稿](reference/left-05.txt) ／ [設定](reference/left-05.toml) ／ [実生成EPUB](reference/left-05.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 二重丸傍点

分類：傍点 ／ 由来：青空文庫

対象を二重丸傍点として表示します。

```text
庭の記録［＃「庭の記録」に二重丸傍点］を読む。
```

![実生成EPUBの表示例](assets/decoration-06.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃二重丸傍点］庭の記録［＃二重丸傍点終わり］
```

[入力原稿](reference/decoration-06.txt) ／ [設定](reference/decoration-06.toml) ／ [実生成EPUB](reference/decoration-06.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に二重丸傍点

分類：傍点 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に二重丸傍点］。
```

![実生成EPUBの表示例](assets/left-06.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に二重丸傍点］庭の記録［＃左に二重丸傍点終わり］
```

[入力原稿](reference/left-06.txt) ／ [設定](reference/left-06.toml) ／ [実生成EPUB](reference/left-06.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 蛇の目傍点

分類：傍点 ／ 由来：青空文庫

対象を蛇の目傍点として表示します。

```text
庭の記録［＃「庭の記録」に蛇の目傍点］を読む。
```

![実生成EPUBの表示例](assets/decoration-07.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃蛇の目傍点］庭の記録［＃蛇の目傍点終わり］
```

[入力原稿](reference/decoration-07.txt) ／ [設定](reference/decoration-07.toml) ／ [実生成EPUB](reference/decoration-07.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に蛇の目傍点

分類：傍点 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に蛇の目傍点］。
```

![実生成EPUBの表示例](assets/left-07.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に蛇の目傍点］庭の記録［＃左に蛇の目傍点終わり］
```

[入力原稿](reference/left-07.txt) ／ [設定](reference/left-07.toml) ／ [実生成EPUB](reference/left-07.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### ばつ傍点

分類：傍点 ／ 由来：青空文庫

対象をばつ傍点として表示します。

```text
庭の記録［＃「庭の記録」にばつ傍点］を読む。
```

![実生成EPUBの表示例](assets/decoration-08.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃ばつ傍点］庭の記録［＃ばつ傍点終わり］
```

[入力原稿](reference/decoration-08.txt) ／ [設定](reference/decoration-08.toml) ／ [実生成EPUB](reference/decoration-08.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左にばつ傍点

分類：傍点 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左にばつ傍点］。
```

![実生成EPUBの表示例](assets/left-08.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左にばつ傍点］庭の記録［＃左にばつ傍点終わり］
```

[入力原稿](reference/left-08.txt) ／ [設定](reference/left-08.toml) ／ [実生成EPUB](reference/left-08.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 傍線

### 傍線

分類：傍線 ／ 由来：青空文庫

対象を傍線として表示します。

```text
庭の記録［＃「庭の記録」に傍線］を読む。
```

![実生成EPUBの表示例](assets/decoration-09.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃傍線］庭の記録［＃傍線終わり］
```

[入力原稿](reference/decoration-09.txt) ／ [設定](reference/decoration-09.toml) ／ [実生成EPUB](reference/decoration-09.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に傍線

分類：傍線 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に傍線］。
```

![実生成EPUBの表示例](assets/left-09.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に傍線］庭の記録［＃左に傍線終わり］
```

[入力原稿](reference/left-09.txt) ／ [設定](reference/left-09.toml) ／ [実生成EPUB](reference/left-09.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 二重傍線

分類：傍線 ／ 由来：青空文庫

対象を二重傍線として表示します。

```text
庭の記録［＃「庭の記録」に二重傍線］を読む。
```

![実生成EPUBの表示例](assets/decoration-10.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃二重傍線］庭の記録［＃二重傍線終わり］
```

[入力原稿](reference/decoration-10.txt) ／ [設定](reference/decoration-10.toml) ／ [実生成EPUB](reference/decoration-10.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に二重傍線

分類：傍線 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に二重傍線］。
```

![実生成EPUBの表示例](assets/left-10.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に二重傍線］庭の記録［＃左に二重傍線終わり］
```

[入力原稿](reference/left-10.txt) ／ [設定](reference/left-10.toml) ／ [実生成EPUB](reference/left-10.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 鎖線

分類：傍線 ／ 由来：青空文庫

対象を鎖線として表示します。

```text
庭の記録［＃「庭の記録」に鎖線］を読む。
```

![実生成EPUBの表示例](assets/decoration-11.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃鎖線］庭の記録［＃鎖線終わり］
```

[入力原稿](reference/decoration-11.txt) ／ [設定](reference/decoration-11.toml) ／ [実生成EPUB](reference/decoration-11.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に鎖線

分類：傍線 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に鎖線］。
```

![実生成EPUBの表示例](assets/left-11.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に鎖線］庭の記録［＃左に鎖線終わり］
```

[入力原稿](reference/left-11.txt) ／ [設定](reference/left-11.toml) ／ [実生成EPUB](reference/left-11.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 破線

分類：傍線 ／ 由来：青空文庫

対象を破線として表示します。

```text
庭の記録［＃「庭の記録」に破線］を読む。
```

![実生成EPUBの表示例](assets/decoration-12.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃破線］庭の記録［＃破線終わり］
```

[入力原稿](reference/decoration-12.txt) ／ [設定](reference/decoration-12.toml) ／ [実生成EPUB](reference/decoration-12.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に破線

分類：傍線 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に破線］。
```

![実生成EPUBの表示例](assets/left-12.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に破線］庭の記録［＃左に破線終わり］
```

[入力原稿](reference/left-12.txt) ／ [設定](reference/left-12.toml) ／ [実生成EPUB](reference/left-12.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 波線

分類：傍線 ／ 由来：青空文庫

対象を波線として表示します。

```text
庭の記録［＃「庭の記録」に波線］を読む。
```

![実生成EPUBの表示例](assets/decoration-13.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃波線］庭の記録［＃波線終わり］
```

[入力原稿](reference/decoration-13.txt) ／ [設定](reference/decoration-13.toml) ／ [実生成EPUB](reference/decoration-13.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左に波線

分類：傍線 ／ 由来：青空文庫

縦書きでは左側、横書きでは下側に付けます。

```text
庭の記録［＃「庭の記録」の左に波線］。
```

![実生成EPUBの表示例](assets/left-13.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃左に波線］庭の記録［＃左に波線終わり］
```

[入力原稿](reference/left-13.txt) ／ [設定](reference/left-13.toml) ／ [実生成EPUB](reference/left-13.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 文字装飾

### 太字

分類：文字装飾 ／ 由来：青空文庫

対象を太字として表示します。

```text
庭の記録［＃「庭の記録」に太字］を読む。
```

![実生成EPUBの表示例](assets/decoration-14.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃太字］庭の記録［＃太字終わり］
```

[入力原稿](reference/decoration-14.txt) ／ [設定](reference/decoration-14.toml) ／ [実生成EPUB](reference/decoration-14.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 斜体

分類：文字装飾 ／ 由来：青空文庫

対象を斜体として表示します。

```text
庭の記録［＃「庭の記録」に斜体］を読む。
```

![実生成EPUBの表示例](assets/decoration-15.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃斜体］庭の記録［＃斜体終わり］
```

[入力原稿](reference/decoration-15.txt) ／ [設定](reference/decoration-15.toml) ／ [実生成EPUB](reference/decoration-15.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 縦中横

分類：文字装飾 ／ 由来：青空文庫

対象を縦中横として表示します。

```text
12［＃「12」に縦中横］を読む。
```

![実生成EPUBの表示例](assets/decoration-16.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃縦中横］12［＃縦中横終わり］
```

[入力原稿](reference/decoration-16.txt) ／ [設定](reference/decoration-16.toml) ／ [実生成EPUB](reference/decoration-16.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 罫囲み

分類：文字装飾 ／ 由来：青空文庫

対象を罫囲みとして表示します。

```text
庭の記録［＃「庭の記録」に罫囲み］を読む。
```

![実生成EPUBの表示例](assets/decoration-17.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃罫囲み］庭の記録［＃罫囲み終わり］
```

[入力原稿](reference/decoration-17.txt) ／ [設定](reference/decoration-17.toml) ／ [実生成EPUB](reference/decoration-17.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 上付き小文字

分類：文字装飾 ／ 由来：青空文庫

対象を上付き小文字として表示します。

```text
庭の記録［＃「庭の記録」に上付き小文字］を読む。
```

![実生成EPUBの表示例](assets/decoration-18.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃上付き小文字］庭の記録［＃上付き小文字終わり］
```

[入力原稿](reference/decoration-18.txt) ／ [設定](reference/decoration-18.toml) ／ [実生成EPUB](reference/decoration-18.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 下付き小文字

分類：文字装飾 ／ 由来：青空文庫

対象を下付き小文字として表示します。

```text
庭の記録［＃「庭の記録」に下付き小文字］を読む。
```

![実生成EPUBの表示例](assets/decoration-19.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃下付き小文字］庭の記録［＃下付き小文字終わり］
```

[入力原稿](reference/decoration-19.txt) ／ [設定](reference/decoration-19.toml) ／ [実生成EPUB](reference/decoration-19.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 行右小書き

分類：文字装飾 ／ 由来：青空文庫

対象を行右小書きとして表示します。

```text
庭の記録［＃「庭の記録」に行右小書き］を読む。
```

![実生成EPUBの表示例](assets/decoration-20.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃行右小書き］庭の記録［＃行右小書き終わり］
```

[入力原稿](reference/decoration-20.txt) ／ [設定](reference/decoration-20.toml) ／ [実生成EPUB](reference/decoration-20.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 行左小書き

分類：文字装飾 ／ 由来：青空文庫

対象を行左小書きとして表示します。

```text
庭の記録［＃「庭の記録」に行左小書き］を読む。
```

![実生成EPUBの表示例](assets/decoration-21.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃行左小書き］庭の記録［＃行左小書き終わり］
```

[入力原稿](reference/decoration-21.txt) ／ [設定](reference/decoration-21.toml) ／ [実生成EPUB](reference/decoration-21.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 文字サイズ

### 1段階小さな文字

分類：文字サイズ ／ 由来：青空文庫

標準に対し1段階小さなサイズへ変えます。

```text
文字［＃「文字」は1段階小さな文字］を読む。
```

![実生成EPUBの表示例](assets/size-sho1.png)

注意：3段階が上限です。4以上を指定しても3段階に丸めます。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。

別形式：

```text
［＃1段階小さな文字］文字［＃小さな文字終わり］
```

別形式：

```text
［＃ここから1段階小さな文字］
文字
［＃ここで小さな文字終わり］
```

[入力原稿](reference/size-sho1.txt) ／ [設定](reference/size-sho1.toml) ／ [実生成EPUB](reference/size-sho1.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 2段階小さな文字

分類：文字サイズ ／ 由来：青空文庫

標準に対し2段階小さなサイズへ変えます。

```text
文字［＃「文字」は2段階小さな文字］を読む。
```

![実生成EPUBの表示例](assets/size-sho2.png)

注意：3段階が上限です。4以上を指定しても3段階に丸めます。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。

別形式：

```text
［＃2段階小さな文字］文字［＃小さな文字終わり］
```

別形式：

```text
［＃ここから2段階小さな文字］
文字
［＃ここで小さな文字終わり］
```

[入力原稿](reference/size-sho2.txt) ／ [設定](reference/size-sho2.toml) ／ [実生成EPUB](reference/size-sho2.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 3段階小さな文字

分類：文字サイズ ／ 由来：青空文庫

標準に対し3段階小さなサイズへ変えます。

```text
文字［＃「文字」は3段階小さな文字］を読む。
```

![実生成EPUBの表示例](assets/size-sho3.png)

注意：3段階が上限です。4以上を指定しても3段階に丸めます。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。

別形式：

```text
［＃3段階小さな文字］文字［＃小さな文字終わり］
```

別形式：

```text
［＃ここから3段階小さな文字］
文字
［＃ここで小さな文字終わり］
```

[入力原稿](reference/size-sho3.txt) ／ [設定](reference/size-sho3.toml) ／ [実生成EPUB](reference/size-sho3.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 1段階大きな文字

分類：文字サイズ ／ 由来：青空文庫

標準に対し1段階大きなサイズへ変えます。

```text
文字［＃「文字」は1段階大きな文字］を読む。
```

![実生成EPUBの表示例](assets/size-dai1.png)

注意：3段階が上限です。4以上を指定しても3段階に丸めます。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。

別形式：

```text
［＃1段階大きな文字］文字［＃大きな文字終わり］
```

別形式：

```text
［＃ここから1段階大きな文字］
文字
［＃ここで大きな文字終わり］
```

[入力原稿](reference/size-dai1.txt) ／ [設定](reference/size-dai1.toml) ／ [実生成EPUB](reference/size-dai1.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 2段階大きな文字

分類：文字サイズ ／ 由来：青空文庫

標準に対し2段階大きなサイズへ変えます。

```text
文字［＃「文字」は2段階大きな文字］を読む。
```

![実生成EPUBの表示例](assets/size-dai2.png)

注意：3段階が上限です。4以上を指定しても3段階に丸めます。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。

別形式：

```text
［＃2段階大きな文字］文字［＃大きな文字終わり］
```

別形式：

```text
［＃ここから2段階大きな文字］
文字
［＃ここで大きな文字終わり］
```

[入力原稿](reference/size-dai2.txt) ／ [設定](reference/size-dai2.toml) ／ [実生成EPUB](reference/size-dai2.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 3段階大きな文字

分類：文字サイズ ／ 由来：青空文庫

標準に対し3段階大きなサイズへ変えます。

```text
文字［＃「文字」は3段階大きな文字］を読む。
```

![実生成EPUBの表示例](assets/size-dai3.png)

注意：3段階が上限です。4以上を指定しても3段階に丸めます。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。

別形式：

```text
［＃3段階大きな文字］文字［＃大きな文字終わり］
```

別形式：

```text
［＃ここから3段階大きな文字］
文字
［＃ここで大きな文字終わり］
```

[入力原稿](reference/size-dai3.txt) ／ [設定](reference/size-dai3.toml) ／ [実生成EPUB](reference/size-dai3.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 章・見出し

### 大見出し

分類：章・見出し ／ 由来：青空文庫

本文の見出しと目次の項目になります。原稿で最上位の段階はファイル分割の基準です。

```text
朝の庭［＃「朝の庭」は大見出し］
　本文。
```

![実生成EPUBの表示例](assets/heading-o.png)

注意：後置型も行全体が見出しになります。章題と本文は別行にします。範囲型の複数行はそれぞれ見出しとして処理されるため、ひとつの目次にまとめる機能とは異なります。

別形式：

```text
［＃大見出し］朝の庭［＃大見出し終わり］
```

別形式：

```text
［＃ここから大見出し］
朝の庭
［＃ここで大見出し終わり］
```

[入力原稿](reference/heading-o.txt) ／ [設定](reference/heading-o.toml) ／ [実生成EPUB](reference/heading-o.epub)

実装：basics.rs / structure.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 同行大見出し

分類：章・見出し ／ 由来：青空文庫

本文と同じ段落内に表示する見出しです。

```text
朝の庭［＃「朝の庭」は同行大見出し］本文が続きます。
```

![実生成EPUBの表示例](assets/dogyo-o.png)

注意：通常の目次には載せません。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃同行大見出し］朝の庭［＃同行大見出し終わり］本文。
```

[入力原稿](reference/dogyo-o.txt) ／ [設定](reference/dogyo-o.toml) ／ [実生成EPUB](reference/dogyo-o.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 窓大見出し

分類：章・見出し ／ 由来：青空文庫

本文と同じ段落内に表示する見出しです。

```text
朝の庭［＃「朝の庭」は窓大見出し］本文が続きます。
```

![実生成EPUBの表示例](assets/mado-o.png)

注意：通常の目次には載せません。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃窓大見出し］朝の庭［＃窓大見出し終わり］本文。
```

[入力原稿](reference/mado-o.txt) ／ [設定](reference/mado-o.toml) ／ [実生成EPUB](reference/mado-o.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 中見出し

分類：章・見出し ／ 由来：青空文庫

本文の見出しと目次の項目になります。原稿で最上位の段階はファイル分割の基準です。

```text
朝の庭［＃「朝の庭」は中見出し］
　本文。
```

![実生成EPUBの表示例](assets/heading-naka.png)

注意：後置型も行全体が見出しになります。章題と本文は別行にします。範囲型の複数行はそれぞれ見出しとして処理されるため、ひとつの目次にまとめる機能とは異なります。

別形式：

```text
［＃中見出し］朝の庭［＃中見出し終わり］
```

別形式：

```text
［＃ここから中見出し］
朝の庭
［＃ここで中見出し終わり］
```

[入力原稿](reference/heading-naka.txt) ／ [設定](reference/heading-naka.toml) ／ [実生成EPUB](reference/heading-naka.epub)

実装：basics.rs / structure.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 同行中見出し

分類：章・見出し ／ 由来：青空文庫

本文と同じ段落内に表示する見出しです。

```text
朝の庭［＃「朝の庭」は同行中見出し］本文が続きます。
```

![実生成EPUBの表示例](assets/dogyo-naka.png)

注意：通常の目次には載せません。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃同行中見出し］朝の庭［＃同行中見出し終わり］本文。
```

[入力原稿](reference/dogyo-naka.txt) ／ [設定](reference/dogyo-naka.toml) ／ [実生成EPUB](reference/dogyo-naka.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 窓中見出し

分類：章・見出し ／ 由来：青空文庫

本文と同じ段落内に表示する見出しです。

```text
朝の庭［＃「朝の庭」は窓中見出し］本文が続きます。
```

![実生成EPUBの表示例](assets/mado-naka.png)

注意：通常の目次には載せません。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃窓中見出し］朝の庭［＃窓中見出し終わり］本文。
```

[入力原稿](reference/mado-naka.txt) ／ [設定](reference/mado-naka.toml) ／ [実生成EPUB](reference/mado-naka.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 小見出し

分類：章・見出し ／ 由来：青空文庫

本文の見出しと目次の項目になります。原稿で最上位の段階はファイル分割の基準です。

```text
朝の庭［＃「朝の庭」は小見出し］
　本文。
```

![実生成EPUBの表示例](assets/heading-ko.png)

注意：後置型も行全体が見出しになります。章題と本文は別行にします。範囲型の複数行はそれぞれ見出しとして処理されるため、ひとつの目次にまとめる機能とは異なります。

別形式：

```text
［＃小見出し］朝の庭［＃小見出し終わり］
```

別形式：

```text
［＃ここから小見出し］
朝の庭
［＃ここで小見出し終わり］
```

[入力原稿](reference/heading-ko.txt) ／ [設定](reference/heading-ko.toml) ／ [実生成EPUB](reference/heading-ko.epub)

実装：basics.rs / structure.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 同行小見出し

分類：章・見出し ／ 由来：青空文庫

本文と同じ段落内に表示する見出しです。

```text
朝の庭［＃「朝の庭」は同行小見出し］本文が続きます。
```

![実生成EPUBの表示例](assets/dogyo-ko.png)

注意：通常の目次には載せません。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃同行小見出し］朝の庭［＃同行小見出し終わり］本文。
```

[入力原稿](reference/dogyo-ko.txt) ／ [設定](reference/dogyo-ko.toml) ／ [実生成EPUB](reference/dogyo-ko.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 窓小見出し

分類：章・見出し ／ 由来：青空文庫

本文と同じ段落内に表示する見出しです。

```text
朝の庭［＃「朝の庭」は窓小見出し］本文が続きます。
```

![実生成EPUBの表示例](assets/mado-ko.png)

注意：通常の目次には載せません。同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃窓小見出し］朝の庭［＃窓小見出し終わり］本文。
```

[入力原稿](reference/mado-ko.txt) ／ [設定](reference/mado-ko.toml) ／ [実生成EPUB](reference/mado-ko.epub)

実装：basics.rs / inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 章と階層

分類：章・見出し ／ 由来：共通

新しい章を始め、題名を目次へ登録します。／で階層化します。

```text
［＃章：第一部／朝の庭］
　朝の庭を歩く。
```

![実生成EPUBの表示例](assets/chapter.png)

注意：独立行。題名は本文には表示しません。表示する題名は見出しを別に置きます。

[入力原稿](reference/chapter.txt) ／ [設定](reference/chapter.toml) ／ [実生成EPUB](reference/chapter.epub)

実装：structure.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 画像の章扉

分類：章・見出し ／ 由来：共通

画像の章扉と、続く本文を分けて作ります。

```text
［＃章扉（garden.svg）：朝の庭］
　庭を歩く。
```

![実生成EPUBの表示例](assets/chapter-image.png)

注意：画像を用意します。題名は目次用で、画像に文字を重ねる指定ではありません。

[入力原稿](reference/chapter-image.txt) ／ [設定](reference/chapter-image.toml) ／ [実生成EPUB](reference/chapter-image.epub)

実装：structure.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 改ページ

分類：章・見出し ／ 由来：青空文庫

ここで別の本文ファイルへ分けます。

```text
　前の本文。
［＃改ページ］
　次の本文。
```

![実生成EPUBの表示例](assets/page-break.png)

注意：注記は独立行。改丁・改段・改見開きも同じ改ページで、紙の左右や段組は指定しません。

[入力原稿](reference/page-break.txt) ／ [設定](reference/page-break.toml) ／ [実生成EPUB](reference/page-break.epub)

実装：convert.rs / structure.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 改丁

分類：章・見出し ／ 由来：青空文庫

ここで別の本文ファイルへ分けます。

```text
　前の本文。
［＃改丁］
　次の本文。
```

![実生成EPUBの表示例](assets/page-recto.png)

注意：注記は独立行。改丁・改段・改見開きも同じ改ページで、紙の左右や段組は指定しません。

[入力原稿](reference/page-recto.txt) ／ [設定](reference/page-recto.toml) ／ [実生成EPUB](reference/page-recto.epub)

実装：convert.rs / structure.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 改段

分類：章・見出し ／ 由来：青空文庫

ここで別の本文ファイルへ分けます。

```text
　前の本文。
［＃改段］
　次の本文。
```

![実生成EPUBの表示例](assets/page-column.png)

注意：注記は独立行。改丁・改段・改見開きも同じ改ページで、紙の左右や段組は指定しません。

[入力原稿](reference/page-column.txt) ／ [設定](reference/page-column.toml) ／ [実生成EPUB](reference/page-column.epub)

実装：convert.rs / structure.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 改見開き

分類：章・見出し ／ 由来：青空文庫

ここで別の本文ファイルへ分けます。

```text
　前の本文。
［＃改見開き］
　次の本文。
```

![実生成EPUBの表示例](assets/page-spread.png)

注意：注記は独立行。改丁・改段・改見開きも同じ改ページで、紙の左右や段組は指定しません。

[入力原稿](reference/page-spread.txt) ／ [設定](reference/page-spread.toml) ／ [実生成EPUB](reference/page-spread.epub)

実装：convert.rs / structure.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 改ページ記号 U+000C

分類：章・見出し ／ 由来：制御文字／egword

ここで別の本文ファイルへ分けます。

```text
　前の本文。
⟦改ページ記号 U+000C⟧
　次の本文。
```

![実生成EPUBの表示例](assets/form-feed.png)

注意：注記は独立行。改丁・改段・改見開きも同じ改ページで、紙の左右や段組は指定しません。

[入力原稿](reference/form-feed.txt) ／ [設定](reference/form-feed.toml) ／ [実生成EPUB](reference/form-feed.epub)

実装：convert.rs / structure.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 頁の左右中央

分類：章・見出し ／ 由来：青空文庫

指定頁の内容を中央に配置します。

```text
［＃ページの左右中央］
献辞
```

![実生成EPUBの表示例](assets/page-center.png)

注意：独立行。読書アプリにより通常位置になる場合があります。行の中央揃えとは別です。

[入力原稿](reference/page-center.txt) ／ [設定](reference/page-center.toml) ／ [実生成EPUB](reference/page-center.epub)

実装：structure.rs / default.css。変換成功・警告0件。XML・ID・参照検査済み。

### 本文の目次頁

分類：章・見出し ／ 由来：このアプリ

この位置に本文用の目次を生成します。

```text
［＃目次］
［＃改ページ］
［＃章：朝の庭］
本文。
```

![実生成EPUBの表示例](assets/toc.png)

注意：独立行。読書アプリのナビ目次や、編集用の目次欄とは別です。

[入力原稿](reference/toc.txt) ／ [設定](reference/toc.toml) ／ [実生成EPUB](reference/toc.epub)

実装：structure.rs / blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 本文終わり

分類：章・見出し ／ 由来：青空文庫

注記だけを取り除きます。

```text
物語の終わり。
［＃本文終わり］
底本：庭の記録
```

![実生成EPUBの表示例](assets/body-end.png)

注意：後ろの文章を非表示にする機能ではありません。底本情報などはそのまま表示します。

[入力原稿](reference/body-end.txt) ／ [設定](reference/body-end.toml) ／ [実生成EPUB](reference/body-end.epub)

実装：aozora.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 配置

### 一行の字下げ

分類：配置 ／ 由来：青空文庫

指定行を二字下げます。

```text
［＃２字下げ］引用の段落。
```

![実生成EPUBの表示例](assets/indent-line.png)

注意：行頭に置きます。全角空白の字下げと重ねないか確認します。

別形式：

```text
［＃天から２字下げ］引用の段落。
```

[入力原稿](reference/indent-line.txt) ／ [設定](reference/indent-line.toml) ／ [実生成EPUB](reference/indent-line.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 範囲の字下げ

分類：配置 ／ 由来：青空文庫

範囲の段落を字下げします。

```text
［＃ここから２字下げ］
引用の一行目。
引用の二行目。
［＃ここで字下げ終わり］
```

![実生成EPUBの表示例](assets/indent-block.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。

[入力原稿](reference/indent-block.txt) ／ [設定](reference/indent-block.toml) ／ [実生成EPUB](reference/indent-block.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 折り返しの字下げ

分類：配置 ／ 由来：青空文庫

一行目と折り返しの開始位置を別に指定します。

```text
［＃ここから２字下げ、折り返して３字下げ］
長い引用文を繰り返します。長い引用文を繰り返します。長い引用文を繰り返します。
［＃ここで字下げ終わり］
```

![実生成EPUBの表示例](assets/hanging.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。二つの値はどちらも天からの字数です。

別形式：

```text
［＃２字下げ、折り返して３字下げ］長い引用文。
```

[入力原稿](reference/hanging.txt) ／ [設定](reference/hanging.toml) ／ [実生成EPUB](reference/hanging.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 改行天付き

分類：配置 ／ 由来：青空文庫

一行目の字下げを0にします。

```text
［＃ここから改行天付き、折り返して２字下げ］
一行目は天付き。長い段落が折り返すと二字下がります。
［＃ここで字下げ終わり］
```

![実生成EPUBの表示例](assets/flush-hanging.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。

[入力原稿](reference/flush-hanging.txt) ／ [設定](reference/flush-hanging.toml) ／ [実生成EPUB](reference/flush-hanging.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 地付き

分類：配置 ／ 由来：青空文庫

段落を地へ寄せます。

```text
［＃地付き］庭の記録
```

![実生成EPUBの表示例](assets/ground.png)

注意：行頭に置きます。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃ここから地付き］
庭の記録
［＃ここで地付き終わり］
```

[入力原稿](reference/ground.txt) ／ [設定](reference/ground.toml) ／ [実生成EPUB](reference/ground.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 地から２字上げ

分類：配置 ／ 由来：青空文庫

地に寄せて二字上げます。

```text
［＃地から２字上げ］庭の記録
```

![実生成EPUBの表示例](assets/raise.png)

注意：行頭に置きます。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃ここから地から２字上げ］
庭の記録
［＃ここで字上げ終わり］
```

[入力原稿](reference/raise.txt) ／ [設定](reference/raise.toml) ／ [実生成EPUB](reference/raise.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 中央揃え

分類：配置 ／ 由来：共通

行の中央に揃えます。

```text
［＃中央揃え］庭の記録
```

![実生成EPUBの表示例](assets/center.png)

注意：行頭に置きます。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃ここから中央揃え］
庭の記録
［＃ここで中央揃え終わり］
```

[入力原稿](reference/center.txt) ／ [設定](reference/center.toml) ／ [実生成EPUB](reference/center.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 左揃え

分類：配置 ／ 由来：共通

行頭へ揃えます。縦書きでは天です。

```text
［＃左揃え］庭の記録
```

![実生成EPUBの表示例](assets/start.png)

注意：行頭に置きます。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃ここから左揃え］
庭の記録
［＃ここで左揃え終わり］
```

[入力原稿](reference/start.txt) ／ [設定](reference/start.toml) ／ [実生成EPUB](reference/start.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 右揃え

分類：配置 ／ 由来：共通

行末へ揃えます。縦書きでは地です。

```text
［＃右揃え］庭の記録
```

![実生成EPUBの表示例](assets/end.png)

注意：行頭に置きます。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃ここから右揃え］
庭の記録
［＃ここで右揃え終わり］
```

[入力原稿](reference/end.txt) ／ [設定](reference/end.toml) ／ [実生成EPUB](reference/end.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 両端揃え

分類：配置 ／ 由来：共通

行の両端を揃えます。

```text
［＃両端揃え］庭の記録
```

![実生成EPUBの表示例](assets/justify.png)

注意：行頭に置きます。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃ここから両端揃え］
庭の記録
［＃ここで両端揃え終わり］
```

[入力原稿](reference/justify.txt) ／ [設定](reference/justify.toml) ／ [実生成EPUB](reference/justify.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 行の後ろだけを地付き

分類：配置 ／ 由来：このアプリ

後ろの署名部分を地に寄せます。

```text
引用の本文。［＃地付き］庭野 記録
```

![実生成EPUBの表示例](assets/tail-ground.png)

注意：同じ行の途中に置きます。空きがなければ次の行へ。float非対応の読書アプリでは次の行になる場合があります。

別形式：

```text
引用の本文。［＃地から２字上げ］庭野 記録
```

[入力原稿](reference/tail-ground.txt) ／ [設定](reference/tail-ground.toml) ／ [実生成EPUB](reference/tail-ground.epub)

実装：blocks.rs / default.css。変換成功・警告0件。XML・ID・参照検査済み。

### 地付き揃え

分類：配置 ／ 由来：共通

まとまりを地へ寄せ、各行の頭は揃えます。

```text
［＃ここから地付き揃え］
庭野 記録
庭の記録室
［＃ここで地付き揃え終わり］
```

![実生成EPUBの表示例](assets/chisoroe.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。一行型は地付きとして働きます。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
［＃地付き揃え］庭野 記録
```

[入力原稿](reference/chisoroe.txt) ／ [設定](reference/chisoroe.toml) ／ [実生成EPUB](reference/chisoroe.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 字詰め

分類：配置 ／ 由来：青空文庫

行長の上限を指定します。

```text
［＃ここから２０字詰め］
この段落の一行の長さに上限を付けます。画面幅に応じて折り返します。
［＃ここで字詰め終わり］
```

![実生成EPUBの表示例](assets/measure.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。固定の一行字数を保証しません。0は実装上1へ丸めますが、1以上を指定してください。

別形式：

```text
［＃２０字詰め］この段落の行長に上限。
```

[入力原稿](reference/measure.txt) ／ [設定](reference/measure.toml) ／ [実生成EPUB](reference/measure.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 配置の組み合わせ

分類：配置 ／ 由来：青空文庫／共通の終了形

天・地の余白と行長を組み合わせます。

```text
［＃ここから２字下げ、地から２字上げ、２０字詰め］
引用文。
［＃ここで配置終わり］
```

![実生成EPUBの表示例](assets/compound.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。字下げと字上げの組合せは地寄せではありません。

別形式：

```text
［＃ここから２字下げ、地から２字上げ］
引用文。
［＃ここで字下げ終わり］
```

[入力原稿](reference/compound.txt) ／ [設定](reference/compound.toml) ／ [実生成EPUB](reference/compound.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 範囲の罫囲み

分類：配置 ／ 由来：青空文庫

複数行を囲みます。

```text
［＃ここから罫囲み］
注意事項。
次の段落。
［＃ここで罫囲み終わり］
```

![実生成EPUBの表示例](assets/box-block.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。表示位置・形は読書アプリのCSS対応とフォントに依存します。

[入力原稿](reference/box-block.txt) ／ [設定](reference/box-block.toml) ／ [実生成EPUB](reference/box-block.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 横組み

分類：配置 ／ 由来：青空文庫

縦書き本文中に横組みのまとまりを置きます。

```text
［＃ここから横組み］
Morning garden.
A quiet path.
［＃ここで横組み終わり］
```

![実生成EPUBの表示例](assets/horizontal.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。長い本文全体を横書きにする場合はwriting_modeを設定します。

[入力原稿](reference/horizontal.txt) ／ [設定](reference/horizontal.toml) ／ [実生成EPUB](reference/horizontal.epub)

実装：blocks.rs / default.css。変換成功・警告0件。XML・ID・参照検査済み。

### 区切り線：実線

分類：配置 ／ 由来：共通

線種と長さを指定した区切り線です。

```text
前の段落。
［＃区切り線、実線、１０字］
次の段落。
```

![実生成EPUBの表示例](assets/separator-0.png)

注意：独立行。長さの既定は8字です。

別形式：

```text
［＃区切り線（実線、１０字）］
```

[入力原稿](reference/separator-0.txt) ／ [設定](reference/separator-0.toml) ／ [実生成EPUB](reference/separator-0.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 区切り線：破線

分類：配置 ／ 由来：共通

線種と長さを指定した区切り線です。

```text
前の段落。
［＃区切り線、破線、１０字］
次の段落。
```

![実生成EPUBの表示例](assets/separator-1.png)

注意：独立行。長さの既定は8字です。

別形式：

```text
［＃区切り線（破線、１０字）］
```

[入力原稿](reference/separator-1.txt) ／ [設定](reference/separator-1.toml) ／ [実生成EPUB](reference/separator-1.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 区切り線：点線

分類：配置 ／ 由来：共通

線種と長さを指定した区切り線です。

```text
前の段落。
［＃区切り線、点線、１０字］
次の段落。
```

![実生成EPUBの表示例](assets/separator-2.png)

注意：独立行。長さの既定は8字です。

別形式：

```text
［＃区切り線（点線、１０字）］
```

[入力原稿](reference/separator-2.txt) ／ [設定](reference/separator-2.toml) ／ [実生成EPUB](reference/separator-2.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 区切り線：二重線

分類：配置 ／ 由来：このアプリ

線種と長さを指定した区切り線です。

```text
前の段落。
［＃区切り線、二重線、１０字］
次の段落。
```

![実生成EPUBの表示例](assets/separator-3.png)

注意：独立行。長さの既定は8字です。

別形式：

```text
［＃区切り線（二重線、１０字）］
```

[入力原稿](reference/separator-3.txt) ／ [設定](reference/separator-3.toml) ／ [実生成EPUB](reference/separator-3.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 画像

### 図版

分類：画像 ／ 由来：青空文庫

本文中に図を配置します。

```text
本文。
［＃図（garden.svg）入る］
続き。
```

![実生成EPUBの表示例](assets/figure.png)

注意：独立行。画像フォルダに実ファイルが必要です。

別形式：

```text
［＃挿絵（garden.svg）入る］
```

[入力原稿](reference/figure.txt) ／ [設定](reference/figure.toml) ／ [実生成EPUB](reference/figure.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 説明付きの図

分類：画像 ／ 由来：共通

図の下に説明を付けます。／は説明内の改行です。

```text
本文。
［＃図（garden.svg）入る：雨上がりの庭／観察の記録］
```

![実生成EPUBの表示例](assets/figure-caption.png)

注意：独立行。画像名の大文字・小文字も合わせます。

[入力原稿](reference/figure-caption.txt) ／ [設定](reference/figure-caption.toml) ／ [実生成EPUB](reference/figure-caption.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 青空文庫の寸法付き図

分類：画像 ／ 由来：青空文庫

青空文庫形式の図版を読み込みます。

```text
［＃「庭の見取り図」のキャプション付きの図（garden.svg、横320×縦240）入る］
```

![実生成EPUBの表示例](assets/figure-standard.png)

注意：寸法の数値は固定表示サイズとして使いません。読書画面に合わせます。

別形式：

```text
［＃挿絵（garden.svg、横320×縦240）入る］
```

[入力原稿](reference/figure-standard.txt) ／ [設定](reference/figure-standard.toml) ／ [実生成EPUB](reference/figure-standard.epub)

実装：aozora.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 複数行キャプション

分類：画像 ／ 由来：青空文庫

直前の図の説明として付けます。

```text
［＃図（garden.svg）入る］

［＃ここからキャプション］
雨上がりの庭
観察の記録
［＃ここでキャプション終わり］
```

![実生成EPUBの表示例](assets/caption-block.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。図との間は空行だけにします。図がなければ独立した説明になります。

別形式：

```text
［＃図（garden.svg）入る］
［＃キャプション］雨上がりの庭［＃キャプション終わり］
```

[入力原稿](reference/caption-block.txt) ／ [設定](reference/caption-block.toml) ／ [実生成EPUB](reference/caption-block.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 表紙の指定

分類：画像 ／ 由来：図版構文＋本アプリの表紙判定

表紙画像としてEPUBへ登録します。

```text
［＃図（cover.svg）入る］
［＃改ページ］
［＃章：朝の庭］
本文。
```

![実生成EPUBの表示例](assets/cover.png)

注意：画像だけの独立頁。既定のcover.に合う名前かcover_image設定を使います。

[入力原稿](reference/cover.txt) ／ [設定](reference/cover.toml) ／ [実生成EPUB](reference/cover.epub)

実装：structure.rs / epub.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 行内の小さな図

分類：画像 ／ 由来：青空文庫

行の文字と並べて小さく表示します。

```text
庭への道［＃矢印（garden.svg、横20×縦20）入る］をたどる。
```

![実生成EPUBの表示例](assets/inline-image.png)

注意：図版を一頁にする形式とは別です。元の寸法はそのまま固定しません。

[入力原稿](reference/inline-image.txt) ／ [設定](reference/inline-image.toml) ／ [実生成EPUB](reference/inline-image.epub)

実装：aozora.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 外字・特殊文字

### 画像外字

分類：外字・特殊文字 ／ 由来：共通

一文字相当の外字として画像を表示します。

```text
記号※［＃画像外字（mark.svg）：星印］を記す。
```

![実生成EPUBの表示例](assets/image-gaiji.png)

注意：実画像と説明を用意します。画像外字は本文の文字検索の対象になりません。

[入力原稿](reference/image-gaiji.txt) ／ [設定](reference/image-gaiji.toml) ／ [実生成EPUB](reference/image-gaiji.epub)

実装：aozora.rs。変換成功・警告0件。XML・ID・参照検査済み。

### Unicode外字

分類：外字・特殊文字 ／ 由来：青空文庫

Unicode符号位置の文字へ変換します。

```text
※［＃「口＋世」、U+546D］を記す。
```

![実生成EPUBの表示例](assets/gaiji-unicode.png)

注意：有効な符号位置が必要です。字形は読書アプリのフォントに依存します。

[入力原稿](reference/gaiji-unicode.txt) ／ [設定](reference/gaiji-unicode.toml) ／ [実生成EPUB](reference/gaiji-unicode.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### JIS面区点の外字

分類：外字・特殊文字 ／ 由来：青空文庫

JIS X 0213対応表の文字へ変換します。

```text
※［＃「日／咅」、第3水準1-85-25］を記す。
```

![実生成EPUBの表示例](assets/gaiji-jis.png)

注意：予約位置や対応表にない位置は〓と警告になります。

別形式：

```text
※［＃「日／咅」、１－８５－２５］
```

[入力原稿](reference/gaiji-jis.txt) ／ [設定](reference/gaiji-jis.toml) ／ [実生成EPUB](reference/gaiji-jis.epub)

実装：inline.rs / jisx0213.rs。変換成功・警告0件。XML・ID・参照検査済み。

### くの字点

分類：外字・特殊文字 ／ 由来：青空文庫

／＼を〳〵、／″＼を〴〵へ変換します。

```text
いろ／＼と、ぶら／″＼歩く。
```

![実生成EPUBの表示例](assets/iteration.png)

注意：濁点付きは二重プライムの″です。フォントにより字形が異なります。

[入力原稿](reference/iteration.txt) ／ [設定](reference/iteration.toml) ／ [実生成EPUB](reference/iteration.epub)

実装：aozora.rs。変換成功・警告0件。XML・ID・参照検査済み。

### アクセント分解

分類：外字・特殊文字 ／ 由来：青空文庫

分かる半角の組合せをアクセント付き文字へ変換します。

```text
〔cafe'〕で〔Ma:dchen〕を読む。
```

![実生成EPUBの表示例](assets/accent.png)

注意：〔〕内が半角で、対応する組合せを含む場合に変換します。不明な組合せだけなら括弧ごと残します。

別形式：

```text
〔oe&uvre〕
```

[入力原稿](reference/accent.txt) ／ [設定](reference/accent.toml) ／ [実生成EPUB](reference/accent.epub)

実装：aozora.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 漢文・割注

### 返り点

分類：漢文・割注 ／ 由来：青空文庫

文字の脇に返り点を表示します。

```text
学［＃レ］而時習［＃二］之［＃一］。
```

![実生成EPUBの表示例](assets/kaeriten.png)

注意：レ、一二三四、上中下、甲乙丙丁、天地人と、それらにレを組み合わせた形です。表示位置・形は読書アプリのCSS対応とフォントに依存します。

別形式：

```text
字［＃上レ］
```

[入力原稿](reference/kaeriten.txt) ／ [設定](reference/kaeriten.toml) ／ [実生成EPUB](reference/kaeriten.epub)

実装：aozora.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 訓点送り仮名

分類：漢文・割注 ／ 由来：青空文庫

文字の脇に小さく送り仮名を表示します。

```text
習［＃（フ）］。
```

![実生成EPUBの表示例](assets/okurigana.png)

注意：括弧は全角です。表示位置・形は読書アプリのCSS対応とフォントに依存します。

[入力原稿](reference/okurigana.txt) ／ [設定](reference/okurigana.toml) ／ [実生成EPUB](reference/okurigana.epub)

実装：aozora.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 割注と折り位置

分類：漢文・割注 ／ 由来：青空文庫

本文中に小さな二行組みを置きます。

```text
本文［＃割り注］右の行［＃改行］左の行［＃割り注終わり］を読む。
```

![実生成EPUBの表示例](assets/warichu.png)

注意：同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。改行を省くと文字数で半分に分けます。長い注は脚注等に分けます。

別形式：

```text
本文［＃割り注］短い補足説明［＃割り注終わり］。
```

[入力原稿](reference/warichu.txt) ／ [設定](reference/warichu.toml) ／ [実生成EPUB](reference/warichu.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 校訂

### 底本との相違を記録

分類：校訂 ／ 由来：青空文庫

訂正後の本文を残し、校訂注記だけを除きます。

```text
訂正後［＃「訂正後」は底本では「訂正前」］。
```

![実生成EPUBの表示例](assets/correction.png)

注意：注記の文字は完成EPUBに表示しません。読者に見せる説明は脚注等にします。

[入力原稿](reference/correction.txt) ／ [設定](reference/correction.toml) ／ [実生成EPUB](reference/correction.epub)

実装：aozora.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 非表示のママ

分類：校訂 ／ 由来：青空文庫

本文をそのまま残し、ママの記録は表示しません。

```text
原文［＃「原文」はママ］。
```

![実生成EPUBの表示例](assets/mama.png)

注意：脇にママを表示する『注記』の形式とは異なります。

[入力原稿](reference/mama.txt) ／ [設定](reference/mama.toml) ／ [実生成EPUB](reference/mama.epub)

実装：aozora.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 脚注・文末注

### egword形式の脚注

分類：脚注・文末注 ／ 由来：egword

本文と注を相互にリンクします。

```text
本文※1を読む。
※1 注の本文。
続きの段落。
```

![実生成EPUBの表示例](assets/footnote-egword.png)

注意：注本文の前に空白。注が始まると後続行は注の続きです。書式設定を実原稿に合わせ、ページごとの振り直しは使いません。

[入力原稿](reference/footnote-egword.txt) ／ [設定](reference/footnote-egword.toml) ／ [実生成EPUB](reference/footnote-egword.epub)

実装：notes.rs / context.rs。変換成功・警告0件。XML・ID・参照検査済み。

### egword形式の文末注

分類：脚注・文末注 ／ 由来：egword

本文と注を相互にリンクします。

```text
本文[1]を読む。
[1] 注の本文。
続きの段落。
```

![実生成EPUBの表示例](assets/endnote-egword.png)

注意：注本文の前に空白。注が始まると後続行は注の続きです。書式設定を実原稿に合わせ、ページごとの振り直しは使いません。

[入力原稿](reference/endnote-egword.txt) ／ [設定](reference/endnote-egword.toml) ／ [実生成EPUB](reference/endnote-egword.epub)

実装：notes.rs / context.rs。変換成功・警告0件。XML・ID・参照検査済み。

### IDで結ぶ脚注

分類：脚注・文末注 ／ 由来：共通

IDで本文と注を結び、最初の参照順に番号を付けます。

```text
本文［＃注参照：n001］を読む。
［＃ここから脚注：n001］
注の本文。
［＃ここで脚注終わり］
```

![実生成EPUBの表示例](assets/footnote-id.png)

注意：IDは半角英数字・_・-の1〜64字。本全体で一意にし、定義は原稿の頁をまたがず閉じます。既存のegword形式の注と混在すると、系統ごとの最大番号の続きになります。

[入力原稿](reference/footnote-id.txt) ／ [設定](reference/footnote-id.toml) ／ [実生成EPUB](reference/footnote-id.epub)

実装：explicit_notes.rs。変換成功・警告0件。XML・ID・参照検査済み。

### IDで結ぶ文末注

分類：脚注・文末注 ／ 由来：共通

IDで本文と注を結び、最初の参照順に番号を付けます。

```text
本文［＃注参照：n001］を読む。
［＃ここから文末注：n001］
注の本文。
［＃ここで文末注終わり］
```

![実生成EPUBの表示例](assets/endnote-id.png)

注意：IDは半角英数字・_・-の1〜64字。本全体で一意にし、定義は原稿の頁をまたがず閉じます。既存のegword形式の注と混在すると、系統ごとの最大番号の続きになります。

[入力原稿](reference/endnote-id.txt) ／ [設定](reference/endnote-id.toml) ／ [実生成EPUB](reference/endnote-id.epub)

実装：explicit_notes.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 注番号書式：※1

分類：脚注・文末注 ／ 由来：egword／設定

設定で指定した書式を脚注として読みます。

```text
本文※1。
※1 注の本文。
```

設定：

```toml
[notes.footnote]
format = "※1"
[notes.endnote]
format = "none"
```

![実生成EPUBの表示例](assets/note-format-0.png)

注意：脚注と文末注は異なる書式にします。＊は入力の*も読みます。無効はnoneです。

[入力原稿](reference/note-format-0.txt) ／ [設定](reference/note-format-0.toml) ／ [実生成EPUB](reference/note-format-0.epub)

実装：context.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 注番号書式：＊1

分類：脚注・文末注 ／ 由来：egword／設定

設定で指定した書式を脚注として読みます。

```text
本文＊1。
＊1 注の本文。
```

設定：

```toml
[notes.footnote]
format = "＊1"
[notes.endnote]
format = "none"
```

![実生成EPUBの表示例](assets/note-format-1.png)

注意：脚注と文末注は異なる書式にします。＊は入力の*も読みます。無効はnoneです。

[入力原稿](reference/note-format-1.txt) ／ [設定](reference/note-format-1.toml) ／ [実生成EPUB](reference/note-format-1.epub)

実装：context.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 注番号書式：注1

分類：脚注・文末注 ／ 由来：egword／設定

設定で指定した書式を脚注として読みます。

```text
本文注1。
注1 注の本文。
```

設定：

```toml
[notes.footnote]
format = "注1"
[notes.endnote]
format = "none"
```

![実生成EPUBの表示例](assets/note-format-2.png)

注意：脚注と文末注は異なる書式にします。＊は入力の*も読みます。無効はnoneです。

[入力原稿](reference/note-format-2.txt) ／ [設定](reference/note-format-2.toml) ／ [実生成EPUB](reference/note-format-2.epub)

実装：context.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 注番号書式：[1]

分類：脚注・文末注 ／ 由来：egword／設定

設定で指定した書式を脚注として読みます。

```text
本文[1]。
[1] 注の本文。
```

設定：

```toml
[notes.footnote]
format = "[1]"
[notes.endnote]
format = "none"
```

![実生成EPUBの表示例](assets/note-format-3.png)

注意：脚注と文末注は異なる書式にします。＊は入力の*も読みます。無効はnoneです。

[入力原稿](reference/note-format-3.txt) ／ [設定](reference/note-format-3.toml) ／ [実生成EPUB](reference/note-format-3.epub)

実装：context.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 注番号書式：1]

分類：脚注・文末注 ／ 由来：egword／設定

設定で指定した書式を脚注として読みます。

```text
本文1]。
1] 注の本文。
```

設定：

```toml
[notes.footnote]
format = "1]"
[notes.endnote]
format = "none"
```

![実生成EPUBの表示例](assets/note-format-4.png)

注意：脚注と文末注は異なる書式にします。＊は入力の*も読みます。無効はnoneです。

[入力原稿](reference/note-format-4.txt) ／ [設定](reference/note-format-4.toml) ／ [実生成EPUB](reference/note-format-4.epub)

実装：context.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 注の先頭の傍点

分類：脚注・文末注 ／ 由来：egword

注番号分が余分に出力された傍点を補正します。

```text
本文[8]。
[8] ほら《﹅﹅﹅﹅﹅﹅》話
```

![実生成EPUBの表示例](assets/note-initial-dots.png)

注意：0.7.0以降。既知の字数条件に一致する場合の補正です。すべての点数の誤りを自動修正するものではありません。

[入力原稿](reference/note-initial-dots.txt) ／ [設定](reference/note-initial-dots.toml) ／ [実生成EPUB](reference/note-initial-dots.epub)

実装：dots.rs / notes.rs。変換成功・警告0件。XML・ID・参照検査済み。


## リスト・表

### 箇条書き

分類：リスト・表 ／ 由来：共通

一行を一つの項目として表示します。

```text
［＃ここから箇条書き］
原稿を保存
画像を確認
［＃ここで箇条書き終わり］
```

![実生成EPUBの表示例](assets/list.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。番号や記号を手入力すると重複します。範囲の入れ子のリストは想定しません。

[入力原稿](reference/list.txt) ／ [設定](reference/list.toml) ／ [実生成EPUB](reference/list.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 番号付きリスト

分類：リスト・表 ／ 由来：共通

一行を一つの項目として表示します。

```text
［＃ここから番号付きリスト］
原稿を保存
画像を確認
［＃ここで番号付きリスト終わり］
```

![実生成EPUBの表示例](assets/list-ordered.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。番号や記号を手入力すると重複します。範囲の入れ子のリストは想定しません。

[入力原稿](reference/list-ordered.txt) ／ [設定](reference/list-ordered.toml) ／ [実生成EPUB](reference/list-ordered.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 表

分類：リスト・表 ／ 由来：共通

タブで区切った列を横組みの表にします。

```text
［＃ここから表］
項目	内容
観察日	十二月
［＃ここで表終わり］
```

![実生成EPUBの表示例](assets/table.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。例の列間は実際のタブ。全行の列数を揃え、スペースで代用しません。セル結合の指定はありません。

[入力原稿](reference/table.txt) ／ [設定](reference/table.toml) ／ [実生成EPUB](reference/table.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 表（先頭行は見出し）

分類：リスト・表 ／ 由来：共通

タブで区切った列を横組みの表にします。

```text
［＃ここから表、先頭行は見出し］
項目	内容
観察日	十二月
［＃ここで表終わり］
```

![実生成EPUBの表示例](assets/table-header.png)

注意：開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。例の列間は実際のタブ。全行の列数を揃え、スペースで代用しません。セル結合の指定はありません。

[入力原稿](reference/table-header.txt) ／ [設定](reference/table-header.toml) ／ [実生成EPUB](reference/table-header.epub)

実装：blocks.rs。変換成功・警告0件。XML・ID・参照検査済み。


## リンク

### 内部参照と参照先

分類：リンク ／ 由来：共通

本文から別の位置へリンクします。

```text
詳しくは［＃参照（garden）：庭の説明］。
［＃改ページ］
［＃参照先：garden］
庭の説明。
```

![実生成EPUBの表示例](assets/reference.png)

注意：参照先は独立行。IDは半角英数字・_・-の1〜64字で一意にします。表示文字列の中に注記を入れても、装飾として再解釈しません。

[入力原稿](reference/reference.txt) ／ [設定](reference/reference.toml) ／ [実生成EPUB](reference/reference.epub)

実装：inline.rs / structure.rs。変換成功・警告0件。XML・ID・参照検査済み。

### 外部リンク

分類：リンク ／ 由来：共通

指定した表示名でWebへリンクします。

```text
［＃外部リンク（https://example.org/）：参考資料］を読む。
```

![実生成EPUBの表示例](assets/external-link.png)

注意：http://またはhttps://で始まる半角URLを使います。通信の可否は端末に依存します。

[入力原稿](reference/external-link.txt) ／ [設定](reference/external-link.toml) ／ [実生成EPUB](reference/external-link.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### URLの自動リンク

分類：リンク ／ 由来：このアプリ

本文のURLを自動でリンクします。

```text
https://example.org/ を参照。
```

![実生成EPUBの表示例](assets/autolink.png)

注意：TOMLのautolinkで対象を選択。[]で無効。ASCII中心の検出なので、すべてのURL表記を保証しません。

[入力原稿](reference/autolink.txt) ／ [設定](reference/autolink.toml) ／ [実生成EPUB](reference/autolink.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### メールの自動リンク

分類：リンク ／ 由来：このアプリ

本文のメールアドレスへリンクを付けます。

```text
garden@example.org へ連絡。
```

![実生成EPUBの表示例](assets/autolink-mail.png)

注意：同じ連続テキスト部分にURLのリンクが生成されると、メールにはリンクが付かない制限があります。必要なら別の段落に分けます。

[入力原稿](reference/autolink-mail.txt) ／ [設定](reference/autolink-mail.toml) ／ [実生成EPUB](reference/autolink-mail.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。

### Xアカウントの自動リンク

分類：リンク ／ 由来：このアプリ

X：@nameの形式をアカウントへのリンクにします。

```text
X：@garden_record を参照。
```

設定：

```toml
autolink = ["url", "mail", "x"]
```

![実生成EPUBの表示例](assets/autolink-x.png)

注意：既定では無効。autolinkにxを追加します。@だけの表記全般を検出する機能ではありません。

[入力原稿](reference/autolink-x.txt) ／ [設定](reference/autolink-x.toml) ／ [実生成EPUB](reference/autolink-x.epub)

実装：inline.rs。変換成功・警告0件。XML・ID・参照検査済み。


## 警告例

### 知らない注記

分類：警告例 ／ 由来：警告例

未知の注記を取り除いて警告します。

```text
本文［＃未定義の装飾］。
```

![実生成EPUBの表示例](assets/bad-unknown.png)

注意：すべての青空文庫注記への完全対応を保証するものではありません。

[入力原稿](reference/bad-unknown.txt) ／ [設定](reference/bad-unknown.toml) ／ [実生成EPUB](reference/bad-unknown.epub)

実装：inline.rs。警告を確認した例。XML・ID・参照検査済み。

### 解決できない外字

分類：警告例 ／ 由来：警告例

〓へ置き換え、警告します。

```text
※［＃「不明な字」、第4水準2-94-94］。
```

![実生成EPUBの表示例](assets/bad-gaiji.png)

注意：Unicodeの有効な符号位置か、実在するJIS対応位置を指定します。

[入力原稿](reference/bad-gaiji.txt) ／ [設定](reference/bad-gaiji.toml) ／ [実生成EPUB](reference/bad-gaiji.epub)

実装：inline.rs / jisx0213.rs。警告を確認した例。XML・ID・参照検査済み。

### 範囲がないかなのルビ

分類：警告例 ／ 由来：警告例

ルビにせず《ガーリック》を本文へ残して警告します。

```text
にんにく《ガーリック》。
```

![実生成EPUBの表示例](assets/bad-ruby.png)

注意：｜にんにく《ガーリック》のように修正します。

[入力原稿](reference/bad-ruby.txt) ／ [設定](reference/bad-ruby.toml) ／ [実生成EPUB](reference/bad-ruby.epub)

実装：inline.rs。警告を確認した例。XML・ID・参照検査済み。

### 表の列数が不一致

分類：警告例 ／ 由来：警告例

表を作らず、段落へ戻して警告します。

```text
［＃ここから表］
a	b
c
［＃ここで表終わり］
```

![実生成EPUBの表示例](assets/bad-table.png)

注意：実際のタブ数を確認し、全行の列数を揃えます。

[入力原稿](reference/bad-table.txt) ／ [設定](reference/bad-table.toml) ／ [実生成EPUB](reference/bad-table.epub)

実装：blocks.rs。警告を確認した例。XML・ID・参照検査済み。

### ID参照の定義がない

分類：警告例 ／ 由来：警告例

参照を取り除いて警告します。

```text
本文［＃注参照：missing］。
```

![実生成EPUBの表示例](assets/bad-note.png)

注意：同じIDの脚注または文末注の定義を置きます。

[入力原稿](reference/bad-note.txt) ／ [設定](reference/bad-note.toml) ／ [実生成EPUB](reference/bad-note.epub)

実装：explicit_notes.rs。警告を確認した例。XML・ID・参照検査済み。

### 画像が見つからない

分類：警告例 ／ 由来：警告例

図版未着の表示と警告を出します。

```text
本文。
［＃図（missing.png）入る］
```

![実生成EPUBの表示例](assets/bad-image.png)

注意：画像選択とファイル名を確認します。

[入力原稿](reference/bad-image.txt) ／ [設定](reference/bad-image.toml) ／ [実生成EPUB](reference/bad-image.epub)

実装：blocks.rs。警告を確認した例。XML・ID・参照検査済み。

