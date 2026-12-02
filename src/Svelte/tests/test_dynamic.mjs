// S386: DynamicSelect の式の木の評価（src/lib/dynamic.ts）。node tests/test_dynamic.mjs
import assert from "node:assert/strict";
import { animateDiagram, animateShape, evaluate, lookupRows, modelicaString, rowAt } from "../src/lib/dynamic.ts";

const vals = { level: 1.5, height: 2, y: 1, "tank.level": 0.5, "tank.height": 2 };
const get = (n) => vals[n];
// Fluid の Tank の液面（MSL の式の形そのまま。Rust が送る木）
const ext = ["array", ["array", -100, -100], ["array", 100, ["+", ["neg", 100], ["/", ["*", 200, ["var", "level"]], ["var", "height"]]]]];
assert.deepEqual(evaluate(ext, get), [[-100, -100], [100, 50]]);
assert.deepEqual(evaluate(["if", ["var", "y"], ["array", 0, 255, 0], ["array", 235, 235, 235]], get), [0, 255, 0], "Boolean の結果は 0 / 1");
assert.equal(evaluate(["call", "String", [["var", "level"]], { significantDigits: 2 }], get), "1.5");
assert.equal(evaluate(["call", "max", [0.1, ["call", "min", [1, ["var", "level"]], {}]], {}], get), 1);
assert.equal(evaluate(["and", [">", ["var", "level"], 1], ["not", false]], get), true);
assert.equal(evaluate(["var", "nope"], get), undefined, "結果に無い変数は静的な値のまま");
assert.equal(evaluate(["call", "nope", [1], {}], get), undefined);
assert.equal(evaluate(["-", ["str", "a"], 1], get), undefined, "型が合わない");
assert.equal(modelicaString(3, { significantDigits: 0 }), "3");
assert.equal(modelicaString(0.000012345), "1.2345e-5");
assert.equal(modelicaString(2.5, { minimumLength: 5 }), "2.5  ");

// S392: 桁数・長さが大きくても、深い木でも、投げずに静的な値に戻る
assert.equal(modelicaString(0.5, { significantDigits: 150 }).startsWith("0.5"), true);
assert.equal(modelicaString(1e-3, { significantDigits: 1e9 }).startsWith("0.001"), true);
assert.ok(modelicaString(1.5, { minimumLength: 1e9 }).length <= 200);
assert.equal(evaluate(["call", "String", [0.5], { significantDigits: 150, minimumLength: 1e9 }], get).length, 200);
let deep = 1;
for (let i = 0; i < 200000; i++) deep = ["+", deep, 1];
assert.equal(evaluate(deep, get), undefined, "深すぎる木（RangeError）は静的な値のまま");

const shape = { kind: "rect", origin: [0, 0], rotation: 0, extent: [-100, -100, 100, 10], points: [], line: [0, 0, 0], fill: [0, 0, 255], thickness: 0.25, dash: "solid", radius: 0, text: "", fontSize: 0, align: "center", arrows: ["none", "none"], arrowSize: 3, dynamic: { extent: ext, fill: ["if", [">", ["var", "level"], 1], ["array", 255, 0, 0], ["array", 0, 0, 255]] } };
const moved = animateShape(shape, get);
assert.deepEqual([moved.extent, moved.fill], [[-100, -100, 100, 50], [255, 0, 0]]);
assert.equal(animateShape(shape), shape, "結果が無ければ静的");
assert.equal(animateShape({ ...shape, hidden: true, dynamic: { visible: [">", ["var", "level"], 1] } }, get).hidden, false, "結果で見える");
assert.equal(animateShape({ ...shape, hidden: true, dynamic: { visible: [">", ["var", "level"], 9] } }, get), null);
assert.equal(animateShape({ ...shape, hidden: true, dynamic: { visible: ["var", "nope"] } }, get), null, "評価できなければ静的（見えない）");
// 部品の中の式は部品の名前を前置して引く
const d = animateDiagram({ class: "M", extent: [-100, -100, 100, 100], shapes: [], connections: [], parts: [{ name: "tank", class: "T", line: 0, transform: [1, 0, 0, 1, 0, 0], bbox: [0, 0, 1, 1], shapes: [shape], connectors: [] }] }, get);
assert.deepEqual(d.parts[0].shapes[0].extent, [-100, -100, 100, -50]);
// 列の索引と時刻 → 行
const rows = lookupRows(["a"], [[0, 1, 2], [10, 20, null]]);
assert.deepEqual([rows(1)("a"), rows(1)("time"), rows(2)("a"), rows(0)("b")], [20, 1, undefined, undefined]);
assert.deepEqual([rowAt([0, 1, 2], -1), rowAt([0, 1, 2], 1.5), rowAt([0, 1, 2], 9)], [0, 1, 2]);
console.log("dynamic: ok");
