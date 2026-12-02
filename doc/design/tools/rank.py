#!/usr/bin/env python3
"""S387: 採点済みの doc/design/scoring.md を読み、案・配置・スタイルの順位を出す。標準ライブラリだけ。

使い方（リポジトリの根から）:
  python3 -I doc/design/tools/rank.py                         # 上位 20 案と、配置・スタイルごとの平均
  python3 -I doc/design/tools/rank.py --weight flow=2 --top 10  # 軸の重み（軸の id は manifest.json）
  python3 -I doc/design/tools/rank.py --test                  # 自己検査

表の形（S389 の採点の画面と同じ）: | id | 配置 | スタイル | <軸の name を manifest の順に> | 合計 | メモ |
空欄は未採点。点は 1〜5 の整数。範囲の外は誤りとして止める。
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

DESIGN = Path(__file__).resolve().parents[1]


def parse(text: str, axes: list[dict]) -> tuple[dict[str, dict[str, int]], set[str]]:
    """scoring.md → ({案の id: {軸の id: 点}}, 選んだ配置の id の集合)"""
    names = {a["name"]: a["id"] for a in axes}
    scores: dict[str, dict[str, int]] = {}
    picked: set[str] = set()
    cols: list[str] = []
    layout = ""
    for line in text.splitlines():
        if line.startswith("### "):
            layout = line[4:].split()[0]
        elif line.startswith("選ぶ:") and line[3:].strip().startswith("■"):
            picked.add(layout)
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if cells[0] == "id":
            cols = cells
            missing = set(names) - set(cols)
            if missing:
                raise ValueError(f"表の見出しに軸が無い: {sorted(missing)}")
            continue
        if not cells[0].startswith("V") or not cols:
            continue
        row = {}
        for name, cell in zip(cols, cells):
            if name in names and cell:
                v = int(cell)
                if not 1 <= v <= 5:
                    raise ValueError(f"{cells[0]} の {name} が 1〜5 の外: {v}")
                row[names[name]] = v
        scores[cells[0]] = row
    return scores, picked


def rank(scores: dict[str, dict[str, int]], weights: dict[str, float]) -> list[tuple[str, float, int]]:
    """重み付きの平均（採点した軸だけで割る）の高い順。(id, 平均, 採点した軸の数)"""
    out = []
    for vid, row in scores.items():
        if not row:
            continue
        w = sum(weights.get(a, 1.0) for a in row)
        out.append((vid, sum(v * weights.get(a, 1.0) for a, v in row.items()) / w, len(row)))
    return sorted(out, key=lambda r: (-r[1], -r[2], r[0]))


def self_test() -> None:
    axes = [{"id": "a", "name": "甲"}, {"id": "b", "name": "乙"}]
    md = ("### L01 x\n\n選ぶ: ■\n\n| id | 配置 | スタイル | 甲 | 乙 | 合計 | メモ |\n| --- |\n"
          "| V001 | L01 | S01 | 5 | 1 |  |  |\n| V002 | L01 | S02 | 3 |  |  | 途中 |\n| V003 | L01 | S03 |  |  |  |  |\n")
    s, picked = parse(md, axes)
    assert picked == {"L01"} and s["V001"] == {"a": 5, "b": 1} and s["V002"] == {"a": 3} and s["V003"] == {}
    r = rank(s, {"a": 3})  # V001 = (15+1)/4 = 4.0、V002 = 3
    assert [x[0] for x in r] == ["V001", "V002"] and r[0][1] == 4.0
    try:
        parse(md.replace("| 5 |", "| 6 |"), axes)
        raise AssertionError("範囲の外を通した")
    except ValueError:
        pass
    print("self-test ok")


def main(argv: list[str]) -> int:
    if "--test" in argv:
        self_test()
        return 0
    man = json.loads((DESIGN / "variants/manifest.json").read_text(encoding="utf-8"))
    weights = {}
    for i, a in enumerate(argv):
        if a == "--weight":
            k, _, v = argv[i + 1].partition("=")
            if k not in {x["id"] for x in man["axes"]}:
                print(f"軸の id が無い: {k}", file=sys.stderr)
                return 2
            weights[k] = float(v)
    top = int(argv[argv.index("--top") + 1]) if "--top" in argv else 20
    scores, picked = parse((DESIGN / "scoring.md").read_text(encoding="utf-8"), man["axes"])
    by_id = {v["id"]: v for v in man["variants"]}
    r = rank(scores, weights)
    if not r:
        print("まだ採点が無い")
        return 0
    if picked:
        print("選んだ配置: " + "、".join(sorted(picked)))
    print(f"\n上位 {min(top, len(r))} 案（重み付きの平均 / 採点した軸の数）")
    for i, (vid, avg, n) in enumerate(r[:top], 1):
        print(f"{i:3d}. {by_id[vid]['title']}  {avg:.2f}  ({n}/{len(man['axes'])})")
    for key, label in (("layout", "配置"), ("style", "スタイル")):
        agg: dict[str, list[float]] = {}
        for vid, avg, _ in r:
            agg.setdefault(by_id[vid][key], []).append(avg)
        print(f"\n{label}ごとの平均")
        for k, xs in sorted(agg.items(), key=lambda kv: -sum(kv[1]) / len(kv[1])):
            print(f"  {k}  {sum(xs) / len(xs):.2f}  （{len(xs)} 案）")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
