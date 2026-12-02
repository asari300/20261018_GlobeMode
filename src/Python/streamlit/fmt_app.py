"""GlobeMode の整形・lint の Streamlit 画面。起動は README.md を参照。"""

import streamlit as st

from globe_cli import GlobeError, fmt, lint

st.set_page_config(page_title="GlobeMode 整形・lint")
st.title("GlobeMode 整形・lint")

if "source" not in st.session_state:
    st.session_state["source"] = ""

# アップロードしたファイルは、新しいファイルを選んだときだけ入力欄に読み込む（編集を消さないため）
uploaded = st.file_uploader(".mo ファイルを選ぶ（入力欄に読み込む）", type=["mo"])
if uploaded is not None and st.session_state.get("loaded_id") != uploaded.file_id:
    st.session_state["source"] = uploaded.getvalue().decode("utf-8", errors="replace")
    st.session_state["loaded_id"] = uploaded.file_id

st.text_area("入力（Modelica）", key="source", height=300)

col_indent, col_origin = st.columns(2)
indent = col_indent.selectbox("インデント", [2, 4], index=0)
insert_origin = col_origin.checkbox("origin = {0, 0} を足す", value=True)

col_fmt, col_lint = st.columns(2)
do_fmt = col_fmt.button("整形")
do_lint = col_lint.button("lint")

source = st.session_state["source"]
try:
    if do_fmt:
        st.session_state["result"] = ("fmt", fmt(source, indent, insert_origin))
    if do_lint:
        st.session_state["result"] = ("lint", lint(source))
except GlobeError as e:
    st.session_state["result"] = ("error", str(e))


def _restore_input() -> None:
    # on_click は描画より前に動くので、入力欄の値を変えてよい
    st.session_state["source"] = st.session_state["result"][1]["text"]


result = st.session_state.get("result")
if result is not None:
    kind, body = result
    if kind == "error":
        st.error(body)
    elif kind == "fmt" and not body["ok"]:
        st.error(f"整形できません: {body['error']}")
    elif kind == "fmt":
        st.text_area("整形後（読み取り専用）", value=body["text"], height=300, disabled=True)
        st.download_button("整形結果をダウンロード", body["text"], file_name="formatted.mo")
        st.button("入力へ戻す", on_click=_restore_input)
    elif kind == "lint" and not body:
        st.success("lint の指摘はありません")
    elif kind == "lint":
        st.table(body)

# S388: 右下にフレームワークの名前と版。S398: Streamlit の公式のマーク（brand ページの条件「Streamlit 製の物を正しく指す」に当たる。
# src/Svelte/src/assets/logos/streamlit-mark-color.svg の写し。改行・字下げを除き、根の width・height だけ 26×14 にして使う。test_fmt_app.py が一致を確かめる）
# 明・暗・OS に合わせるの切り替えは Streamlit の右上のメニュー（Settings → Theme。既定は OS に合わせる）が持つので足さない
STREAMLIT_MARK = (
    '<svg width="301" height="165" viewBox="0 0 301 165" fill="none" xmlns="http://www.w3.org/2000/svg"><path d="M150.731 101.547L98.1387 73.7471L6.84674 25.4969C6.7634 25.4136 6.59674 25.4136 6.51341 25.4136C3.18007 23.8303 -0.236608 27.1636 1.0134 30.497L47.5302 149.139L47.5385 149.164C47.5885 149.281 47.6302 149.397 47.6802 149.514C49.5885 153.939 53.7552 156.672 58.2886 157.747C58.6719 157.831 58.9461 157.906 59.4064 157.998C59.8645 158.1 60.5052 158.239 61.0552 158.281C61.1469 158.289 61.2302 158.289 61.3219 158.297H61.3886C61.4552 158.306 61.5219 158.306 61.5886 158.314H61.6802C61.7386 158.322 61.8052 158.322 61.8636 158.322H61.9719C62.0386 158.331 62.1052 158.331 62.1719 158.331V158.331C121.084 164.754 180.519 164.754 239.431 158.331V158.331C240.139 158.331 240.831 158.297 241.497 158.231C241.714 158.206 241.922 158.181 242.131 158.156C242.156 158.147 242.189 158.147 242.214 158.139C242.356 158.122 242.497 158.097 242.639 158.072C242.847 158.047 243.056 158.006 243.264 157.964C243.681 157.872 243.87 157.806 244.436 157.611C245.001 157.417 245.94 157.077 246.527 156.794C247.115 156.511 247.522 156.239 248.014 155.931C248.622 155.547 249.201 155.155 249.788 154.715C250.041 154.521 250.214 154.397 250.397 154.222L250.297 154.164L150.731 101.547Z" fill="#FF4B4B"/><path d="M294.766 25.4981H294.683L203.357 73.7483L254.124 149.357L300.524 30.4981V30.3315C301.691 26.8314 298.108 23.6648 294.766 25.4981" fill="#7D353B"/><path d="M155.598 2.55572C153.264 -0.852624 148.181 -0.852624 145.931 2.55572L98.1389 73.7477L150.731 101.548L250.398 154.222C251.024 153.609 251.526 153.012 252.056 152.381C252.806 151.456 253.506 150.465 254.123 149.356L203.356 73.7477L155.598 2.55572Z" fill="#BD4043"/></svg>'
)
mark = STREAMLIT_MARK.replace('width="301" height="165"', 'width="26" height="14"', 1)
label = f"Built with Streamlit {st.__version__}"
st.markdown(
    f'<div style="text-align: right; font-size: 12px; opacity: .85" title="{label}" aria-label="{label}">'
    f'<span aria-hidden="true" style="vertical-align: -2px">{mark}</span> '
    f"Streamlit {st.__version__}</div>",
    unsafe_allow_html=True,
)
