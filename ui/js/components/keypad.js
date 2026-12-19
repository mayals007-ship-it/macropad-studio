import { currentLayer, state, selectControl } from "../state.js";
import { esc, formatAction, isNative } from "../format.js";
import { attachInspector, renderInspector } from "./inspector.js";

const BUTTONS = ["btn-1", "btn-2", "btn-3", "btn-4", "btn-5", "btn-6"];
const ACCENTS = ["#22d3ee", "#818cf8", "#c084fc", "#fbbf24", "#34d399", "#fb7185"];

function controlById(layer, id) {
  return layer?.controls?.find((control) => control.id === id) ?? null;
}

function layers() {
  return state.draft?.layers ?? [];
}

function actionLabel(control) {
  return formatAction(control, layers());
}

function keycap(control, index) {
  if (!control) return "";
  const selected = state.selectedId === control.id ? " is-selected" : "";
  const virtual = layers().length > 1;
  const mode = virtual || !isNative(control) ? "агент" : "без ПК";
  return `
    <button class="keycap${selected}" type="button" data-control-id="${esc(control.id)}"
            style="--key-accent:${ACCENTS[index % ACCENTS.length]}"
            title="${esc(control.label)}: ${esc(actionLabel(control))}">
      <span class="keycap-top"></span>
      <span class="keycap-slot">${String(index + 1).padStart(2, "0")}</span>
      <span class="keycap-label">${esc(control.label)}</span>
      <span class="keycap-action">${esc(actionLabel(control))}</span>
      <span class="keycap-mode">${mode}</span>
    </button>
  `;
}

function knobAction(control, icon, label) {
  if (!control) return "";
  const selected = state.selectedId === control.id ? " is-selected" : "";
  return `
    <button class="knob-action${selected}" type="button" data-control-id="${esc(control.id)}"
            title="${esc(label)}: ${esc(actionLabel(control))}">
      <span class="knob-action-icon">${icon}</span>
      <span class="knob-action-label">${esc(label)}</span>
      <span class="knob-action-value">${esc(actionLabel(control))}</span>
    </button>
  `;
}

function knobPress(control) {
  if (!control) return "";
  const selected = state.selectedId === control.id ? " is-selected" : "";
  return `
    <button class="knob-action knob-action-press${selected}" type="button" data-control-id="${esc(control.id)}"
            title="Нажатие энкодера: ${esc(actionLabel(control))}">
      <span class="knob-action-icon">●</span>
      <span class="knob-action-label">Нажатие</span>
      <span class="knob-action-value">${esc(actionLabel(control))}</span>
    </button>
  `;
}

function renderKnob(layer) {
  const press = controlById(layer, "knob-press");
  const ccw = controlById(layer, "knob-ccw");
  const cw = controlById(layer, "knob-cw");
  const selected = state.selectedId === press?.id ? " is-selected" : "";

  return `
    <div class="knob-card">
      <button class="knob${selected}" type="button" data-control-id="knob-press"
              title="Нажатие энкодера: ${esc(actionLabel(press))}">
        <span class="knob-glow"></span>
        <span class="knob-ridges"></span>
        <span class="knob-face"><span class="knob-line"></span></span>
      </button>
      <div class="knob-caption">
        <strong>${esc(press?.label ?? "Энкодер")}</strong>
        <span>${esc(actionLabel(press))}</span>
      </div>
      ${knobPress(press)}
      <div class="knob-actions">
        ${knobAction(ccw, "⟲", "Влево")}
        ${knobAction(cw, "⟳", "Вправо")}
      </div>
    </div>
  `;
}

function renderLayerFooter(layer, allLayers) {
  const virtual = allLayers.length > 1;
  const appliedLayers = state.applied?.layers?.length ?? 1;
  const activeIndex = Math.min(state.activeLayer ?? 0, allLayers.length - 1);
  const isActive = activeIndex === state.layer;
  const canActivate = state.layer < appliedLayers;

  let status = "";
  if (virtual) {
    if (isActive) {
      status = `<span class="layer-active-badge"><span class="layer-live-dot"></span>Активный слой</span>`;
    } else {
      status = `
        <button class="btn btn-ghost btn-sm" type="button" data-activate-layer
                ${canActivate ? "" : "disabled"}
                title="${canActivate ? "Переключить макропад на этот слой" : "Сначала запишите конфигурацию"}">
          Сделать активным
        </button>
      `;
    }
  }

  return `
    <div class="device-card-foot">
      <div class="layer-meta">
        <label class="layer-name-field">
          <span>Слой</span>
          <input class="layer-name-input" data-layer-name maxlength="24" value="${esc(layer.name)}" aria-label="Название слоя">
        </label>
        ${status}
      </div>
      <span class="muted">Кликните клавишу, чтобы настроить</span>
    </div>
    ${
      virtual
        ? `<div class="layer-note">Виртуальные слои работают через агента: приложение должно быть запущено. Слой переключается кнопкой «Сделать активным» или действием «Слой» на любой клавише или энкодере.</div>`
        : ""
    }
  `;
}

export function renderKeypad() {
  const layer = currentLayer();
  if (!layer) {
    return `<div class="empty-state">Конфигурация ещё не загружена</div>`;
  }
  const allLayers = layers();

  return `
    <div class="keys-layout">
      <section class="device-card">
        <div class="device-card-head">
          <div>
            <span class="eyebrow">USB 1189:8840</span>
            <h2>6 кнопок · 1 энкодер</h2>
          </div>
          <span class="device-badge">${layer.controls.length} контролов</span>
        </div>

        <div class="pad">
          <div class="key-grid">
            ${BUTTONS.map((id, index) => keycap(controlById(layer, id), index)).join("")}
          </div>
          ${renderKnob(layer)}
        </div>

        ${renderLayerFooter(layer, allLayers)}
      </section>

      ${renderInspector(layer)}
    </div>
  `;
}

export function attachKeypad(root) {
  root.querySelectorAll("[data-control-id]").forEach((element) => {
    element.addEventListener("click", () => selectControl(element.dataset.controlId));
  });
  attachInspector(root);
}
