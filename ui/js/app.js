import { hasTauri, invoke, listen } from "./api.js";
import { isDirty, state, subscribe, update } from "./state.js";
import { attachKeypad, renderKeypad } from "./components/keypad.js";
import { attachLighting, renderLightingScreen } from "./components/lighting.js";
import { attachScripts, renderScriptsScreen } from "./components/scripts.js";
import { attachSettings, renderSettingsScreen } from "./components/settings.js";
import { attachDevice, renderDeviceScreen } from "./components/device.js";
import { showConfirm } from "./components/modal.js";
import { showToast } from "./components/toasts.js";
import { flushSave, scheduleSave } from "./persistence.js";
import { esc } from "./format.js";

const screens = {
  keys: {
    eyebrow: "Настройка",
    title: "Кнопки",
    subtitle: "Что делает каждая клавиша и энкодер.",
  },
  lighting: {
    eyebrow: "Оформление",
    title: "Подсветка",
    subtitle: "Режим и цвет, которые понимает прошивка.",
  },
  scripts: {
    eyebrow: "Автоматизация",
    title: "Сценарии",
    subtitle: "Цепочки действий, запускаемые одной кнопкой.",
  },
  device: {
    eyebrow: "Железо",
    title: "Устройство",
    subtitle: "Состояние, чтение конфигурации и бэкап.",
  },
  settings: {
    eyebrow: "Приложение",
    title: "Настройки",
    subtitle: "Автозапуск, трей и поведение.",
  },
};

const main = document.getElementById("main");
const statusPill = document.getElementById("device-status");
const statusText = document.getElementById("device-status-text");
const writeButton = document.getElementById("btn-write");
const detectButton = document.getElementById("btn-detect");
const hint = document.getElementById("hint");
const agentStatus = document.getElementById("agent-status");

function render() {
  const screen = screens[state.screen] ?? screens.keys;
  if (!state.draft) {
    renderLoading(screen);
    return;
  }

  if (state.screen === "keys") {
    renderKeys(screen);
  } else if (state.screen === "lighting") {
    renderLighting();
  } else if (state.screen === "scripts") {
    renderScripts();
  } else if (state.screen === "settings") {
    renderSettings();
  } else if (state.screen === "device") {
    renderDevice();
  } else {
    renderPlaceholder(screen);
  }
  renderChrome();
}

function renderLoading(screen) {
  main.innerHTML = `
    <section class="screen-head">
      <div>
        <span class="eyebrow">${esc(screen.eyebrow)}</span>
        <h1>${esc(screen.title)}</h1>
        <p>${esc(screen.subtitle)}</p>
      </div>
    </section>
    <section class="placeholder-card">
      <div class="placeholder-icon">◇</div>
      <div>
        <div class="placeholder-title">Загружаю конфигурацию</div>
        <div class="placeholder-text">Читаю настройки из локального профиля.</div>
      </div>
    </section>
  `;
}

function renderKeys(screen) {
  main.innerHTML = `
    <section class="screen-head">
      <div>
        <span class="eyebrow">${esc(screen.eyebrow)}</span>
        <h1>${esc(screen.title)}</h1>
        <p>${esc(screen.subtitle)}</p>
      </div>
      <div class="layer-tabs">${renderLayerTabs()}</div>
    </section>
    ${renderKeypad()}
  `;
  attachKeypad(main);
  main.querySelectorAll("[data-layer]").forEach((element) => {
    element.addEventListener("click", () => update({ layer: Number(element.dataset.layer) }));
  });
  main.querySelector("[data-add-layer]")?.addEventListener("click", addLayer);
  main.querySelector("[data-remove-layer]")?.addEventListener("click", removeLayer);
  main.querySelector("[data-activate-layer]")?.addEventListener("click", activateLayer);
  const layerName = main.querySelector("[data-layer-name]");
  if (layerName) {
    layerName.addEventListener("input", () => {
      const layer = state.draft?.layers?.[state.layer];
      if (!layer) return;
      layer.name = layerName.value;
      scheduleSave();
    });
    layerName.addEventListener("change", () => update({ draft: state.draft }));
  }
}

function renderLayerTabs() {
  const layers = state.draft?.layers ?? [];
  const activeIndex = Math.min(state.activeLayer ?? 0, Math.max(layers.length - 1, 0));
  const chips = layers
    .map(
      (layer, index) => `
        <button class="layer-chip${index === state.layer ? " is-active" : ""}" type="button" data-layer="${index}"
                title="${index === activeIndex && layers.length > 1 ? "Активный слой" : "Редактировать слой"}">
          ${index === activeIndex && layers.length > 1 ? `<span class="layer-live-dot"></span>` : ""}
          ${esc(layer.name || `Слой ${index + 1}`)}
        </button>
      `,
    )
    .join("");
  const add =
    layers.length < 3
      ? `<button class="layer-chip layer-chip-add" type="button" data-add-layer title="Добавить виртуальный слой">+ Слой</button>`
      : "";
  const remove =
    layers.length > 1 && state.layer > 0
      ? `<button class="layer-chip layer-chip-remove" type="button" data-remove-layer title="Удалить текущий слой">− Слой</button>`
      : "";
  return chips + add + remove;
}

function addLayer() {
  if (!state.draft) return;
  const layers = state.draft.layers ?? (state.draft.layers = []);
  if (layers.length >= 3) return;
  const used = new Set(layers.map((layer) => layer.id));
  let number = 1;
  while (used.has(`layer-${number}`)) number += 1;
  const source = layers[state.layer] ?? layers[0];
  if (!source) return;

  const clone = JSON.parse(JSON.stringify(source));
  clone.id = `layer-${number}`;
  clone.name = `Слой ${number}`;
  for (const control of clone.controls ?? []) {
    if (control.kind === "script") control.trigger = null;
    if (
      control.kind === "layer_switch" &&
      control.action?.type === "set" &&
      !layers.some((layer) => layer.id === control.action.layerId)
    ) {
      control.action = { type: "next" };
    }
  }
  layers.push(clone);
  update({ draft: state.draft, layer: layers.length - 1 });
  scheduleSave();
}

async function removeLayer() {
  if (!state.draft) return;
  const layers = state.draft.layers ?? [];
  if (layers.length <= 1 || state.layer <= 0) return;
  const removed = layers[state.layer];
  const ok = await showConfirm({
    title: "Удалить слой?",
    confirmText: "Удалить",
    danger: true,
    body: `<p>Слой «${esc(removed.name)}» будет удалён из черновика. Записанная в макропад конфигурация не изменится до нажатия «Записать».</p>`,
  });
  if (!ok) return;

  layers.splice(state.layer, 1);
  const stillVirtual = layers.length > 1;
  for (const layer of layers) {
    for (const control of layer.controls ?? []) {
      if (control.kind !== "layer_switch") continue;
      if (!stillVirtual) {
        control.kind = "native";
        control.action = { type: "none" };
        delete control.scriptId;
        delete control.trigger;
      } else if (control.action?.type === "set" && control.action.layerId === removed.id) {
        control.action = { type: "next" };
      }
    }
  }
  update({ draft: state.draft, layer: Math.max(0, Math.min(state.layer, layers.length - 1)) });
  scheduleSave();
}

async function activateLayer() {
  if (!state.draft) return;
  if (state.layer >= (state.applied?.layers?.length ?? 1)) {
    showToast("Сначала запишите конфигурацию в макропад", "error");
    return;
  }
  try {
    const index = await invoke("set_active_layer", { index: state.layer });
    update({ activeLayer: index });
  } catch (error) {
    showToast(String(error), "error", 8000);
  }
}

function renderLighting() {
  main.innerHTML = renderLightingScreen();
  attachLighting(main);
}

function renderScripts() {
  main.innerHTML = renderScriptsScreen();
  attachScripts(main);
}

function renderSettings() {
  main.innerHTML = renderSettingsScreen();
  attachSettings(main);
}

function renderDevice() {
  main.innerHTML = renderDeviceScreen();
  attachDevice(main);
}

function renderPlaceholder(screen) {
  main.innerHTML = `
    <section class="screen-head">
      <div>
        <span class="eyebrow">${esc(screen.eyebrow)}</span>
        <h1>${esc(screen.title)}</h1>
        <p>${esc(screen.subtitle)}</p>
      </div>
    </section>
    <section class="placeholder-card">
      <div class="placeholder-icon">◇</div>
      <div>
        <div class="placeholder-title">${esc(screen.title)}</div>
        <div class="placeholder-text">Этот раздел появится в следующем шаге сборки.</div>
      </div>
    </section>
  `;
}

function renderChrome() {
  const connected = Boolean(state.device?.connected);
  statusPill.classList.toggle("is-online", connected);
  statusPill.classList.toggle("is-offline", !connected && state.device != null);
  statusText.textContent = connected ? "Подключён" : "Не найден";
  statusPill.title = state.device?.error ?? (connected ? "Макропад подключён" : "Макропад не найден");

  writeButton.disabled = !state.draft || state.busy;
  writeButton.textContent = state.busy ? "Записываю…" : "Записать";

  const errors = state.validation?.length ?? 0;
  if (errors > 0) {
    hint.textContent = `Ошибок в конфигурации: ${errors}`;
  } else if (isDirty()) {
    hint.textContent = "Есть неприменённые изменения";
  } else {
    hint.textContent = "Ctrl+Enter — записать";
  }

  agentStatus.textContent = state.warnings.length
    ? "Агент: предупреждение"
    : "Агент работает";

  applyTheme(state.draft?.settings?.theme ?? document.documentElement.dataset.theme ?? "dark");
}

function applyTheme(theme) {
  const value = theme === "light" ? "light" : "dark";
  document.documentElement.dataset.theme = value;
  try {
    localStorage.setItem("macropad-theme", value);
  } catch {}
  document.querySelectorAll("[data-theme-choice]").forEach((button) => {
    button.classList.toggle("is-active", button.dataset.themeChoice === value);
  });
}

function setTheme(theme) {
  const value = theme === "light" ? "light" : "dark";
  applyTheme(value);
  if (!state.draft) return;
  state.draft.settings.theme = value;
  update({ draft: state.draft });
  scheduleSave();
}

async function detect() {
  try {
    const device = await invoke("detect_device");
    update({ device });
    showToast(
      device.connected ? "Макропад найден" : "Макропад не найден",
      device.connected ? "success" : "error",
    );
  } catch (error) {
    showToast(String(error), "error");
  }
}

async function writeToDevice() {
  if (!state.draft || state.busy) return;

  if (state.validation?.length) {
    showToast(
      `Исправьте ошибки конфигурации: ${state.validation
        .slice(0, 3)
        .map((error) => `${error.path}: ${error.message}`)
        .join("; ")}`,
      "error",
      10000,
    );
    return;
  }

  const layers = state.draft.layers;
  const virtual = layers.length > 1;
  const controls = layers.reduce((sum, layer) => sum + layer.controls.length, 0);
  const scriptBindings = layers
    .flatMap((layer) => layer.controls)
    .filter((control) => control.kind === "script").length;
  const layerSwitches = layers
    .flatMap((layer) => layer.controls)
    .filter((control) => control.kind === "layer_switch").length;
  const commands = (state.draft.scripts ?? [])
    .flatMap((script) => script.steps)
    .filter((step) => step.type === "run_command" && step.command?.trim())
    .map((step) => step.command);

  const ok = await showConfirm({
    title: "Записать конфигурацию?",
    confirmText: "Записать",
    danger: true,
    body: `
      <p>В макропад будет записано:</p>
      <ul>
        ${
          virtual
            ? `<li><strong>9</strong> служебных триггеров на аппаратный слой + <strong>${layers.length}</strong> виртуальных слоя (<strong>${controls}</strong> назначений)</li>`
            : `<li><strong>${controls}</strong> назначений на <strong>1</strong> слое</li>`
        }
        <li>подсветка слоя 1: <strong>${esc(layers[0]?.led?.mode ?? "—")}</strong> / <strong>${esc(layers[0]?.led?.color ?? "—")}</strong></li>
        <li><strong>${scriptBindings}</strong> привязок к сценариям${layerSwitches ? `, <strong>${layerSwitches}</strong> переключателей слоёв` : ""}</li>
      </ul>
      ${
        virtual
          ? `<div class="modal-warning">Виртуальные слои работают через агента: все 9 контролов будут отправлять служебные триггеры, а приложение должно быть запущено. Пока оно закрыто, кнопки макропада не будут выполнять действия виртуальных слоёв.</div>`
          : ""
      }
      ${
        commands.length
          ? `<div class="modal-warning">В сценариях есть команды, которые будут выполнены при запуске:<pre>${esc(commands.join("\n"))}</pre></div>`
          : ""
      }
      <div class="modal-warning">
        Текущая конфигурация макропада будет перезаписана. Перед записью приложение попробует
        сохранить бэкап в папку backups. Если прошивка не отдаёт конфигурацию, бэкап не создастся.
      </div>
    `,
  });
  if (!ok) return;

  update({ busy: true });
  try {
    await flushSave();
    const report = await invoke("write_device");
    const updatedDraft = report.draft ?? state.draft;
    update({
      draft: updatedDraft,
      applied: JSON.parse(JSON.stringify(updatedDraft)),
      activeLayer: 0,
      layer: Math.min(state.layer, updatedDraft.layers.length - 1),
      busy: false,
      validation: [],
      readback: report.readback ?? state.readback,
      backupPath: report.backupPath ?? state.backupPath,
      warnings: [...state.warnings, ...(report.warnings ?? [])],
    });
    showToast(`Записано: ${report.bindings} привязок`, "success");
    if (report.verified === false) {
      showToast("Записано, но проверка чтением не совпала", "error", 10000);
    }
    if (report.warnings?.length) {
      showToast(`Предупреждения: ${report.warnings.join("; ")}`, "error", 12000);
    }
  } catch (error) {
    update({ busy: false });
    showToast(String(error), "error", 8000);
  }
}

function renderFatal(message) {
  main.innerHTML = `
    <section class="screen-head">
      <div>
        <span class="eyebrow">Ошибка</span>
        <h1>Не удалось запустить</h1>
        <p>${esc(message)}</p>
      </div>
    </section>
    <section class="placeholder-card">
      <div class="placeholder-icon">!</div>
      <div>
        <div class="placeholder-title">Проверьте установку</div>
        <div class="placeholder-text">${esc(message)}</div>
      </div>
    </section>
  `;
}

async function init() {
  if (!hasTauri()) {
    renderFatal("Tauri API недоступен. Запустите приложение через cargo run.");
    return;
  }

  try {
    const snapshot = await invoke("get_state");
    update({
      draft: snapshot.draft,
      applied: snapshot.applied,
      device: snapshot.device,
      activeLayer: snapshot.activeLayer ?? 0,
      validation: snapshot.validation ?? [],
      selectedId:
        snapshot.draft?.layers?.[0]?.controls?.[0]?.id ?? "btn-1",
      selectedScriptId: snapshot.draft?.scripts?.[0]?.id ?? null,
      readback: snapshot.readback ?? null,
      backupPath: snapshot.backupPath ?? null,
      warnings: snapshot.warnings ?? [],
    });

    applyTheme(snapshot.draft?.settings?.theme ?? "dark");

    if (snapshot.warnings?.length) {
      showToast(snapshot.warnings.join("\n"), "error", 12000);
    }

    listen("device-status", (event) => update({ device: event.payload })).catch(() => {});
    listen("layer-changed", (event) => update({ activeLayer: event.payload?.index ?? 0 })).catch(() => {});
    listen("script-error", (event) => showToast(String(event.payload), "error", 10000)).catch(() => {});
  } catch (error) {
    renderFatal(String(error));
  }
}

document.querySelectorAll(".nav-item").forEach((item) => {
  item.addEventListener("click", () => {
    document.querySelectorAll(".nav-item").forEach((nav) => nav.classList.remove("is-active"));
    item.classList.add("is-active");
    update({ screen: item.dataset.screen });
  });
});

const appWindow =
  window.__TAURI__?.window?.getCurrentWindow?.() ??
  window.__TAURI__?.window?.getCurrent?.() ??
  null;

document.querySelectorAll("[data-window-action]").forEach((button) => {
  button.addEventListener("click", () => {
    if (!appWindow) return;
    const action = button.dataset.windowAction;
    if (action === "minimize") appWindow.minimize?.().catch(() => {});
    if (action === "maximize") appWindow.toggleMaximize?.().catch(() => {});
    if (action === "close") appWindow.close?.().catch(() => {});
  });
});

document.querySelectorAll("[data-theme-choice]").forEach((button) => {
  button.addEventListener("click", () => setTheme(button.dataset.themeChoice));
});

applyTheme(document.documentElement.dataset.theme ?? "dark");

document.querySelector(".topbar")?.addEventListener("dblclick", (event) => {
  if (event.target.closest("button")) return;
  appWindow?.toggleMaximize?.().catch(() => {});
});

detectButton.addEventListener("click", detect);
writeButton.addEventListener("click", writeToDevice);
window.addEventListener("validation-changed", renderChrome);
window.addEventListener("keydown", (event) => {
  if (event.ctrlKey && event.key === "Enter") {
    event.preventDefault();
    writeToDevice();
  }
});

subscribe(render);
render();
init();
