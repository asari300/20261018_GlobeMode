// tauri-backend.ts の純粋な部分（S196）。node の型の除去で .ts を直接読む。実機（Tauri）は要らない。
import assert from "node:assert/strict";
import { TauriBackend, dirOf, tabKey, withMoExtension } from "../src/lib/tauri-backend.ts";
import { acrossDocs } from "../src/lib/cross-file.ts";

// Windows でドライブの根に書いても outDir は "C:\"（"C:" はドライブ相対）
for (const [path, want] of [["C:\\Foo.fmu", "C:\\"], ["C:\\a\\Foo.fmu", "C:\\a"], ["/a/Foo.fmu", "/a"], ["\\\\server\\share\\Foo.fmu", "\\\\server\\share"], ["/Foo.fmu", "/"]]) {
  assert.equal(dirOf(path), want, path);
}

// タブの key: 同じ名前の別のパスは別のタブ、同じパスは同じタブ
assert.equal(tabKey("a.mo", undefined, []), "a.mo");
const p1 = { file: "package.mo", path: "/d1/package.mo" };
assert.equal(tabKey("package.mo", "/d2/package.mo", [p1]), "d2/package.mo");
assert.equal(tabKey("package.mo", "/d1/package.mo", [p1]), "package.mo");
const p2 = { file: "d2/package.mo", path: "/d2/package.mo" };
assert.equal(tabKey("package.mo", "/d2/package.mo", [p2]), "d2/package.mo"); // d1 を閉じたあとに d2 を開き直しても二重にならない
assert.equal(tabKey("package.mo", "C:\\x\\d2\\package.mo", [p1, { file: "d2/package.mo", path: "/other/d2/package.mo" }]), "package.mo (2)");
assert.equal(tabKey("M.mo", "/d/M.mo", [{ file: "M.mo" }]), "M.mo"); // 保存前のタブ（パス無し）とは重ねる

// TauriBackend: パスを名前で覚えない（名前が同じ別のファイルの保存先を取り違えない）
const writes = [];
let saveTo = "/picked/x.mo";
globalThis.window = { __TAURI__: { dialog: { open: async () => null, save: async () => saveTo }, fs: { writeTextFile: async (p, t) => writes.push([p, t]), readTextFile: async () => "" }, core: { invoke: async (cmd, a) => (cmd === "write_recent" ? writes.push([a.path, a.text]) && null : "") } } }; // #67: path があるときの上書きは Rust の write_recent
const b = new TauriBackend();
assert.equal(await b.saveFile("package.mo", "A", false, "/d1/package.mo"), "/d1/package.mo");
assert.equal(await b.saveFile("package.mo", "B", false), "/picked/x.mo"); // パスが無ければ、前に保存した /d1 には書かずダイアログ
assert.equal(await b.saveFile("package.mo", "C", true, "/d1/package.mo"), "/picked/x.mo"); // 名前を付けて保存は選び直す
saveTo = null;
assert.equal(await b.saveFile("package.mo", "D"), null);
assert.deepEqual(writes, [["/d1/package.mo", "A"], ["/picked/x.mo", "B"], ["/picked/x.mo", "C"]]);
// #180: 拡張子を付けずに名前を付けて保存したら .mo を足し、足した path は Rust の write_recent で書く（次の Ctrl+S が通る）
writes.length = 0;
saveTo = "/picked/foo";
assert.equal(await b.saveFile("package.mo", "E", true), "/picked/foo.mo");
assert.deepEqual(writes, [["/picked/foo.mo", "E"]]);
assert.equal(withMoExtension("/p/a.mo", "M.mo"), "/p/a.mo");
assert.equal(withMoExtension("/p/a", "out.csv"), "/p/a"); // .mo 以外の書き出し（csv・json）は足さない
// 結果のファイルを開く（S222）: .csv は sidecar の globe/readResults に path を渡し、列は simulateColumns と同じ形（time を除いた names）で返る
const calls = [];
globalThis.window.__TAURI__.dialog.open = async () => "/r/out.csv";
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => (calls.push([cmd, a]), { layout: { names: ["time", "x"], points: 2, defaults: ["x"] }, columns: [[0, 1], [1, null]] });
const opened = await b.openFile();
assert.deepEqual(calls, [["rpc", { method: "globe/readResults", params: { path: "/r/out.csv" } }]]);
assert.deepEqual(opened, { name: "out.csv", text: "", path: "/r/out.csv", columns: { names: ["x"], points: 2, defaults: ["x"], data: [[0, 1], [1, null]] } });
// 線形化（S260）: globe/linearize に model・time・parameters が乗り、結果はそのまま返る
calls.length = 0;
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => (calls.push([cmd, a]), { model: "M", A: [[-2]] });
assert.deepEqual(await b.linearize("M", 2, { k: 3 }), { model: "M", A: [[-2]] });
assert.deepEqual(calls, [["rpc", { method: "globe/linearize", params: { model: "M", time: 2, parameters: { k: 3 } } }]]);
// MAT のパラメータ（S236）と、パスからの読み直し（最近使ったファイル・再読み込み）
globalThis.window.__TAURI__.core.invoke = async () => ({ layout: { names: ["time", "x"], points: 2 }, columns: [[0, 1], [1, 0.5]], parameters: [{ name: "k", value: 2, unit: "1/s" }] });
assert.deepEqual((await b.readResultsAt("/r/out.mat")).parameters, [{ name: "k", value: 2, unit: "1/s" }]);
globalThis.window.__TAURI__.core.invoke = async () => ({ layout: { names: ["time", "x"], points: 2 }, columns: [[0, 1], [1, 0.5]], parameters: [] });
assert.equal("parameters" in (await b.readResultsAt("/r/out.csv")), false);
// FMU（S229）: 開くときは読まず（text は空）、確認のあと fmuInfo・runFmu が sidecar の globe/fmuInfo・globe/fmuRun を呼ぶ。止めた呼び出しは cancelled で reject する
calls.length = 0;
globalThis.window.__TAURI__.dialog.open = async () => "/r/D.fmu";
assert.deepEqual(await b.openFile(), { name: "D.fmu", text: "", path: "/r/D.fmu" });
assert.deepEqual(calls, []);
globalThis.window.__TAURI__.event = { listen: async () => () => {} };
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => (calls.push([cmd, a]), cmd === "rpc" && a.method === "globe/fmuRun" ? { layout: { names: ["time", "x"], points: 2 }, columns: [[0, 1], [1, 0.5]] } : { model_name: "D" });
assert.equal((await b.fmuInfo("/r/D.fmu")).model_name, "D");
assert.deepEqual((await b.runFmu("/r/D.fmu")).names, ["x"]);
assert.deepEqual(calls.map(([, a]) => a.method), ["globe/fmuInfo", "globe/fmuRun"]);
// 実行の設定（S236）: request がそのまま globe/fmuRun の params.request に乗る（省けば {}）
const sent = calls.filter(([, a]) => a.method === "globe/fmuRun").map(([, a]) => a.params.request);
await b.runFmu("/r/D.fmu", { kind: "me", stop_time: 2, step: 0.1, timeout: 30 });
assert.deepEqual(sent, [{}]);
assert.deepEqual(calls.at(-1)[1].params.request, { kind: "me", stop_time: 2, step: 0.1, timeout: 30 });
// コシミュレーション（S277）: globe/cosim に path・stopTime・step と workDoneToken を渡し、列を返す。SSP・JSON は開くとき読まない
globalThis.window.__TAURI__.dialog.open = async () => "/r/sys.ssp";
assert.deepEqual(await b.openFile(), { name: "sys.ssp", text: "", path: "/r/sys.ssp" });
calls.length = 0;
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => (calls.push([cmd, a]), { layout: { names: ["time", "a.x"], points: 2 }, columns: [[0, 1], [1, 0.5]] });
assert.deepEqual((await b.cosim("/r/sys.ssp", { stopTime: 2, step: 0.1 })).names, ["a.x"]);
assert.equal(calls[0][1].method, "globe/cosim");
assert.deepEqual({ ...calls[0][1].params, workDoneToken: undefined }, { path: "/r/sys.ssp", stopTime: 2, step: 0.1, workDoneToken: undefined });
// 検査のフロントエンド（S349）: globe/check の params.frontend に乗る。省けば乗せず（sidecar は設定か Rumoca。S350: UI の「設定に従う」は undefined を渡す）、select を出す印 checkFrontends は true
assert.equal(b.checkFrontends, true);
calls.length = 0;
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => (calls.push([cmd, a]), { model: "M" });
await b.check("M", "native");
await b.check("M", "rumoca");
await b.check("M");
await b.check("M", undefined);
const rpc = (params) => ["rpc", { method: "globe/check", params }];
assert.deepEqual(calls, [rpc({ model: "M", frontend: "native" }), rpc({ model: "M", frontend: "rumoca" }), rpc({ model: "M" }), rpc({ model: "M" })]);
// 図の部品の移動（S250）: globe/movePart に class・part・dx・dy と file を渡す（RPC_METHODS にある method）
calls.length = 0;
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => (calls.push([cmd, a]), null);
assert.equal(await b.movePart("T", "a", 2, -4, { file: "T.mo" }), null);
assert.deepEqual(calls, [["rpc", { method: "globe/movePart", params: { file: "T.mo", class: "T", part: "a", dx: 2, dy: -4 } }]]);
// 図の結線の追加（S261）: globe/addConnect に class・from・to・points と file を渡す
calls.length = 0;
assert.equal(await b.addConnect("T", "a.p", "b.n", [[0, 0], [10, 5]], { file: "T.mo" }), null);
assert.deepEqual(calls, [["rpc", { method: "globe/addConnect", params: { file: "T.mo", class: "T", from: "a.p", to: "b.n", points: [[0, 0], [10, 5]] } }]]);
// 図の部品・結線の削除（S281）: globe/deletePart・globe/deleteConnect に class と file を渡す
calls.length = 0;
assert.equal(await b.deletePart("T", "a", { file: "T.mo" }), null);
assert.equal(await b.deleteConnect("T", "a.p", "b.n", { file: "T.mo" }), null);
assert.deepEqual(calls, [["rpc", { method: "globe/deletePart", params: { file: "T.mo", class: "T", part: "a" } }], ["rpc", { method: "globe/deleteConnect", params: { file: "T.mo", class: "T", from: "a.p", to: "b.n" } }]]);
// 部品の修飾（S294）: globe/setModifier に class・modifiers と file を渡す
calls.length = 0;
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => (calls.push([cmd, a]), []);
assert.deepEqual(await b.setModifier("T", [{ part: "r", name: "R", value: "2" }], { file: "T.mo" }), []);
assert.deepEqual(calls, [["rpc", { method: "globe/setModifier", params: { file: "T.mo", class: "T", modifiers: [{ part: "r", name: "R", value: "2" }] } }]]);
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => (calls.push([cmd, a]), null);
// 図の結線の途中の点（S299）: globe/moveWaypoint・globe/addWaypoint に from・to・index と file を渡す
calls.length = 0;
assert.equal(await b.moveWaypoint("T", "a.p", "b.n", 1, 2, -4, { file: "T.mo" }), null);
assert.equal(await b.addWaypoint("T", "a.p", "b.n", 1, 5, 6, [[0, 0], [9, 9]], { file: "T.mo" }), null);
assert.deepEqual(calls, [["rpc", { method: "globe/moveWaypoint", params: { file: "T.mo", class: "T", from: "a.p", to: "b.n", index: 1, dx: 2, dy: -4 } }], ["rpc", { method: "globe/addWaypoint", params: { file: "T.mo", class: "T", from: "a.p", to: "b.n", index: 1, x: 5, y: 6, ends: [[0, 0], [9, 9]] } }]]);
// 図の部品の追加（S265）: globe/addPart に class・type・x・y と file を渡す
calls.length = 0;
assert.equal(await b.addPart("T", "L.Res", 12, -4, { file: "T.mo" }), null);
assert.deepEqual(calls, [["rpc", { method: "globe/addPart", params: { file: "T.mo", class: "T", type: "L.Res", x: 12, y: -4 } }]]);
globalThis.window.__TAURI__.core.invoke = async (cmd) => { if (cmd === "cancel_run") return; throw "中断した"; };
const running = b.runFmu("/r/D.fmu");
b.cancel();
await assert.rejects(running, (e) => e.cancelled === true);
// BLT（S262）: globe/blt に model だけを渡し、sidecar の応答をそのまま返す
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => (blt.push([cmd, a]), { reduced: false, blocks: [] });
const blt = [];
assert.deepEqual(await b.blt("M"), { reduced: false, blocks: [] });
assert.deepEqual(blt, [["rpc", { method: "globe/blt", params: { model: "M" } }]]);
// 変換の段（S282）: globe/stages に model だけを渡す
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => (stg.push([cmd, a]), { index: { index: 3 } });
const stg = [];
assert.deepEqual(await b.stages("P"), { index: { index: 3 } });
assert.deepEqual(stg, [["rpc", { method: "globe/stages", params: { model: "P" } }]]);
// 複数ソルバ（S322）: globe/simulateMany に request と workDoneToken を渡し、実行ごとの列（回せなかった実行は points 0）を返す
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => (many.push([cmd, a]), { response: { ok: false, runs: [{ solver: "bdf" }, { solver: "rk4" }] }, columns: [{ layout: { names: ["time", "x"], points: 2 }, columns: [[0, 1], [1, 0.5]] }, null] });
const many = [];
const m = await b.simulateMany({ model: "D", solvers: ["bdf", "rk4"], compare: { threshold_exp: 6 } });
assert.deepEqual(m.columns.map((c) => [c.names, c.points]), [[["x"], 2], [[], 0]]);
assert.equal(many[0][1].method, "globe/simulateMany");
assert.deepEqual({ ...many[0][1].params, workDoneToken: undefined }.request, { model: "D", solvers: ["bdf", "rk4"], compare: { threshold_exp: 6 } });
// 参照・リネームを開いているタブの全部に広げる（S368）: 今の文書とほかのタブの本文を didOpen で入れてから globe/references・globe/rename を呼び、
// 終わったら（断られても）ほかのタブを空の本文に戻す。応答（Location・WorkspaceEdit）はそのまま返る
const rpcLog = [];
const r0 = { start: { line: 1, character: 7 }, end: { line: 1, character: 11 } };
globalThis.window.__TAURI__.core.invoke = async (cmd, a) => {
  rpcLog.push(cmd === "notify" ? `${a.params.textDocument.uri}=${a.params.textDocument.text}` : a.method);
  if (a.method === "globe/references") return [{ uri: "A.mo", range: r0 }, { uri: "B.mo", range: r0 }];
  if (a.method === "globe/rename") { if (a.params.newName === "end") throw "予約語"; return { changes: { "A.mo": [{ range: r0, newText: a.params.newName }], "B.mo": [{ range: r0, newText: a.params.newName }] } }; }
};
const across = (f) => acrossDocs(b, { file: "A.mo", text: "model A\nend A;\n" }, [{ file: "B.mo", text: "model B\nend B;\n" }], f);
assert.deepEqual((await across(() => b.references("A.mo", 1, 8))).map((l) => l.uri), ["A.mo", "B.mo"]);
assert.deepEqual(rpcLog, ["A.mo=model A\nend A;\n", "B.mo=model B\nend B;\n", "globe/references", "B.mo="]);
rpcLog.length = 0;
assert.deepEqual(Object.keys((await across(() => b.rename("A.mo", 1, 8, "Core"))).changes), ["A.mo", "B.mo"]);
assert.equal(rpcLog.at(-1), "B.mo=");
rpcLog.length = 0;
await assert.rejects(across(() => b.rename("A.mo", 1, 8, "end")), /予約語/);
assert.equal(rpcLog.at(-1), "B.mo="); // 断られても、ほかのタブは Workspace から外れる
console.log("test_tauri ok");
