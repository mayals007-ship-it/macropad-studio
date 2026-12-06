import { invoke } from "./api.js";
import { state } from "./state.js";
import { showToast } from "./components/toasts.js";

let timer = null;

export function scheduleSave() {
  if (!state.draft) return;
  if (timer) clearTimeout(timer);
  timer = setTimeout(() => {
    flushSave().catch(() => {});
  }, 400);
}

export async function flushSave() {
  if (!state.draft) return;
  if (timer) {
    clearTimeout(timer);
    timer = null;
  }
  try {
    await invoke("save_draft", { config: state.draft });
  } catch (error) {
    showToast(`Не удалось сохранить черновик: ${error}`, "error", 8000);
    throw error;
  }
}
