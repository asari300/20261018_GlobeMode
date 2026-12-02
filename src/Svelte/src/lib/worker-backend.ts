import { GlobeWorker } from "../../../Rust/mod/globe-mode-wasm/web/client.js";
import type { Anim3d, Backend, CheckFrontend, CompletionEntry, Definition, Diagram, Documentation, Hover, Icon, LintMessage, Progress, TreeEntry } from "./backend";
import { browserOpen, browserSave, browserSaveBinary } from "./browser-file";
import { gapNonFinite, type Columns } from "./plot/csv";
import { toColumns } from "./results";
import type { BltReport, StagesReport, CheckResponse, GraphJson, SimulateRequest, SimulateResponse, SimulateManyRequest, SimulateManyResponse, SolverEntry, ModelParameter, TunableParameter, Linearization } from "./protocol";

/** Web Worker 上の wasm（ADR-0014、ADR-0023）。呼び出しは直列で、panic のあとは worker を作り直す。 */
export class WorkerBackend implements Backend {
  #w = new GlobeWorker(
    () => new Worker(new URL(`${import.meta.env.BASE_URL}wasm/worker.js`, location.href), { type: "module" }),
    { pkg: new URL(`${import.meta.env.BASE_URL}wasm/pkg`, location.href).href },
  );

  library(name: string, json: string): Promise<void> {
    return this.#w.library(json, name);
  }
  async libraryIndex(name: string, url: string): Promise<boolean> {
    return (await this.#w.libraryIndex(url, name)) !== null;
  }
  setFile(name: string, text: string): Promise<void> {
    return this.#w.setFile(name, text);
  }
  readonly checkFrontends = true; // S347
  check(model: string, frontend?: CheckFrontend): Promise<CheckResponse> {
    return this.#w.check(model, frontend);
  }
  blt(model: string): Promise<BltReport> {
    return this.#w.blt(model); // S262
  }
  stages(model: string): Promise<StagesReport> {
    return this.#w.stages(model); // S282
  }
  graph(model: string, depth: number): Promise<GraphJson> {
    return this.#w.graph(model, depth);
  }
  simulate(req: SimulateRequest): Promise<SimulateResponse> {
    return this.#w.simulate(req);
  }
  async simulateColumns(req: SimulateRequest, onProgress?: (p: Progress) => void): Promise<{ response: SimulateResponse; columns: Columns }> {
    const r = await this.#w.simulateColumns(req, { onProgress }); // layout.names は time を含む
    return { response: r.response, columns: { names: r.layout.names.slice(1), points: r.layout.points, defaults: r.layout.defaults, data: r.columns.map(gapNonFinite) } };
  }
  // S322: ブラウザは逐次に落ちる（response.mode_note）。layout.names は time を含む
  async simulateMany(req: SimulateManyRequest, onProgress?: (p: Progress) => void): Promise<{ response: SimulateManyResponse; columns: Columns[] }> {
    const r = await this.#w.simulateMany(req, { onProgress });
    const columns = r.runs.map((run: { layout: { names: string[]; points: number; defaults?: string[] }; columns: Float64Array[] }) => ({ names: run.layout.names.slice(1), points: run.layout.points, defaults: run.layout.defaults, data: run.columns.map(gapNonFinite) }));
    return { response: r.response, columns };
  }
  cancel(): void {
    this.#w.cancel();
  }
  solvers(): Promise<SolverEntry[]> {
    return this.#w.solvers();
  }
  async tunableParameters(model: string): Promise<TunableParameter[]> {
    return (await this.#w.tunableParameters(model)).parameters ?? [];
  }
  async parameters(model: string): Promise<ModelParameter[]> {
    return (await this.#w.parameters(model)).parameters; // S248
  }
  anim3d(model: string, names: string[]): Promise<Anim3d> {
    return this.#w.anim3d(model, names); // S395
  }
  linearize(model: string, time?: number, parameters?: Record<string, number>): Promise<Linearization> {
    return this.#w.linearize(model, time, parameters); // S260
  }
  format(text: string, indent = 2, insertOrigin = true): Promise<string> {
    return this.#w.format(text, indent, insertOrigin); // wasm に設定ファイルは無い（S143）
  }
  lint(text: string): Promise<LintMessage[]> {
    return this.#w.lint(text);
  }
  libraryTree(prefix: string): Promise<TreeEntry[]> {
    return this.#w.libraryTree(prefix);
  }
  librarySearch(query: string): Promise<TreeEntry[]> {
    return this.#w.librarySearch(query);
  }
  librarySource(path: string): ReturnType<Backend["librarySource"]> {
    return this.#w.librarySource(path);
  }
  definition(file: string, line: number, character: number): Promise<Definition | null> {
    return this.#w.definition(file, line, character);
  }
  completion(file: string, line: number, character: number): Promise<CompletionEntry[]> {
    return this.#w.completion(file, line, character); // S171
  }
  references(file: string, line: number, character: number) {
    return this.#w.references(file, line, character); // S161
  }
  models(file: string): Promise<string[]> {
    return this.#w.models(file); // S170
  }
  movePart(cls: string, part: string, dx: number, dy: number, at: { file: string }) {
    return this.#w.movePart(cls, part, dx, dy, at); // S250
  }
  addConnect(cls: string, from: string, to: string, points: [number, number][], at: { file: string }) {
    return this.#w.addConnect(cls, from, to, points, at); // S261
  }
  addPart(cls: string, type: string, x: number, y: number, at: { file: string }) {
    return this.#w.addPart(cls, type, x, y, at); // S265
  }
  deletePart(cls: string, part: string, at: { file: string }) {
    return this.#w.deletePart(cls, part, at); // S281
  }
  setModifier(cls: string, modifiers: { part: string; name: string; value: string }[], at: { file: string }) {
    return this.#w.setModifier(cls, modifiers, at); // S294
  }
  deleteConnect(cls: string, from: string, to: string, at: { file: string }) {
    return this.#w.deleteConnect(cls, from, to, at); // S281
  }
  moveWaypoint(cls: string, from: string, to: string, index: number, dx: number, dy: number, at: { file: string }) {
    return this.#w.moveWaypoint(cls, from, to, index, dx, dy, at); // S299
  }
  addWaypoint(cls: string, from: string, to: string, index: number, x: number, y: number, ends: [[number, number], [number, number]], at: { file: string }) {
    return this.#w.addWaypoint(cls, from, to, index, x, y, ends, at); // S299
  }
  rename(file: string, line: number, character: number, newName: string) {
    return this.#w.rename(file, line, character, newName);
  }
  documentation(cls: string, at?: { file: string; line: number; character: number }): Promise<Documentation | null> {
    return this.#w.documentation(cls, at); // S232
  }
  icon(cls: string, at?: { file: string; line: number; character: number }): Promise<Icon | null> {
    return this.#w.icon(cls, at); // S244
  }
  diagram(cls: string, at?: { file: string; line: number; character: number }): Promise<Diagram | null> {
    return this.#w.diagram(cls, at); // S245
  }
  foldingRanges(file: string): Promise<{ startLine: number; endLine: number }[]> {
    return this.#w.foldingRanges(file); // S225
  }
  hover(file: string, line: number, character: number): Promise<Hover | null> {
    return this.#w.hover(file, line, character);
  }
  async exportFmu(model: string, fmiVersion: number): Promise<string | null> {
    return browserSave(`${model.replaceAll(".", "_")}-fmi${fmiVersion}.fmu`, await this.#w.exportFmu(model, fmiVersion)); // S144。名前は facade の `MeSources::file_name` と同じ（S189。版つき）
  }
  async openFile() {
    const f = await browserOpen();
    if (!f?.bytes) return f;
    const r = await this.#w.readResults(f.name, f.bytes); // S222。列は wasm から Float64Array
    return { name: f.name, text: "", columns: toColumns(r.layout, r.columns.map(gapNonFinite), r.parameters) };
  }
  saveFile = browserSave;
  saveBinary = browserSaveBinary;
}
