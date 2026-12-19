import { invoke } from "../api.js";
import { currentLayer, state, update } from "../state.js";
import { scheduleSave } from "../persistence.js";
import { showToast } from "./toasts.js";
import { esc } from "../format.js";

const MODES = [
  { id: "backlight", label: "Постоянно", desc: "Все клавиши горят выбранным цветом" },
  { id: "press", label: "По нажатию", desc: "Загорается только нажатая клавиша" },
  { id: "shock", label: "Волна →", desc: "Волна слева направо при нажатии" },
  { id: "shock2", label: "Волна ←", desc: "Волна справа налево при нажатии" },
  { id: "off", label: "Выкл", desc: "Подсветка полностью выключена" },
];

const COLORS = [
  { id: "cyan", label: "Cyan", hex: "#22d3ee" },
  { id: "blue", label: "Blue", hex: "#60a5fa" },
  { id: "purple", label: "Purple", hex: "#a78bfa" },
  { id: "green", label: "Green", hex: "#34d399" },
  { id: "yellow", label: "Yellow", hex: "#facc15" },
  { id: "orange", label: "Orange", hex: "#fb923c" },
  { id: "red", label: "Red", hex: "#f87171" },
  { id: "white", label: "White", hex: "#f8fafc" },
];

const COLOR_HEX = Object.fromEntries(COLORS.map((color) => [color.id, color.hex]));
const MODE_LABEL = Object.fromEntries(MODES.map((mode) => [mode.id, mode.label]));
const DEFAULT_LED = { mode: "backlight", color: "cyan" };

function ledOf(layer) {
  const led = layer?.led ?? DEFAULT_LED;
  return {
    mode: MODE_LABEL[led.mode] ? led.mode : DEFAULT_LED.mode,
    color: COLOR_HEX[led.color] ? led.color : DEFAULT_LED.color,
  };
}

function renderPreviewKeys(led) {
  const lit = led.mode !== "off";
  return Array.from({ length: 6 })
    .map(
      (_, index) => `
        <span class="led-key${lit ? " is-lit" : ""}" style="--led-color:${COLOR_HEX[led.color]}; --led-index:${index}">
          <span class="led-key-top"></span>
        </span>
      `,
    )
    .join("");
}

export function renderLightingScreen() {
  const layer = currentLayer();
  if (!layer) {
    return `<div class="empty-state">Конфигурация ещё не загружена</div>`;
  }

  const led = ledOf(layer);
  const whiteAllowed = led.mode === "backlight";
  const layers = state.draft?.layers ?? [];
  const tabs =
    layers.length > 1
      ? layers
          .map(
            (item, index) => `
              <button class="layer-chip${index === state.layer ? " is-active" : ""}" type="button" data-layer="${index}">
                ${esc(item.name || `Слой ${index + 1}`)}
              </button>
            `,
          )
          .join("")
      : `<span class="layer-chip is-active">${esc(layer.name)}</span>`;

  return `
    <section class="screen-head">
      <div>
        <span class="eyebrow">Оформление</span>
        <h1>Подсветка</h1>
        <p>Режим и цвет, которые понимает прошивка.</p>
      </div>
      <div class="layer-tabs">${tabs}</div>
    </section>

    <div class="lighting-layout">
      <section class="lighting-preview-card">
        <div class="lighting-stage mode-${esc(led.mode)}">
          <div class="led-key-grid">${renderPreviewKeys(led)}</div>
          <div class="led-knob" style="--led-color:${COLOR_HEX[led.color]}">
            <span class="led-knob-ring"></span>
            <span class="led-knob-face"></span>
          </div>
        </div>
        <div class="lighting-status">
          <span class="led-status-dot" style="--led-color:${COLOR_HEX[led.color]}"></span>
          <div>
            <strong>${MODE_LABEL[led.mode]}</strong>
            <span>${COLORS.find((color) => color.id === led.color)?.label ?? led.color}</span>
          </div>
        </div>
      </section>

      <section class="lighting-controls">
        <div class="field">
          <span class="field-label">Режим</span>
          <div class="mode-list">
            ${MODES.map(
              (mode) => `
                <button class="mode-btn${mode.id === led.mode ? " is-active" : ""}" type="button" data-mode="${mode.id}">
                  <span class="mode-name">${mode.label}</span>
                  <span class="mode-desc">${mode.desc}</span>
                </button>
              `,
            ).join("")}
          </div>
        </div>

        <div class="field">
          <span class="field-label">Цвет</span>
          <div class="swatches">
            ${COLORS.map((color) => {
              const disabled = color.id === "white" && !whiteAllowed;
              return `
                <button class="swatch${color.id === led.color ? " is-active" : ""}${disabled ? " is-disabled" : ""}"
                        type="button" data-color="${color.id}" style="--swatch:${color.hex}"
                        title="${color.label}${disabled ? " — только для режима «Постоянно»" : ""}"
                        ${disabled ? "disabled" : ""}></button>
              `;
            }).join("")}
          </div>
          <div class="field-hint">Белый доступен только для режима «Постоянно».</div>
        </div>

        <div class="lighting-note">
          Прошивка задаёт цвет на всё устройство. Индивидуальный цвет каждой клавиши это железо не поддерживает.
          ${layers.length > 1 ? "У каждого виртуального слоя свой цвет: он применяется при переключении слоя." : ""}
        </div>

        <div class="lighting-actions">
          <button class="btn btn-primary" type="button" data-action="test-led">Проверить на макропаде</button>
        </div>
      </section>
    </div>
  `;
}

function setLed(patch) {
  const layer = currentLayer();
  if (!layer) return;

  const led = ledOf(layer);
  let next = { ...led, ...patch };

  if (next.color === "white" && next.mode !== "backlight") {
    next = { ...next, color: "cyan" };
  }

  layer.led = next;
  update({ draft: state.draft });
  scheduleSave();
}

async function testLed() {
  const layer = currentLayer();
  if (!layer) return;
  const led = ledOf(layer);

  try {
    await invoke("test_led", { mode: led.mode, color: led.color });
    showToast("Команда подсветки отправлена", "success");
  } catch (error) {
    showToast(String(error), "error", 8000);
  }
}

export function attachLighting(root) {
  root.querySelectorAll("[data-layer]").forEach((element) => {
    element.addEventListener("click", () => update({ layer: Number(element.dataset.layer) }));
  });

  root.querySelectorAll("[data-mode]").forEach((button) => {
    button.addEventListener("click", () => setLed({ mode: button.dataset.mode }));
  });

  root.querySelectorAll("[data-color]").forEach((button) => {
    button.addEventListener("click", () => setLed({ color: button.dataset.color }));
  });

  root.querySelector('[data-action="test-led"]')?.addEventListener("click", testLed);
}
