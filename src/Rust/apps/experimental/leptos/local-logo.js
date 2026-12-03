// S400: 手元の dist/gm-logo.svg（mise run leptos:build が data/logos/leptos.svg があるときだけ置き、この断片を dist/main.js の末尾に足す）が読めたら、
// 右下の自作のアイコンと入れ替える。ロゴが無い（CI など）dist にはこの断片も入らないので、404 の要求も出ない。コミットも配布もしない
{
  const logo = new Image();
  logo.onload = () => document.querySelector(".gm-bar svg")?.replaceWith(Object.assign(logo, { className: "gm-logo", alt: "", height: 14 }));
  logo.src = "gm-logo.svg";
}
