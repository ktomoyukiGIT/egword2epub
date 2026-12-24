"""注記リファレンスの編集データ。例は実際のCLIで変換して照合する。"""
CASES = []


def add(id, category, title, text, effect, caution, source, needle, variants=(), origin="青空文庫", config="", page="p001.xhtml", warnings=False):
    CASES.append(dict(id=id, category=category, title=title, text=text, effect=effect,
                      caution=caution, source=source, needle=needle, variants=list(variants),
                      origin=origin, config=config, page=page, warnings=warnings))


INLINE = "同じ行で開始・終了を対応させます。後置型は注記より前の同じ行を後ろから探します。"
BLOCK = "開始・終了はそれぞれ独立行。改ページや章分割をまたがず、入れ子は内側から閉じます。"
VIEW = "表示位置・形は読書アプリのCSS対応とフォントに依存します。"

add("ruby-explicit", "ルビ", "範囲を明示するルビ", "｜取り扱い《とりあつかい》を読む。", "指定した範囲に読みを付けます。", "全角｜を使います。かな・英字・混じり語や、漢字の途中から付ける場合に必要です。", "inline.rs", "<ruby>取り扱い<rt>とりあつかい</rt></ruby>", ["｜にんにく《ガーリック》"])
add("ruby-implicit", "ルビ", "開始記号を省略するルビ", "紫陽花《あじさい》を見る。", "直前の連続した漢字へルビを付けます。", "意図より長い漢字列へ付く場合は｜で範囲を示します。", "inline.rs", "<ruby>紫陽花<rt>あじさい</rt></ruby>")
for id, left, kind in [("ruby-postfix", False, "ルビ"), ("ruby-left", True, "ルビ"), ("ruby-note", False, "注記"), ("ruby-note-left", True, "注記")]:
    target, rt = ("青空", "あおぞら") if kind == "ルビ" else ("誤字", "ママ")
    add(id, "ルビ", ("左に" if left else "後置の") + kind, f'{target}［＃「{target}」{"の左" if left else ""}に「{rt}」の{kind}］。', "対象文字の脇へ読み、または小さな注記を表示します。", INLINE + ("左は横書きでは下です。" if left else "") + VIEW, "inline.rs", f"<rt>{rt}</rt>")
add("periodical", "ルビ", "《》を文字として表示", "《《庭の記録》》を読む。", "二重の括弧を一重の《庭の記録》に変換します。", "漢字の直後の一重《》はルビになり得ます。", "inline.rs", "《庭の記録》", origin="共通")
add("egword-dots", "傍点", "egwordが出力する傍点", "たしか《﹅﹅﹅》な記録。", "点の数だけ直前の文字へ傍点を付けます。", "﹅は通常の点や読点とは別の文字です。点数と対象を照合してください。", "inline.rs", 'class="bouten">たしか', ["｜たしか《﹅》"], origin="egword／このアプリ")

decorations = [("傍点","bouten"),("白ゴマ傍点","bouten-wsesame"),("丸傍点","bouten-circle"),("白丸傍点","bouten-wcircle"),("黒三角傍点","bouten-triangle"),("白三角傍点","bouten-wtriangle"),("二重丸傍点","bouten-dcircle"),("蛇の目傍点","bouten-janome"),("ばつ傍点","bouten-x"),("傍線","bosen"),("二重傍線","bosen-double"),("鎖線","bosen-dotted"),("破線","bosen-dashed"),("波線","bosen-wave"),("太字","bold"),("斜体","italic"),("縦中横","tcy"),("罫囲み","kakomi"),("上付き小文字","sup"),("下付き小文字","sub"),("行右小書き","sup"),("行左小書き","sub")]
for i, (name, cls) in enumerate(decorations):
    cat = "傍点" if "傍点" in name else "傍線" if name in [n for n,c in decorations[9:14]] else "文字装飾"
    target = "12" if name == "縦中横" else "庭の記録"
    add(f"decoration-{i:02}", cat, name, f'{target}［＃「{target}」に{name}］を読む。', f"対象を{name}として表示します。", INLINE + VIEW, "basics.rs / inline.rs", f'class="{cls}"', [f"［＃{name}］{target}［＃{name}終わり］"])
    if i < 14:
        add(f"left-{i:02}", cat, "左に" + name, f'庭の記録［＃「庭の記録」の左に{name}］。', "縦書きでは左側、横書きでは下側に付けます。", INLINE + VIEW, "inline.rs", f'class="{cls} left"', [f"［＃左に{name}］庭の記録［＃左に{name}終わり］"])

for kind, cls in [("小さな", "sho"), ("大きな", "dai")]:
    for n in range(1,4):
        name=f"{n}段階{kind}文字"
        add(f"size-{cls}{n}", "文字サイズ", name, f'文字［＃「文字」は{name}］を読む。', f"標準に対し{n}段階{kind}サイズへ変えます。", "3段階が上限です。4以上を指定しても3段階に丸めます。" + INLINE, "basics.rs / inline.rs", f'class="{cls}{n}"', [f"［＃{name}］文字［＃{kind}文字終わり］", f"［＃ここから{name}］\n文字\n［＃ここで{kind}文字終わり］"])

for level, num, cls in [("大",1,"o"),("中",2,"naka"),("小",3,"ko")]:
    add(f"heading-{cls}", "章・見出し", level+"見出し", f'朝の庭［＃「朝の庭」は{level}見出し］\n　本文。', "本文の見出しと目次の項目になります。原稿で最上位の段階はファイル分割の基準です。", "後置型も行全体が見出しになります。章題と本文は別行にします。範囲型の複数行はそれぞれ見出しとして処理されるため、ひとつの目次にまとめる機能とは異なります。", "basics.rs / structure.rs", f"<h{num+1} ", [f"［＃{level}見出し］朝の庭［＃{level}見出し終わり］",f"［＃ここから{level}見出し］\n朝の庭\n［＃ここで{level}見出し終わり］"])
    for type, css in [("同行","dogyo"),("窓","mado")]:
        name=type+level+"見出し"
        add(f"{css}-{cls}", "章・見出し", name, f'朝の庭［＃「朝の庭」は{name}］本文が続きます。', "本文と同じ段落内に表示する見出しです。", "通常の目次には載せません。" + INLINE + VIEW, "basics.rs / inline.rs", f'class="{css} {css}-{cls}"', [f"［＃{name}］朝の庭［＃{name}終わり］本文。"])
add("chapter", "章・見出し", "章と階層", "［＃章：第一部／朝の庭］\n　朝の庭を歩く。", "新しい章を始め、題名を目次へ登録します。／で階層化します。", "独立行。題名は本文には表示しません。表示する題名は見出しを別に置きます。", "structure.rs", "朝の庭", origin="共通")
add("chapter-image", "章・見出し", "画像の章扉", "［＃章扉（garden.svg）：朝の庭］\n　庭を歩く。", "画像の章扉と、続く本文を分けて作ります。", "画像を用意します。題名は目次用で、画像に文字を重ねる指定ではありません。", "structure.rs", "images/garden.svg", origin="共通")
for id, mark in [("page-break", "［＃改ページ］"),("page-recto","［＃改丁］"),("page-column","［＃改段］"),("page-spread","［＃改見開き］"),("form-feed","\f")]:
    add(id,"章・見出し", "改ページ記号 U+000C" if id=="form-feed" else mark[2:-1],f"　前の本文。\n{mark}\n　次の本文。", "ここで別の本文ファイルへ分けます。", "注記は独立行。改丁・改段・改見開きも同じ改ページで、紙の左右や段組は指定しません。", "convert.rs / structure.rs", "次の本文", page="p002.xhtml", origin="制御文字／egword" if id=="form-feed" else "青空文庫")
add("page-center","章・見出し","頁の左右中央","［＃ページの左右中央］\n献辞", "指定頁の内容を中央に配置します。", "独立行。読書アプリにより通常位置になる場合があります。行の中央揃えとは別です。", "structure.rs / default.css", 'class="center"')
add("toc","章・見出し","本文の目次頁","［＃目次］\n［＃改ページ］\n［＃章：朝の庭］\n本文。", "この位置に本文用の目次を生成します。", "独立行。読書アプリのナビ目次や、編集用の目次欄とは別です。", "structure.rs / blocks.rs", "朝の庭", origin="このアプリ")
add("body-end","章・見出し","本文終わり","物語の終わり。\n［＃本文終わり］\n底本：庭の記録", "注記だけを取り除きます。", "後ろの文章を非表示にする機能ではありません。底本情報などはそのまま表示します。", "aozora.rs", "底本：庭の記録")

add("indent-line","配置","一行の字下げ","［＃２字下げ］引用の段落。", "指定行を二字下げます。", "行頭に置きます。全角空白の字下げと重ねないか確認します。", "blocks.rs", "margin-top:2em",["［＃天から２字下げ］引用の段落。"])
add("indent-block","配置","範囲の字下げ","［＃ここから２字下げ］\n引用の一行目。\n引用の二行目。\n［＃ここで字下げ終わり］", "範囲の段落を字下げします。", BLOCK,"blocks.rs","margin-top:2em")
add("hanging","配置","折り返しの字下げ","［＃ここから２字下げ、折り返して３字下げ］\n長い引用文を繰り返します。長い引用文を繰り返します。長い引用文を繰り返します。\n［＃ここで字下げ終わり］", "一行目と折り返しの開始位置を別に指定します。", BLOCK + "二つの値はどちらも天からの字数です。", "blocks.rs", "text-indent:-1em",["［＃２字下げ、折り返して３字下げ］長い引用文。"])
add("flush-hanging","配置","改行天付き","［＃ここから改行天付き、折り返して２字下げ］\n一行目は天付き。長い段落が折り返すと二字下がります。\n［＃ここで字下げ終わり］", "一行目の字下げを0にします。",BLOCK,"blocks.rs","text-indent:-2em")
for id, name, effect in [("ground","地付き","段落を地へ寄せます。"),("raise","地から２字上げ","地に寄せて二字上げます。"),("center","中央揃え","行の中央に揃えます。"),("start","左揃え","行頭へ揃えます。縦書きでは天です。"),("end","右揃え","行末へ揃えます。縦書きでは地です。"),("justify","両端揃え","行の両端を揃えます。")]:
    end="字上げ" if id=="raise" else name
    needle={"ground":"text-align:end","raise":"margin-bottom:2em","center":"text-align:center","start":"text-align:start","end":"text-align:end","justify":"text-align:justify"}[id]
    add(id,"配置",name,f"［＃{name}］庭の記録",effect,"行頭に置きます。" + VIEW,"blocks.rs",needle,[f"［＃ここから{name}］\n庭の記録\n［＃ここで{end}終わり］"],origin="青空文庫" if id in ["ground","raise"] else "共通")
add("tail-ground","配置","行の後ろだけを地付き","引用の本文。［＃地付き］庭野 記録", "後ろの署名部分を地に寄せます。", "同じ行の途中に置きます。空きがなければ次の行へ。float非対応の読書アプリでは次の行になる場合があります。", "blocks.rs / default.css",'class="chi-end"',["引用の本文。［＃地から２字上げ］庭野 記録"],origin="このアプリ")
add("chisoroe","配置","地付き揃え","［＃ここから地付き揃え］\n庭野 記録\n庭の記録室\n［＃ここで地付き揃え終わり］", "まとまりを地へ寄せ、各行の頭は揃えます。", BLOCK + "一行型は地付きとして働きます。" + VIEW, "blocks.rs",'class="chisoroe"',["［＃地付き揃え］庭野 記録"],origin="共通")
add("measure","配置","字詰め","［＃ここから２０字詰め］\nこの段落の一行の長さに上限を付けます。画面幅に応じて折り返します。\n［＃ここで字詰め終わり］", "行長の上限を指定します。",BLOCK + "固定の一行字数を保証しません。0は実装上1へ丸めますが、1以上を指定してください。", "blocks.rs","max-height:20em",["［＃２０字詰め］この段落の行長に上限。"])
add("compound","配置","配置の組み合わせ","［＃ここから２字下げ、地から２字上げ、２０字詰め］\n引用文。\n［＃ここで配置終わり］", "天・地の余白と行長を組み合わせます。", BLOCK + "字下げと字上げの組合せは地寄せではありません。", "blocks.rs","margin-bottom:2em",["［＃ここから２字下げ、地から２字上げ］\n引用文。\n［＃ここで字下げ終わり］"],origin="青空文庫／共通の終了形")
add("box-block","配置","範囲の罫囲み","［＃ここから罫囲み］\n注意事項。\n次の段落。\n［＃ここで罫囲み終わり］", "複数行を囲みます。",BLOCK + VIEW,"blocks.rs",'<div class="kakomi">')
add("horizontal","配置","横組み","［＃ここから横組み］\nMorning garden.\nA quiet path.\n［＃ここで横組み終わり］", "縦書き本文中に横組みのまとまりを置きます。", BLOCK + "長い本文全体を横書きにする場合はwriting_modeを設定します。", "blocks.rs / default.css",'class="yoko"')
for i,(name,css) in enumerate([("実線","solid"),("破線","dashed"),("点線","dotted"),("二重線","double")]):
    add(f"separator-{i}","配置","区切り線："+name,f"前の段落。\n［＃区切り線、{name}、１０字］\n次の段落。", "線種と長さを指定した区切り線です。", "独立行。長さの既定は8字です。", "blocks.rs",f"{css} currentColor",[f"［＃区切り線（{name}、１０字）］"],origin="このアプリ" if i==3 else "共通")

add("figure","画像","図版","本文。\n［＃図（garden.svg）入る］\n続き。", "本文中に図を配置します。", "独立行。画像フォルダに実ファイルが必要です。", "blocks.rs", "images/garden.svg",["［＃挿絵（garden.svg）入る］"])
add("figure-caption","画像","説明付きの図","本文。\n［＃図（garden.svg）入る：雨上がりの庭／観察の記録］", "図の下に説明を付けます。／は説明内の改行です。", "独立行。画像名の大文字・小文字も合わせます。", "blocks.rs", "<figcaption>",origin="共通")
add("figure-standard","画像","青空文庫の寸法付き図","［＃「庭の見取り図」のキャプション付きの図（garden.svg、横320×縦240）入る］", "青空文庫形式の図版を読み込みます。", "寸法の数値は固定表示サイズとして使いません。読書画面に合わせます。", "aozora.rs","<figcaption>庭の見取り図</figcaption>",["［＃挿絵（garden.svg、横320×縦240）入る］"])
add("caption-block","画像","複数行キャプション","［＃図（garden.svg）入る］\n\n［＃ここからキャプション］\n雨上がりの庭\n観察の記録\n［＃ここでキャプション終わり］", "直前の図の説明として付けます。",BLOCK + "図との間は空行だけにします。図がなければ独立した説明になります。", "blocks.rs","雨上がりの庭<br/>",["［＃図（garden.svg）入る］\n［＃キャプション］雨上がりの庭［＃キャプション終わり］"])
add("cover","画像","表紙の指定","［＃図（cover.svg）入る］\n［＃改ページ］\n［＃章：朝の庭］\n本文。", "表紙画像としてEPUBへ登録します。", "画像だけの独立頁。既定のcover.に合う名前かcover_image設定を使います。", "structure.rs / epub.rs", "cover.svg",page="cover.xhtml",origin="図版構文＋本アプリの表紙判定")
add("inline-image","画像","行内の小さな図","庭への道［＃矢印（garden.svg、横20×縦20）入る］をたどる。", "行の文字と並べて小さく表示します。", "図版を一頁にする形式とは別です。元の寸法はそのまま固定しません。", "aozora.rs",'class="inline-fig"')
add("image-gaiji","外字・特殊文字","画像外字","記号※［＃画像外字（mark.svg）：星印］を記す。", "一文字相当の外字として画像を表示します。", "実画像と説明を用意します。画像外字は本文の文字検索の対象になりません。", "aozora.rs",'class="gaiji"',origin="共通")
add("gaiji-unicode","外字・特殊文字","Unicode外字","※［＃「口＋世」、U+546D］を記す。", "Unicode符号位置の文字へ変換します。", "有効な符号位置が必要です。字形は読書アプリのフォントに依存します。", "inline.rs","呭")
add("gaiji-jis","外字・特殊文字","JIS面区点の外字","※［＃「日／咅」、第3水準1-85-25］を記す。", "JIS X 0213対応表の文字へ変換します。", "予約位置や対応表にない位置は〓と警告になります。", "inline.rs / jisx0213.rs","晌",["※［＃「日／咅」、１－８５－２５］"])
add("iteration","外字・特殊文字","くの字点","いろ／＼と、ぶら／″＼歩く。", "／＼を〳〵、／″＼を〴〵へ変換します。", "濁点付きは二重プライムの″です。フォントにより字形が異なります。", "aozora.rs","いろ〳〵と、ぶら〴〵")
add("accent","外字・特殊文字","アクセント分解","〔cafe'〕で〔Ma:dchen〕を読む。", "分かる半角の組合せをアクセント付き文字へ変換します。", "〔〕内が半角で、対応する組合せを含む場合に変換します。不明な組合せだけなら括弧ごと残します。", "aozora.rs","caféでMädchen",["〔oe&uvre〕"])
add("kaeriten","漢文・割注","返り点","学［＃レ］而時習［＃二］之［＃一］。", "文字の脇に返り点を表示します。", "レ、一二三四、上中下、甲乙丙丁、天地人と、それらにレを組み合わせた形です。" + VIEW, "aozora.rs",'class="kaeriten"',["字［＃上レ］"])
add("okurigana","漢文・割注","訓点送り仮名","習［＃（フ）］。", "文字の脇に小さく送り仮名を表示します。", "括弧は全角です。" + VIEW,"aozora.rs",'class="kunten"')
add("warichu","漢文・割注","割注と折り位置","本文［＃割り注］右の行［＃改行］左の行［＃割り注終わり］を読む。", "本文中に小さな二行組みを置きます。", INLINE + "改行を省くと文字数で半分に分けます。長い注は脚注等に分けます。", "inline.rs",'class="warichu"',["本文［＃割り注］短い補足説明［＃割り注終わり］。"])
add("correction","校訂","底本との相違を記録","訂正後［＃「訂正後」は底本では「訂正前」］。", "訂正後の本文を残し、校訂注記だけを除きます。", "注記の文字は完成EPUBに表示しません。読者に見せる説明は脚注等にします。", "aozora.rs","訂正後。")
add("mama","校訂","非表示のママ","原文［＃「原文」はママ］。", "本文をそのまま残し、ママの記録は表示しません。", "脇にママを表示する『注記』の形式とは異なります。", "aozora.rs","原文。")

for id, kind, marker in [("footnote-egword","脚注","※1"),("endnote-egword","文末注","[1]")]:
    add(id,"脚注・文末注","egword形式の"+kind,f"本文{marker}を読む。\n{marker} 注の本文。\n続きの段落。", "本文と注を相互にリンクします。", "注本文の前に空白。注が始まると後続行は注の続きです。書式設定を実原稿に合わせ、ページごとの振り直しは使いません。", "notes.rs / context.rs", "注の本文",origin="egword",page="p002.xhtml")
for id, kind in [("footnote-id","脚注"),("endnote-id","文末注")]:
    add(id,"脚注・文末注","IDで結ぶ"+kind,f"本文［＃注参照：n001］を読む。\n［＃ここから{kind}：n001］\n注の本文。\n［＃ここで{kind}終わり］", "IDで本文と注を結び、最初の参照順に番号を付けます。", "IDは半角英数字・_・-の1〜64字。本全体で一意にし、定義は原稿の頁をまたがず閉じます。既存のegword形式の注と混在すると、系統ごとの最大番号の続きになります。", "explicit_notes.rs", "注の本文",origin="共通",page="p002.xhtml")
for i, fmt in enumerate(["※1","＊1","注1","[1]","1]"]):
    add(f"note-format-{i}","脚注・文末注","注番号書式："+fmt,f"本文{fmt}。\n{fmt} 注の本文。", "設定で指定した書式を脚注として読みます。", "脚注と文末注は異なる書式にします。＊は入力の*も読みます。無効はnoneです。", "context.rs", "注の本文", config=f'[notes.footnote]\nformat = "{fmt}"\n[notes.endnote]\nformat = "none"\n', page="p002.xhtml",origin="egword／設定")

for id, name, tag in [("list","箇条書き","ul"),("list-ordered","番号付きリスト","ol")]:
    add(id,"リスト・表",name,f"［＃ここから{name}］\n原稿を保存\n画像を確認\n［＃ここで{name}終わり］", "一行を一つの項目として表示します。", BLOCK + "番号や記号を手入力すると重複します。範囲の入れ子のリストは想定しません。", "blocks.rs",f'<{tag} class="list">',origin="共通")
for id, header in [("table",False),("table-header",True)]:
    add(id,"リスト・表","表（先頭行は見出し）" if header else "表",f"［＃ここから表{'、先頭行は見出し' if header else ''}］\n項目\t内容\n観察日\t十二月\n［＃ここで表終わり］", "タブで区切った列を横組みの表にします。",BLOCK + "例の列間は実際のタブ。全行の列数を揃え、スペースで代用しません。セル結合の指定はありません。", "blocks.rs",'<thead>' if header else '<table class="tbl">',origin="共通")
add("reference","リンク","内部参照と参照先","詳しくは［＃参照（garden）：庭の説明］。\n［＃改ページ］\n［＃参照先：garden］\n庭の説明。", "本文から別の位置へリンクします。", "参照先は独立行。IDは半角英数字・_・-の1〜64字で一意にします。表示文字列の中に注記を入れても、装飾として再解釈しません。", "inline.rs / structure.rs",'class="xref"',origin="共通")
add("external-link","リンク","外部リンク","［＃外部リンク（https://example.org/）：参考資料］を読む。", "指定した表示名でWebへリンクします。", "http://またはhttps://で始まる半角URLを使います。通信の可否は端末に依存します。", "inline.rs",'href="https://example.org/"',origin="共通")
add("autolink","リンク","URLの自動リンク","https://example.org/ を参照。", "本文のURLを自動でリンクします。", "TOMLのautolinkで対象を選択。[]で無効。ASCII中心の検出なので、すべてのURL表記を保証しません。", "inline.rs",'href="https://example.org/"',origin="このアプリ")
add("autolink-mail","リンク","メールの自動リンク","garden@example.org へ連絡。", "本文のメールアドレスへリンクを付けます。", "同じ連続テキスト部分にURLのリンクが生成されると、メールにはリンクが付かない制限があります。必要なら別の段落に分けます。", "inline.rs",'href="mailto:garden@example.org"',origin="このアプリ")
add("autolink-x","リンク","Xアカウントの自動リンク","X：@garden_record を参照。", "X：@nameの形式をアカウントへのリンクにします。", "既定では無効。autolinkにxを追加します。@だけの表記全般を検出する機能ではありません。", "inline.rs", "x.com/garden_record",config='autolink = ["url", "mail", "x"]\n',origin="このアプリ")

# 失敗時の扱いを、成功例と分けて実変換で記録する。
add("bad-unknown","警告例","知らない注記","本文［＃未定義の装飾］。", "未知の注記を取り除いて警告します。", "すべての青空文庫注記への完全対応を保証するものではありません。", "inline.rs", "本文。",warnings=True,origin="警告例")
add("bad-gaiji","警告例","解決できない外字","※［＃「不明な字」、第4水準2-94-94］。", "〓へ置き換え、警告します。", "Unicodeの有効な符号位置か、実在するJIS対応位置を指定します。", "inline.rs / jisx0213.rs","〓",warnings=True,origin="警告例")
add("bad-ruby","警告例","範囲がないかなのルビ","にんにく《ガーリック》。", "ルビにせず《ガーリック》を本文へ残して警告します。", "｜にんにく《ガーリック》のように修正します。", "inline.rs","にんにく《ガーリック》",warnings=True,origin="警告例")
add("bad-table","警告例","表の列数が不一致","［＃ここから表］\na\tb\nc\n［＃ここで表終わり］", "表を作らず、段落へ戻して警告します。", "実際のタブ数を確認し、全行の列数を揃えます。", "blocks.rs", "a　b",warnings=True,origin="警告例")
add("bad-note","警告例","ID参照の定義がない","本文［＃注参照：missing］。", "参照を取り除いて警告します。", "同じIDの脚注または文末注の定義を置きます。", "explicit_notes.rs", "本文。",warnings=True,origin="警告例")
add("bad-image","警告例","画像が見つからない","本文。\n［＃図（missing.png）入る］", "図版未着の表示と警告を出します。", "画像選択とファイル名を確認します。", "blocks.rs","［図版未着：missing.png］",warnings=True,origin="警告例")

add("ruby-extended","ルビ","拡張漢字のルビ","𠮷野家《よしのや》へ。", "拡張漢字を含む連続した漢字全体へルビを付けます。", "0.6.1以降。字形は端末のフォントに依存します。部分だけに付けるときは｜を使います。", "basics.rs / inline.rs", "<ruby>𠮷野家<rt>よしのや</rt></ruby>")
add("ruby-compatible","ルビ","互換漢字のルビ","山﨑《やまざき》氏。", "互換漢字も親文字の範囲に含めます。", "通常の漢字と同様に扱いますが、フォントの字形まで固定する指定ではありません。", "basics.rs / inline.rs", "<ruby>山﨑<rt>やまざき</rt></ruby>")
add("ruby-variation","ルビ","異体字セレクタ付きのルビ","この葛\U000E0100城《かつらぎ》市。", "異体字を選ぶ符号を親文字と一緒に扱います。", "異体字セレクタは画面上では見えない場合があります。対応フォントのある端末で字形も確認してください。", "basics.rs / inline.rs", "<ruby>葛\U000E0100城<rt>かつらぎ</rt></ruby>")
add("note-initial-dots","脚注・文末注","注の先頭の傍点","本文[8]。\n[8] ほら《﹅﹅﹅﹅﹅﹅》話", "注番号分が余分に出力された傍点を補正します。", "0.7.0以降。既知の字数条件に一致する場合の補正です。すべての点数の誤りを自動修正するものではありません。", "dots.rs / notes.rs", 'class="bouten">ほら',page="p002.xhtml",origin="egword")
