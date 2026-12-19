import { currentControl, currentLayer, state, update } from "../state.js";
import { comboLabel, controlTrigger, esc, formatAction } from "../format.js";
import { keyOptionsHtml, modifierButtons } from "../keylist.js";
import { scheduleSave } from "../persistence.js";

const TYPES = [
  { id: "key", label: "Клавиша" },
  { id: "sequence", label: "Нажатия" },
  { id: "media", label: "Медиа" },
  { id: "mouse", label: "Мышь" },
  { id: "none", label: "Ничего" },
  { id: "script", label: "Сценарий" },
  { id: "layer", label: "Слой" },
];

const MEDIA = [
  ["play", "Play / Pause"],
  ["mute", "Mute"],
  ["volumeup", "Громче"],
  ["volumedown", "Тише"],
  ["next", "Следующий трек"],
  ["prev", "Предыдущий трек"],
  ["stop", "Стоп"],
  ["brightnessup", "Ярче"],
  ["brightnessdown", "Тусклее"],
  ["calculator", "Калькулятор"],
  ["screenlock", "Блокировка"],
];

let sequenceDraft = { controlId: null, key: "a", modifiers: [] };

function ensureSequenceDraft(control) {
  if (sequenceDraft.controlId !== control.id) {
    sequenceDraft = { controlId: control.id, key: "a", modifiers: [] };
  }
  return sequenceDraft;
}

function actionOf(control) {
  return control?.kind === "native" && control.action ? control.action : { type: "none" };
}

function makeNative(control, action) {
  control.kind = "native";
  control.action = action;
  delete control.scriptId;
  delete control.trigger;
}

function ensureSequence(control) {
  makeNative(control, control.action?.type === "sequence" ? control.action : { type: "sequence", chords: [], delayMs: 0 });
  control.action.chords ??= [];
  control.action.delayMs ??= 0;
  return control.action;
}

function defaultAction(type) {
  switch (type) {
    case "key":
      return { type: "key", key: "c", modifiers: ["ctrl"] };
    case "sequence":
      return { type: "sequence", chords: [], delayMs: 0 };
    case "media":
      return { type: "media", key: "play" };
    case "mouse":
      return { type: "mouse", action: { type: "wheel", delta: 1, modifiers: [] } };
    case "none":
    default:
      return { type: "none" };
  }
}

function switchType(type) {
  const control = currentControl();
  if (!control) return;

  if (type === "script") {
    if (control.kind === "script") return;
    control.kind = "script";
    control.scriptId = control.scriptId || state.draft.scripts?.[0]?.id || "";
    control.trigger = control.trigger ?? null;
    delete control.action;
  } else if (type === "layer") {
    if (control.kind === "layer_switch") return;
    control.kind = "layer_switch";
    control.action = { type: "next" };
    delete control.scriptId;
    delete control.trigger;
  } else {
    if (control.kind === "native" && control.action?.type === type) return;
    makeNative(control, defaultAction(type));
  }

  update({ draft: state.draft });
  scheduleSave();
}

function renderTypeSwitcher(activeType, showLayer) {
  return `
    <div class="segmented" role="group" aria-label="Тип действия">
      ${TYPES.filter((type) => type.id !== "layer" || showLayer)
        .map(
          (type) => `
          <button class="seg-btn${type.id === activeType ? " is-active" : ""}" type="button" data-action-type="${type.id}">
            ${type.label}
          </button>
        `,
        )
        .join("")}
    </div>
  `;
}

function renderKeyBody(control, action) {
  return `
    <div class="field">
      <span class="field-label">Модификаторы</span>
      <div class="mod-row">${modifierButtons(action.modifiers ?? [], "data-key-mod")}</div>
    </div>
    <label class="field">
      <span class="field-label">Клавиша</span>
      <select class="select-input" data-key-select>${keyOptionsHtml(action.key)}</select>
    </label>
    <div class="field-hint">
      Выберите модификаторы и одну клавишу вручную — комбинация обновляется сразу.
    </div>
  `;
}

function renderSequenceBody(control, action) {
  const chords = action.chords ?? [];
  const draft = ensureSequenceDraft(control);

  return `
    <div class="field">
      <div class="field-head">
        <span class="field-label">Нажатия</span>
        <span class="counter">${chords.length}/18</span>
      </div>
      ${
        chords.length
          ? `<div class="sequence-list">${chords
              .map(
                (chord, index) => `
                  <div class="sequence-item">
                    <span class="sequence-index">${String(index + 1).padStart(2, "0")}</span>
                    <span class="sequence-combo">${esc(comboLabel(chord.key, chord.modifiers))}</span>
                    <button class="icon-btn" type="button" data-chord-remove="${index}" aria-label="Удалить">×</button>
                  </div>
                `,
              )
              .join("")}</div>`
          : `<div class="field-hint">Пока нет нажатий. Выберите клавишу и добавьте первое.</div>`
      }

      <div class="manual-chord">
        <span class="field-label">Добавить нажатие</span>
        <div class="mod-row">${modifierButtons(draft.modifiers, "data-seq-mod")}</div>
        <div class="manual-row">
          <select class="select-input" data-seq-key>${keyOptionsHtml(draft.key)}</select>
          <button class="btn btn-primary btn-sm" type="button" data-action="add-chord" ${chords.length >= 18 ? "disabled" : ""}>
            + Добавить
          </button>
        </div>
      </div>

      <label class="field field-inline">
        <span class="field-label">Задержка между шагами, мс</span>
        <input class="text-input input-number" type="number" min="0" max="6000" step="10"
               value="${Number(action.delayMs ?? 0)}" data-sequence-delay>
      </label>
    </div>
  `;
}

function renderMediaBody(action) {
  return `
    <label class="field">
      <span class="field-label">Медиа-клавиша</span>
      <select class="select-input" data-media>
        ${MEDIA.map(
          ([value, label]) => `<option value="${value}"${action.key === value ? " selected" : ""}>${label}</option>`,
        ).join("")}
      </select>
    </label>
  `;
}

function renderMouseMods(modifiers = []) {
  return `
    <div class="field">
      <span class="field-label">Модификаторы</span>
      <div class="check-row">
        ${[["ctrl", "Ctrl"], ["shift", "Shift"], ["alt", "Alt"]]
          .map(
            ([value, label]) => `
              <label class="check">
                <input type="checkbox" data-mouse-mod="${value}" ${modifiers.includes(value) ? "checked" : ""}>
                <span>${label}</span>
              </label>
            `,
          )
          .join("")}
      </div>
    </div>
  `;
}

function renderMouseBody(action) {
  const mouse = action.action ?? { type: "wheel", delta: 1, modifiers: [] };
  const mods = renderMouseMods(mouse.modifiers ?? []);
  const type = mouse.type ?? "wheel";

  let fields = "";
  if (type === "wheel") {
    fields = `
      <label class="field">
        <span class="field-label">Шаги колеса</span>
        <input class="text-input input-number" type="number" min="-128" max="128" step="1"
               value="${Number(mouse.delta ?? 1)}" data-mouse-delta>
      </label>
    `;
  } else if (type === "click") {
    fields = `
      <label class="field">
        <span class="field-label">Кнопка</span>
        <select class="select-input" data-mouse-button>
          ${["left", "right", "middle"]
            .map((button) => `<option value="${button}"${mouse.button === button ? " selected" : ""}>${button}</option>`)
            .join("")}
        </select>
      </label>
    `;
  } else {
    fields = `
      <div class="field-grid">
        <label class="field">
          <span class="field-label">Смещение X</span>
          <input class="text-input" type="number" min="-127" max="127" value="${Number(mouse.dx ?? 10)}" data-mouse-dx>
        </label>
        <label class="field">
          <span class="field-label">Смещение Y</span>
          <input class="text-input" type="number" min="-127" max="127" value="${Number(mouse.dy ?? 0)}" data-mouse-dy>
        </label>
      </div>
    `;
  }

  return `
    <label class="field">
      <span class="field-label">Действие мыши</span>
      <select class="select-input" data-mouse-type>
        <option value="wheel"${type === "wheel" ? " selected" : ""}>Колесо</option>
        <option value="click"${type === "click" ? " selected" : ""}>Клик</option>
        <option value="move"${type === "move" ? " selected" : ""}>Перемещение</option>
      </select>
    </label>
    ${fields}
    ${mods}
  `;
}

function renderScriptBody(control) {
  const scripts = state.draft.scripts ?? [];
  const virtual = (state.draft.layers?.length ?? 0) > 1;
  const trigger = virtual ? controlTrigger(control.id) : control.trigger;
  if (!scripts.length) {
    return `
      <div class="hint-warn">
        Сценариев пока нет. Создайте их в разделе «Сценарии», затем вернитесь сюда.
      </div>
    `;
  }

  return `
    <label class="field">
      <span class="field-label">Сценарий</span>
      <select class="select-input" data-script>
        <option value="">Выберите сценарий…</option>
        ${scripts
          .map(
            (script) => `<option value="${esc(script.id)}"${control.scriptId === script.id ? " selected" : ""}>${esc(script.name)}</option>`,
          )
          .join("")}
      </select>
    </label>
    <div class="badge-row">
      <span class="badge badge-agent">нужен агент</span>
      <span class="badge">${trigger ? esc(trigger) : "триггер будет назначен при записи"}</span>
    </div>
  `;
}

function renderLayerSwitchBody(control) {
  const layers = state.draft.layers ?? [];
  const action = control?.action ?? { type: "next" };
  return `
    <label class="field">
      <span class="field-label">Переключение слоя</span>
      <select class="select-input" data-layer-action>
        <option value="next"${action.type === "next" ? " selected" : ""}>Следующий слой</option>
        <option value="prev"${action.type === "prev" ? " selected" : ""}>Предыдущий слой</option>
        ${layers
          .map(
            (layer, index) => `
              <option value="set:${esc(layer.id)}"${action.type === "set" && action.layerId === layer.id ? " selected" : ""}>
                Слой: ${esc(layer.name || `Слой ${index + 1}`)}
              </option>
            `,
          )
          .join("")}
      </select>
    </label>
    <div class="badge-row">
      <span class="badge badge-agent">нужен агент</span>
      <span class="badge">${layers.length > 1 ? `слоёв: ${layers.length}` : "добавьте второй слой"}</span>
    </div>
    <div class="field-hint">
      При нажатии агент переключит активный виртуальный слой. Подсветка макропада сменится на цвет выбранного слоя.
    </div>
  `;
}

function renderBody(control) {
  if (control.kind === "script") return renderScriptBody(control);
  if (control.kind === "layer_switch") return renderLayerSwitchBody(control);
  const action = actionOf(control);
  switch (action.type) {
    case "key":
      return renderKeyBody(control, action);
    case "sequence":
      return renderSequenceBody(control, action);
    case "media":
      return renderMediaBody(action);
    case "mouse":
      return renderMouseBody(action);
    case "none":
      return `<div class="field-hint">Кнопка ничего не делает. Это удобно для «пустого» места на макропаде.</div>`;
    default:
      return "";
  }
}

export function renderInspector(layer) {
  const control = currentControl() ?? layer?.controls?.[0];
  if (!control) {
    return `<aside class="inspector"><div class="inspector-empty">Выберите контрол</div></aside>`;
  }

  const layers = state.draft.layers ?? [];
  const virtual = layers.length > 1;
  const activeType =
    control.kind === "script"
      ? "script"
      : control.kind === "layer_switch"
        ? "layer"
        : actionOf(control).type;

  return `
    <aside class="inspector" id="inspector">
      <div class="inspector-head">
        <span class="eyebrow">Выбрано</span>
        <div class="inspector-title-row">
          <h3>${esc(control.label)}</h3>
          <span class="control-id">${esc(control.id)}</span>
        </div>
      </div>

      <label class="field">
        <span class="field-label">Название</span>
        <input class="text-input" data-label maxlength="40" value="${esc(control.label)}">
      </label>

      ${renderTypeSwitcher(activeType, virtual || activeType === "layer")}
      <div class="inspector-body">${renderBody(control)}</div>
      ${
        virtual
          ? `<div class="inspector-hint">Виртуальный слой: кнопки и энкодер отправляют служебные триггеры агенту, поэтому приложение должно быть запущено.</div>`
          : ""
      }

      <div class="inspector-footer">
        <span class="inspector-summary">${esc(formatAction(control, layers))}</span>
        <button class="btn btn-ghost btn-sm" type="button" data-action="reset">Сбросить</button>
      </div>
    </aside>
  `;
}

function updateControl(mutator, { rerender = true } = {}) {
  const control = currentControl();
  if (!control) return;
  mutator(control);
  scheduleSave();
  if (rerender) update({ draft: state.draft });
}

export function attachInspector(root) {
  const inspector = root.querySelector("#inspector");
  if (!inspector) return;

  inspector.querySelectorAll("[data-action-type]").forEach((button) => {
    button.addEventListener("click", () => switchType(button.dataset.actionType));
  });

  const label = inspector.querySelector("[data-label]");
  if (label) {
    label.addEventListener("input", () => {
      const control = currentControl();
      if (!control) return;
      control.label = label.value;
      const preview = inspector.querySelector(".inspector-title-row h3");
      if (preview) preview.textContent = label.value || "Без названия";
      scheduleSave();
    });
    label.addEventListener("change", () => update({ draft: state.draft }));
  }

  inspector.querySelectorAll("[data-key-mod]").forEach((button) => {
    button.addEventListener("click", () => {
      updateControl((control) => {
        if (control.action?.type !== "key") return;
        const modifiers = new Set(control.action.modifiers ?? []);
        if (modifiers.has(button.dataset.keyMod)) {
          modifiers.delete(button.dataset.keyMod);
        } else {
          modifiers.add(button.dataset.keyMod);
        }
        control.action.modifiers = [...modifiers];
      });
    });
  });

  inspector.querySelector("[data-key-select]")?.addEventListener("change", (event) => {
    updateControl((control) => {
      if (control.action?.type === "key") {
        control.action.key = event.target.value;
      }
    });
  });

  inspector.querySelectorAll("[data-seq-mod]").forEach((button) => {
    button.addEventListener("click", () => {
      const control = currentControl();
      if (!control) return;
      const draft = ensureSequenceDraft(control);
      const modifiers = new Set(draft.modifiers);
      if (modifiers.has(button.dataset.seqMod)) {
        modifiers.delete(button.dataset.seqMod);
      } else {
        modifiers.add(button.dataset.seqMod);
      }
      draft.modifiers = [...modifiers];
      update({ draft: state.draft });
    });
  });

  inspector.querySelector("[data-seq-key]")?.addEventListener("change", (event) => {
    const control = currentControl();
    if (!control) return;
    ensureSequenceDraft(control).key = event.target.value;
    update({ draft: state.draft });
  });

  inspector.querySelector('[data-action="add-chord"]')?.addEventListener("click", () => {
    const control = currentControl();
    if (!control) return;
    const action = ensureSequence(control);
    if (action.chords.length >= 18) return;
    const draft = ensureSequenceDraft(control);
    action.chords.push({
      key: draft.key,
      modifiers: [...draft.modifiers],
    });
    update({ draft: state.draft });
    scheduleSave();
  });

  inspector.querySelectorAll("[data-chord-remove]").forEach((button) => {
    button.addEventListener("click", () => {
      updateControl((control) => {
        const action = ensureSequence(control);
        action.chords.splice(Number(button.dataset.chordRemove), 1);
      });
    });
  });

  inspector.querySelector("[data-sequence-delay]")?.addEventListener("change", (event) => {
    const value = Math.max(0, Math.min(6000, Number(event.target.value) || 0));
    updateControl((control) => {
      const action = ensureSequence(control);
      action.delayMs = value;
    });
  });

  inspector.querySelector("[data-media]")?.addEventListener("change", (event) => {
    updateControl((control) => {
      makeNative(control, { type: "media", key: event.target.value });
    });
  });

  inspector.querySelector("[data-mouse-type]")?.addEventListener("change", (event) => {
    const type = event.target.value;
    updateControl((control) => {
      const existing = control.action?.type === "mouse" ? control.action.action : null;
      const mods = existing?.modifiers ?? [];
      const action =
        type === "click"
          ? { type: "click", button: "left", double: false, modifiers: mods }
          : type === "move"
            ? { type: "move", dx: 10, dy: 0, modifiers: mods }
            : { type: "wheel", delta: 1, modifiers: mods };
      makeNative(control, { type: "mouse", action });
    });
  });

  inspector.querySelector("[data-mouse-delta]")?.addEventListener("change", (event) => {
    const delta = Math.max(-128, Math.min(127, Number(event.target.value) || 0));
    updateControl((control) => {
      control.action.action.delta = delta;
    });
  });

  inspector.querySelector("[data-mouse-button]")?.addEventListener("change", (event) => {
    updateControl((control) => {
      control.action.action.button = event.target.value;
    });
  });

  inspector.querySelector("[data-mouse-double]")?.addEventListener("change", (event) => {
    updateControl((control) => {
      control.action.action.double = event.target.checked;
    });
  });

  for (const [selector, field] of [
    ["[data-mouse-dx]", "dx"],
    ["[data-mouse-dy]", "dy"],
  ]) {
    inspector.querySelector(selector)?.addEventListener("change", (event) => {
      const value = Math.max(-127, Math.min(127, Number(event.target.value) || 0));
      updateControl((control) => {
        control.action.action[field] = value;
      });
    });
  }

  inspector.querySelectorAll("[data-mouse-mod]").forEach((checkbox) => {
    checkbox.addEventListener("change", () => {
      const mods = [...inspector.querySelectorAll("[data-mouse-mod]")]
        .filter((input) => input.checked)
        .map((input) => input.dataset.mouseMod);
      updateControl((control) => {
        control.action.action.modifiers = mods;
      });
    });
  });

  inspector.querySelector("[data-script]")?.addEventListener("change", (event) => {
    updateControl((control) => {
      control.scriptId = event.target.value;
    });
  });

  inspector.querySelector("[data-layer-action]")?.addEventListener("change", (event) => {
    const value = event.target.value;
    updateControl((control) => {
      control.kind = "layer_switch";
      delete control.scriptId;
      delete control.trigger;
      if (value === "next") {
        control.action = { type: "next" };
      } else if (value === "prev") {
        control.action = { type: "prev" };
      } else if (value.startsWith("set:")) {
        control.action = { type: "set", layerId: value.slice(4) };
      }
    });
  });

  inspector.querySelector('[data-action="reset"]')?.addEventListener("click", () => {
    updateControl((control) => makeNative(control, { type: "none" }));
  });
}
