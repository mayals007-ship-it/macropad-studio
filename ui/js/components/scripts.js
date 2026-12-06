import { invoke } from "../api.js";
import { comboLabel, esc } from "../format.js";
import { captureNextKey } from "../keymap.js";
import { flushSave, scheduleSave } from "../persistence.js";
import { currentScript, state, update } from "../state.js";
import { showConfirm } from "./modal.js";
import { showToast } from "./toasts.js";

const STEP_TYPES = [
  { id: "launch", label: "Запустить программу", icon: "▶", group: "Приложения" },
  { id: "open_url", label: "Открыть ссылку", icon: "↗", group: "Приложения" },
  { id: "run_command", label: "Выполнить команду", icon: ">_", group: "Приложения" },
  { id: "hotkey", label: "Горячая клавиша", icon: "⌘", group: "Клавиши" },
  { id: "type_text", label: "Ввести текст", icon: "T", group: "Клавиши" },
  { id: "mouse_click", label: "Клик мышью", icon: "◉", group: "Мышь" },
  { id: "mouse_move", label: "Движение мыши", icon: "↗", group: "Мышь" },
  { id: "mouse_scroll", label: "Прокрутка", icon: "↕", group: "Мышь" },
  { id: "delay", label: "Пауза", icon: "⏱", group: "Система" },
  { id: "media", label: "Медиа-клавиша", icon: "♪", group: "Система" },
  { id: "notify", label: "Уведомление", icon: "◔", group: "Система" },
  { id: "focus_window", label: "Фокус на окно", icon: "▣", group: "Система" },
];

const MEDIA = [
  ["play", "Play / Pause"],
  ["mute", "Mute"],
  ["volumeup", "Громче"],
  ["volumedown", "Тише"],
  ["next", "Следующий трек"],
  ["prev", "Предыдущий трек"],
  ["stop", "Стоп"],
];

const GROUPS = ["Приложения", "Клавиши", "Мышь", "Система"];

function stepWord(count) {
  const mod10 = count % 10;
  const mod100 = count % 100;
  if (mod10 === 1 && mod100 !== 11) return "шаг";
  if (mod10 >= 2 && mod10 <= 4 && !(mod100 >= 12 && mod100 <= 14)) return "шага";
  return "шагов";
}

let hotkeyRecording = null;
let cancelHotkey = null;

function stepMeta(type) {
  return STEP_TYPES.find((step) => step.id === type) ?? STEP_TYPES[0];
}

function defaultStep(type) {
  switch (type) {
    case "launch":
      return { type, path: "", args: [], delayAfter: 0 };
    case "open_url":
      return { type, url: "https://", delayAfter: 0 };
    case "run_command":
      return { type, command: "", shell: "cmd", wait: true, delayAfter: 0 };
    case "hotkey":
      return { type, key: "c", modifiers: ["ctrl"], delayAfter: 0 };
    case "type_text":
      return { type, text: "", intervalMs: 0, delayAfter: 0 };
    case "delay":
      return { type, ms: 500 };
    case "mouse_click":
      return { type, button: "left", double: false, delayAfter: 0 };
    case "mouse_move":
      return { type, dx: 10, dy: 0, delayAfter: 0 };
    case "mouse_scroll":
      return { type, delta: 1, delayAfter: 0 };
    case "media":
      return { type, key: "play", delayAfter: 0 };
    case "notify":
      return { type, title: "MacroPad Studio", body: "", delayAfter: 0 };
    case "focus_window":
      return { type, title: "", delayAfter: 0 };
    default:
      return { type: "delay", ms: 500 };
  }
}

function stepSummary(step) {
  switch (step.type) {
    case "launch":
      return step.path || "Путь не указан";
    case "open_url":
      return step.url || "Ссылка не указана";
    case "run_command":
      return step.command || "Команда не указана";
    case "hotkey":
      return comboLabel(step.key, step.modifiers);
    case "type_text":
      return step.text ? `${step.text.slice(0, 40)}${step.text.length > 40 ? "…" : ""}` : "Текст не указан";
    case "delay":
      return `${Number(step.ms ?? 0)} мс`;
    case "mouse_click":
      return `Клик · ${step.button ?? "left"}${step.double ? " · двойной" : ""}`;
    case "mouse_move":
      return `Смещение ${step.dx ?? 0}, ${step.dy ?? 0}`;
    case "mouse_scroll":
      return `Прокрутка ${step.delta ?? 0}`;
    case "media":
      return MEDIA.find(([value]) => value === step.key)?.[1] ?? step.key;
    case "notify":
      return step.title || "Без заголовка";
    case "focus_window":
      return step.title || "Заголовок не указан";
    default:
      return step.type;
  }
}

function delayField(step, index) {
  if (step.type === "delay") return "";
  return `
    <label class="field step-delay">
      <span class="field-label">Пауза после, мс</span>
      <input class="text-input input-number" type="number" min="0" max="60000" step="50"
             value="${Number(step.delayAfter ?? 0)}" data-step-index="${index}" data-step-field="delayAfter">
    </label>
  `;
}

function hotkeyField(step, script, index) {
  const recording = hotkeyRecording?.scriptId === script.id && hotkeyRecording?.index === index;
  if (recording) {
    return `
      <div class="field">
        <span class="field-label">Комбинация</span>
        <div class="record-box is-recording">
          <span class="record-pulse"></span>
          <span class="record-text">Нажмите клавишу…</span>
          <button class="link-btn" type="button" data-action="cancel-hotkey">Отмена</button>
        </div>
      </div>
    `;
  }
  return `
    <div class="field">
      <span class="field-label">Комбинация</span>
      <div class="record-row">
        <div class="record-key">${esc(comboLabel(step.key, step.modifiers))}</div>
        <button class="btn btn-ghost btn-sm" type="button" data-action="record-hotkey" data-step-index="${index}">Записать</button>
      </div>
    </div>
  `;
}

function renderStepFields(step, script, index) {
  let fields = "";

  switch (step.type) {
    case "launch":
      fields = `
        <label class="field">
          <span class="field-label">Путь к программе</span>
          <input class="text-input" type="text" placeholder="C:\\Program Files\\App\\app.exe"
                 value="${esc(step.path ?? "")}" data-step-index="${index}" data-step-field="path">
        </label>
        <label class="field">
          <span class="field-label">Аргументы, по одному на строку</span>
          <textarea class="text-area" rows="2" data-step-index="${index}" data-step-field="args">${esc((step.args ?? []).join("\n"))}</textarea>
        </label>
      `;
      break;
    case "open_url":
      fields = `
        <label class="field">
          <span class="field-label">Ссылка</span>
          <input class="text-input" type="text" placeholder="https://example.com"
                 value="${esc(step.url ?? "")}" data-step-index="${index}" data-step-field="url">
        </label>
      `;
      break;
    case "run_command":
      fields = `
        <label class="field">
          <span class="field-label">Команда</span>
          <textarea class="text-area" rows="2" placeholder="echo привет" data-step-index="${index}" data-step-field="command">${esc(step.command ?? "")}</textarea>
        </label>
        <div class="field-grid">
          <label class="field">
            <span class="field-label">Оболочка</span>
            <select class="select-input" data-step-index="${index}" data-step-field="shell">
              <option value="cmd"${step.shell === "cmd" ? " selected" : ""}>cmd</option>
              <option value="powershell"${step.shell === "powershell" ? " selected" : ""}>PowerShell</option>
            </select>
          </label>
          <label class="check check-bottom">
            <input type="checkbox" ${step.wait ? "checked" : ""} data-step-index="${index}" data-step-field="wait">
            <span>Ждать завершения</span>
          </label>
        </div>
      `;
      break;
    case "hotkey":
      fields = hotkeyField(step, script, index);
      break;
    case "type_text":
      fields = `
        <label class="field">
          <span class="field-label">Текст</span>
          <textarea class="text-area" rows="3" data-step-index="${index}" data-step-field="text">${esc(step.text ?? "")}</textarea>
        </label>
        <label class="field">
          <span class="field-label">Интервал между символами, мс</span>
          <input class="text-input input-number" type="number" min="0" max="1000"
                 value="${Number(step.intervalMs ?? 0)}" data-step-index="${index}" data-step-field="intervalMs">
        </label>
      `;
      break;
    case "delay":
      fields = `
        <label class="field">
          <span class="field-label">Пауза, мс</span>
          <input class="text-input input-number" type="number" min="0" max="600000" step="50"
                 value="${Number(step.ms ?? 0)}" data-step-index="${index}" data-step-field="ms">
        </label>
      `;
      break;
    case "mouse_click":
      fields = `
        <div class="field-grid">
          <label class="field">
            <span class="field-label">Кнопка</span>
            <select class="select-input" data-step-index="${index}" data-step-field="button">
              ${["left", "right", "middle"]
                .map((button) => `<option value="${button}"${step.button === button ? " selected" : ""}>${button}</option>`)
                .join("")}
            </select>
          </label>
          <label class="check check-bottom">
            <input type="checkbox" ${step.double ? "checked" : ""} data-step-index="${index}" data-step-field="double">
            <span>Двойной клик</span>
          </label>
        </div>
      `;
      break;
    case "mouse_move":
      fields = `
        <div class="field-grid">
          <label class="field">
            <span class="field-label">Смещение X</span>
            <input class="text-input" type="number" value="${Number(step.dx ?? 0)}" data-step-index="${index}" data-step-field="dx">
          </label>
          <label class="field">
            <span class="field-label">Смещение Y</span>
            <input class="text-input" type="number" value="${Number(step.dy ?? 0)}" data-step-index="${index}" data-step-field="dy">
          </label>
        </div>
      `;
      break;
    case "mouse_scroll":
      fields = `
        <label class="field">
          <span class="field-label">Прокрутка</span>
          <input class="text-input input-number" type="number" min="-1000" max="1000" step="1"
                 value="${Number(step.delta ?? 0)}" data-step-index="${index}" data-step-field="delta">
        </label>
      `;
      break;
    case "media":
      fields = `
        <label class="field">
          <span class="field-label">Медиа-клавиша</span>
          <select class="select-input" data-step-index="${index}" data-step-field="key">
            ${MEDIA.map(
              ([value, label]) => `<option value="${value}"${step.key === value ? " selected" : ""}>${label}</option>`,
            ).join("")}
          </select>
        </label>
      `;
      break;
    case "notify":
      fields = `
        <label class="field">
          <span class="field-label">Заголовок</span>
          <input class="text-input" type="text" value="${esc(step.title ?? "")}" data-step-index="${index}" data-step-field="title">
        </label>
        <label class="field">
          <span class="field-label">Текст</span>
          <textarea class="text-area" rows="2" data-step-index="${index}" data-step-field="body">${esc(step.body ?? "")}</textarea>
        </label>
      `;
      break;
    case "focus_window":
      fields = `
        <label class="field">
          <span class="field-label">Часть заголовка окна</span>
          <input class="text-input" type="text" value="${esc(step.title ?? "")}" data-step-index="${index}" data-step-field="title">
        </label>
      `;
      break;
    default:
      fields = "";
  }

  return `${fields}${delayField(step, index)}`;
}

function renderStep(step, script, index, total) {
  const meta = stepMeta(step.type);
  return `
    <article class="step-card">
      <div class="step-head">
        <span class="step-index">${String(index + 1).padStart(2, "0")}</span>
        <span class="step-icon">${meta.icon}</span>
        <div class="step-title">
          <strong>${meta.label}</strong>
          <span>${esc(stepSummary(step))}</span>
        </div>
        <div class="step-actions">
          <button class="icon-btn" type="button" data-step-action="up" data-step-index="${index}" ${index === 0 ? "disabled" : ""} title="Выше">↑</button>
          <button class="icon-btn" type="button" data-step-action="down" data-step-index="${index}" ${index === total - 1 ? "disabled" : ""} title="Ниже">↓</button>
          <button class="icon-btn" type="button" data-step-action="duplicate" data-step-index="${index}" title="Дублировать">⧉</button>
          <button class="icon-btn danger" type="button" data-step-action="delete" data-step-index="${index}" title="Удалить">×</button>
        </div>
      </div>
      <div class="step-body">${renderStepFields(step, script, index)}</div>
    </article>
  `;
}

function renderAddStep() {
  return `
    <details class="add-step">
      <summary>+ Добавить шаг</summary>
      <div class="add-step-groups">
        ${GROUPS.map(
          (group) => `
            <div class="add-step-group">
              <span class="field-label">${group}</span>
              <div class="add-step-grid">
                ${STEP_TYPES.filter((step) => step.group === group)
                  .map(
                    (step) => `
                      <button class="add-step-btn" type="button" data-add-step="${step.id}">
                        <span class="add-step-icon">${step.icon}</span>
                        <span>${step.label}</span>
                      </button>
                    `,
                  )
                  .join("")}
              </div>
            </div>
          `,
        ).join("")}
      </div>
    </details>
  `;
}

function scriptBindings(script) {
  const bindings = [];
  for (const layer of state.draft.layers ?? []) {
    for (const control of layer.controls ?? []) {
      if (control.kind === "script" && control.scriptId === script.id) {
        bindings.push({ layer: layer.name, id: control.id, trigger: control.trigger });
      }
    }
  }
  return bindings;
}

function renderEditor(script) {
  if (!script) {
    return `
      <section class="script-editor script-editor-empty">
        <div class="empty-state">Выберите сценарий или создайте новый</div>
      </section>
    `;
  }

  const bindings = scriptBindings(script);

  return `
    <section class="script-editor">
      <div class="script-editor-head">
        <label class="field field-grow">
          <span class="field-label">Название сценария</span>
          <input class="text-input" data-script-name maxlength="60" value="${esc(script.name)}">
        </label>
        <label class="field">
          <span class="field-label">Если уже выполняется</span>
          <select class="select-input" data-script-concurrency>
            <option value="inherit"${script.concurrency === "inherit" ? " selected" : ""}>Как в настройках</option>
            <option value="restart"${script.concurrency === "restart" ? " selected" : ""}>Перезапустить</option>
            <option value="ignore"${script.concurrency === "ignore" ? " selected" : ""}>Игнорировать</option>
          </select>
        </label>
        <button class="btn btn-ghost" type="button" data-action="test-script">Тест</button>
        <button class="btn btn-ghost btn-danger" type="button" data-action="delete-script">Удалить</button>
      </div>

      <div class="binding-row">
        <span class="field-label">Привязки</span>
        ${
          bindings.length
            ? bindings
                .map(
                  (binding) => `
                    <span class="badge">
                      ${esc(binding.id)} · ${esc(binding.layer)}${binding.trigger ? ` · ${esc(binding.trigger)}` : ""}
                    </span>
                  `,
                )
                .join("")
            : `<span class="badge">Не привязан к кнопкам</span>`
        }
      </div>

      <div class="steps-head">
        <span class="field-label">Шаги</span>
        <span class="counter">${script.steps.length}</span>
      </div>

      <div class="steps-list">
        ${script.steps.length
          ? script.steps.map((step, index) => renderStep(step, script, index, script.steps.length)).join("")
          : `<div class="field-hint">Пока нет шагов. Добавьте первый — например, «Запустить программу».</div>`}
      </div>

      ${renderAddStep()}
    </section>
  `;
}

function renderList(scripts, selectedId) {
  return `
    <aside class="script-list-card">
      <div class="script-list-head">
        <span class="field-label">Сценарии</span>
        <span class="counter">${scripts.length}</span>
      </div>
      <input class="text-input" data-script-search placeholder="Поиск сценария…">
      <div class="script-list">
        ${
          scripts.length
            ? scripts
                .map(
                  (script) => `
                    <button class="script-item${script.id === selectedId ? " is-active" : ""}" type="button"
                            data-script-id="${esc(script.id)}" data-script-name="${esc(script.name.toLowerCase())}">
                      <span class="script-item-name">${esc(script.name)}</span>
                      <span class="script-item-meta">${script.steps.length} ${stepWord(script.steps.length)}</span>
                    </button>
                  `,
                )
                .join("")
            : `<div class="field-hint">Сценариев пока нет.</div>`
        }
      </div>
    </aside>
  `;
}

export function renderScriptsScreen() {
  const scripts = state.draft?.scripts ?? [];
  const script = currentScript();

  return `
    <section class="screen-head">
      <div>
        <span class="eyebrow">Автоматизация</span>
        <h1>Сценарии</h1>
        <p>Цепочки действий, запускаемые одной кнопкой.</p>
      </div>
      <button class="btn btn-primary" type="button" data-action="new-script">+ Новый сценарий</button>
    </section>
    <div class="scripts-layout">
      ${renderList(scripts, script?.id)}
      ${renderEditor(script)}
    </div>
  `;
}

function setScript(mutator) {
  const script = currentScript();
  if (!script) return;
  mutator(script);
  update({ draft: state.draft });
  scheduleSave();
}

async function addStep(type) {
  const script = currentScript();
  if (!script) return;

  if (type === "run_command") {
    const confirmed = await showConfirm({
      title: "Добавить выполнение команды?",
      confirmText: "Добавить",
      danger: true,
      body: `
        <p>Команда выполняется от твоего имени, с правами приложения.</p>
        <div class="modal-warning">
          Не добавляй команды, источник которых тебе неизвестен. Полный текст команды будет
          показан перед запуском сценария.
        </div>
      `,
    });
    if (!confirmed) return;
  }

  script.steps.push(defaultStep(type));
  update({ draft: state.draft });
  scheduleSave();
}

function stepAction(index, action) {
  const script = currentScript();
  if (!script) return;
  const step = script.steps[index];
  if (!step) return;

  if (action === "up" && index > 0) {
    [script.steps[index - 1], script.steps[index]] = [script.steps[index], script.steps[index - 1]];
  } else if (action === "down" && index < script.steps.length - 1) {
    [script.steps[index + 1], script.steps[index]] = [script.steps[index], script.steps[index + 1]];
  } else if (action === "duplicate") {
    script.steps.splice(index + 1, 0, JSON.parse(JSON.stringify(step)));
  } else if (action === "delete") {
    script.steps.splice(index, 1);
  } else {
    return;
  }

  update({ draft: state.draft });
  scheduleSave();
}

function stopHotkeyRecord(rerender = true) {
  if (cancelHotkey) {
    cancelHotkey();
    cancelHotkey = null;
  }
  hotkeyRecording = null;
  if (rerender) update({ draft: state.draft });
}

function startHotkeyRecord(script, index) {
  stopHotkeyRecord(false);
  hotkeyRecording = { scriptId: script.id, index };
  update({ draft: state.draft });

  cancelHotkey = captureNextKey(({ key, modifiers }) => {
    const target = state.draft.scripts.find((item) => item.id === hotkeyRecording?.scriptId);
    const step = target?.steps[hotkeyRecording.index];
    if (step && step.type === "hotkey") {
      step.key = key;
      step.modifiers = modifiers;
    }
    hotkeyRecording = null;
    cancelHotkey = null;
    update({ draft: state.draft });
    scheduleSave();
  });
}

function updateStepField(element) {
  const script = currentScript();
  const index = Number(element.dataset.stepIndex);
  const field = element.dataset.stepField;
  const step = script?.steps[index];
  if (!step) return;

  let value;
  if (element.type === "checkbox") {
    value = element.checked;
  } else if (element.dataset.stepField === "args") {
    value = element.value.split(/\r?\n/).map((line) => line.trim()).filter(Boolean);
  } else if (["delayAfter", "ms", "intervalMs", "dx", "dy", "delta"].includes(field)) {
    value = Number(element.value) || 0;
  } else {
    value = element.value;
  }

  step[field] = value;
  scheduleSave();
}

function bindScopedButton(root, selector, handler) {
  root.querySelectorAll(selector).forEach((element) => {
    element.addEventListener("click", () => handler(element));
  });
}

export function attachScripts(root) {
  root.querySelector('[data-action="new-script"]')?.addEventListener("click", () => {
    const id = crypto.randomUUID?.() ?? `script-${Date.now()}`;
    state.draft.scripts.push({
      id,
      name: "Новый сценарий",
      concurrency: "inherit",
      steps: [],
    });
    update({ draft: state.draft, selectedScriptId: id });
    scheduleSave();
  });

  root.querySelectorAll("[data-script-id]").forEach((element) => {
    element.addEventListener("click", () => {
      stopHotkeyRecord(false);
      update({ selectedScriptId: element.dataset.scriptId });
    });
  });

  root.querySelector("[data-script-search]")?.addEventListener("input", (event) => {
    const query = event.target.value.trim().toLowerCase();
    root.querySelectorAll(".script-item").forEach((item) => {
      item.hidden = query.length > 0 && !item.dataset.scriptName.includes(query);
    });
  });

  const nameInput = root.querySelector("[data-script-name]");
  if (nameInput) {
    nameInput.addEventListener("input", () => {
      const script = currentScript();
      if (!script) return;
      script.name = nameInput.value;
      scheduleSave();
    });
    nameInput.addEventListener("change", () => update({ draft: state.draft }));
  }

  root.querySelector("[data-script-concurrency]")?.addEventListener("change", (event) => {
    setScript((script) => {
      script.concurrency = event.target.value;
    });
  });

  root.querySelector('[data-action="test-script"]')?.addEventListener("click", async () => {
    const script = currentScript();
    if (!script) return;

    const commands = script.steps
      .filter((step) => step.type === "run_command" && step.command?.trim())
      .map((step) => step.command);

    if (commands.length) {
      const confirmed = await showConfirm({
        title: "Выполнить сценарий с командами?",
        confirmText: "Выполнить",
        danger: true,
        body: `
          <p>Будут выполнены команды от имени приложения:</p>
          <div class="modal-warning"><pre>${esc(commands.join("\n"))}</pre></div>
        `,
      });
      if (!confirmed) return;
    }

    try {
      await flushSave();
      await invoke("test_script", { id: script.id });
      showToast("Сценарий выполнен", "success");
    } catch (error) {
      showToast(String(error), "error", 10000);
    }
  });

  root.querySelector('[data-action="delete-script"]')?.addEventListener("click", () => {
    const script = currentScript();
    if (!script) return;
    if (!window.confirm(`Удалить сценарий «${script.name}»?`)) return;

    state.draft.scripts = state.draft.scripts.filter((item) => item.id !== script.id);
    for (const layer of state.draft.layers ?? []) {
      for (const control of layer.controls ?? []) {
        if (control.kind === "script" && control.scriptId === script.id) {
          control.kind = "native";
          control.action = { type: "none" };
          delete control.scriptId;
          delete control.trigger;
        }
      }
    }
    update({
      draft: state.draft,
      selectedScriptId: state.draft.scripts[0]?.id ?? null,
    });
    scheduleSave();
  });

  bindScopedButton(root, "[data-add-step]", (element) => addStep(element.dataset.addStep));

  bindScopedButton(root, "[data-step-action]", (element) => {
    stepAction(Number(element.dataset.stepIndex), element.dataset.stepAction);
  });

  bindScopedButton(root, '[data-action="record-hotkey"]', (element) => {
    const script = currentScript();
    if (script) startHotkeyRecord(script, Number(element.dataset.stepIndex));
  });

  root.querySelector('[data-action="cancel-hotkey"]')?.addEventListener("click", () => stopHotkeyRecord());

  root.querySelectorAll("[data-step-field]").forEach((element) => {
    if (element.tagName === "SELECT" || element.type === "checkbox") {
      element.addEventListener("change", () => {
        updateStepField(element);
        update({ draft: state.draft });
      });
    } else {
      element.addEventListener("input", () => updateStepField(element));
      element.addEventListener("change", () => update({ draft: state.draft }));
    }
  });
}
