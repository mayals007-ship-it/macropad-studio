export const state = {
  draft: null,
  applied: null,
  device: null,
  validation: [],
  selectedId: "btn-1",
  selectedScriptId: null,
  screen: "keys",
  layer: 0,
  activeLayer: 0,
  busy: false,
  readback: null,
  backupPath: null,
  warnings: [],
};

const subscribers = new Set();

export function subscribe(fn) {
  subscribers.add(fn);
  return () => subscribers.delete(fn);
}

export function update(patch) {
  Object.assign(state, patch);
  subscribers.forEach((fn) => fn(state));
}

export function selectControl(id) {
  if (state.selectedId === id) return;
  update({ selectedId: id });
}

export function currentLayer() {
  return state.draft?.layers?.[state.layer] ?? null;
}

export function currentControl() {
  const layer = currentLayer();
  if (!layer) return null;
  return layer.controls.find((control) => control.id === state.selectedId) ?? layer.controls[0] ?? null;
}

export function currentScript() {
  const scripts = state.draft?.scripts ?? [];
  return scripts.find((script) => script.id === state.selectedScriptId) ?? scripts[0] ?? null;
}

export function isDirty() {
  if (!state.draft || !state.applied) return false;
  return JSON.stringify(state.draft) !== JSON.stringify(state.applied);
}
