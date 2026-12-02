// three は型（@types/three）を入れず any で使う（推移的な依存を増やさないため。S395）。three.js は 3D のビューを開いたときだけ動的 import する
declare module "three";
declare module "three/addons/controls/OrbitControls.js";
