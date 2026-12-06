const tauri = window.__TAURI__;

export function hasTauri() {
  return Boolean(tauri?.core?.invoke);
}

export async function invoke(command, args) {
  if (!hasTauri()) {
    throw new Error("Tauri API недоступен");
  }
  return tauri.core.invoke(command, args);
}

export async function listen(event, handler) {
  if (!tauri?.event?.listen) return () => {};
  return tauri.event.listen(event, handler);
}
