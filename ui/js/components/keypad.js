import { currentControl, currentLayer, state, selectControl } from "../state.js";
import { esc, formatAction, isNative } from "../format.js";

const BUTTONS = ["btn-1", "btn-2", "btn-3", "btn-4", "btn-5", "btn-6"];
const ACCENTS = ["#22d3ee", "#818cf8", "#c084fc", "#fbbf24", "#34d399", "#fb7185"];

function controlById(layer, id) {
  return layer?.controls?.find((control) => control.id === id) ?? null;
}

function keycap(control, index) {
  if (!control) return "";
  const selected = state.selectedId === control.id ? " is-selected" : "";
  const native = isNative(control);
  return `
    <button class="keycap${selected}" type="button" data-control-id="${esc(control.id)}"
            style="--key-accent:${ACCENTS[index % ACCENTS.length]}"
            title="${esc(control.label)}: ${esc(formatAction(control))}">
      <span class="keycap-top"></span>
      <span class="keycap-slot">${String(index + 1).padStart(2, "0")}</span>
      <span class="keycap-label">${esc(control.label)}</span>
      <span class="keycap-action">${esc(formatAction(control))}</span>
      <span class="keycap-mode">${native ? "без ПК" : "агент"}</span>
    </button>
  `;
}

function knobAction(control, icon, label) {
  if (!control) return "";
  const selected = state.selectedId === control.id ? " is-selected" : "";
  return `
    <button class="knob-action${selected}" type="button" data-control-id="${esc(control.id)}"
            title="${esc(label)}: ${esc(formatAction(control))}">
      <span class="knob-action-icon">${icon}</span>
      <span class="knob-action-label">${esc(label)}</span>
      <span class="knob-action-value">${esc(formatAction(control))}</span>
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
              title="Нажатие энкодера: ${esc(formatAction(press))}">
        <span class="knob-glow"></span>
        <span class="knob-ridges"></span>
        <span class="knob-face"><span class="knob-line"></span></span>
      </button>
      <div class="knob-caption">
        <strong>${esc(press?.label ?? "Энкодер")}</strong>
        <span>${esc(formatAction(press))}</span>
      </div>
      <div class="knob-actions">
        ${knobAction(ccw, "⟲", "Влево")}
        ${knobAction(cw, "⟳", "Вправо")}
      </div>
    </div>
  `;
}

function renderInspector(layer) {
  const control = currentControl() ?? layer?.controls?.[0];
  if (!control) {
    return `<aside class="inspector"><div class="inspector-empty">Выберите контрол</div></aside>`;
  }

  return `
    <aside class="inspector" id="inspector">
      <div class="inspector-head">
        <span class="eyebrow">Выбрано</span>
        <div class="inspector-title-row">
          <h3>${esc(control.label)}</h3>
          <span class="control-id">${esc(control.id)}</span>
        </div>
      </div>

      <div class="preview-keycap">
        <span class="preview-accent"></span>
        <span class="preview-label">${esc(control.label)}</span>
        <span class="preview-action">${esc(formatAction(control))}</span>
      </div>

      <div class="inspector-rows">
        <div class="inspector-row"><span>Тип</span><strong>${isNative(control) ? "Работает без ПК" : "Нужен агент"}</strong></div>
        <div class="inspector-row"><span>Слой</span><strong>${esc(layer?.name ?? "—")}</strong></div>
        <div class="inspector-row"><span>Контрол</span><strong>${esc(control.id)}</strong></div>
      </div>

      <div class="inspector-hint">
        Редактор действий появится на следующем шаге. Пока можно выбрать клавишу и посмотреть текущее назначение.
      </div>
    </aside>
  `;
}

export function renderKeypad() {
  const layer = currentLayer();
  if (!layer) {
    return `<div class="empty-state">Конфигурация ещё не загружена</div>`;
  }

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

        <div class="device-card-foot">
          <span>Слой: ${esc(layer.name)}</span>
          <span class="muted">Кликните клавишу, чтобы настроить</span>
        </div>
      </section>

      ${renderInspector(layer)}
    </div>
  `;
}

export function attachKeypad(root) {
  root.querySelectorAll("[data-control-id]").forEach((element) => {
    element.addEventListener("click", () => selectControl(element.dataset.controlId));
  });
}
