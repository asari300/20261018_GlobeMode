// S395: MultiBody の Shape の姿勢（src/lib/anim3d.ts）。Rust の `globe_mode_sim::anim3d` の単体試験と同じ入力・同じ答え。node tests/test_anim3d.mjs
import assert from "node:assert/strict";
import { bodyPose, bounds, kindOf, poseMatrix, substituted } from "../src/lib/anim3d.ts";

// 列の番号: r 0-2, r_shape 3-5, lengthDirection 6-8, widthDirection 9-11, size 12-14, color 15-17, T 18-26
const body = { name: "b.shape", shapeType: "box", r: [0, 1, 2], rShape: [3, 4, 5], lengthDirection: [6, 7, 8], widthDirection: [9, 10, 11], size: [12, 13, 14], color: [15, 16, 17], t: [[18, 19, 20], [21, 22, 23], [24, 25, 26]] };
const vals = { 0: 1, 3: 0.5, 6: 2, 10: 1, 12: 0.5, 13: 0.1, 14: 0.2, 15: 255, 19: 1, 21: -1, 26: 1 };
const v = (i) => vals[i] ?? 0;
const close = (a, b) => assert.ok(a.every((x, i) => Math.abs(x - b[i]) < 1e-12), `${a} != ${b}`);

// z 回りに 90 度回した箱（T は世界 → 部品なので、部品の x は世界の y）
const p = bodyPose(body, v);
close(p.pos, [1, 0.5, 0]);
close(p.axes[0], [0, 1, 0]);
close(p.axes[1], [-1, 0, 0]);
close(p.axes[2], [0, 0, 1]);
assert.deepEqual([p.size, p.color], [[0.5, 0.1, 0.2], [255, 0, 0]]);
close(poseMatrix(p), [0, -0.1, 0, 1, 0.5, 0, 0, 0.5, 0, 0, 0.2, 0, 0, 0, 0, 1]);
close(poseMatrix(p, true).slice(0, 4), [0, -0.5, 0, 1]); // 球は 3 辺とも長さ

assert.equal(bodyPose(body, (i) => (i === 3 ? NaN : v(i))), null, "有限でない値は描かない");
// 幅の向きが長さの向きと平行でも、直交した単位ベクトルの軸になる
const par = bodyPose(body, (i) => (i >= 6 && i <= 11 ? [1, 0, 0, 2, 0, 0][i - 6] : v(i)));
assert.ok(par.axes.every((a) => Math.abs(Math.hypot(...a) - 1) < 1e-12));
assert.equal(kindOf("cylinder"), "cylinder");
assert.equal(kindOf("spring"), "box");
assert.deepEqual(substituted([{ ...body, shapeType: "spring" }, { ...body, shapeType: "spring" }, { ...body, shapeType: "" }, body]), { spring: 2, "?": 1 });
const bd = bounds([body], 3, () => v);
assert.ok(bd && bd.radius > 0 && Math.abs(bd.center[0] - 1) < 1);
assert.equal(bounds([body], 3, () => () => NaN), null);
console.log("test_anim3d: ok");
