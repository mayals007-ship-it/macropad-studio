import { invoke } from "../api.js";
import { esc } from "../format.js";
import { state, update } from "../state.js";
import { showToast } from "./toasts.js";

const SLOT_NAMES = {
  1: "Кнопка 1",
  2: "Кнопка 2",
  3: "Кнопка 3",
  4: "Кнопка 4",
  5: "Кнопка 5",
  6: "Кнопка 6",
  16: "Энкодер ←",
  17: "Энкодер ●",
  18: "Энкодер →",
};

function slotName(slot) {
  return SLOT_NAMES[slot] ?? `Слот ${slot}`;
}

function renderSnapshot() {
  if (!state.readback) {
    return `
      <section class="device-panel snapshot-card">
        <div class="panel-head">
          <h2>Что сейчас в устройстве</h2>
          <span class="badge">нет данных</span>
        </div>
        <div class="device-placeholder">
          <div class="placeholder-icon">◇</div>
          <div>
            <strong>Конфигурация не прочитана</strong>
            <span>Нажмите «Прочитать» — если прошивка поддерживает чтение, здесь появится текущая раскладка.</span>
          </div>
        </div>
      </section>
    `;
  }

  return `
    <section class="device-panel snapshot-card">
      <div class="panel-head">
        <h2>Что сейчас в устройстве</h2>
        <span class="badge">${state.readback.keys} клавиш · ${state.readback.knobs} энкодер</span>
      </div>
      <div class="snapshot-layers">
        ${state.readback.layers
          .map(
            (layer) => `
              <div class="snapshot-layer">
                <div class="snapshot-layer-head">
                  <strong>Слой ${layer.index}</strong>
                  <span>${layer.records.length} записей</span>
                </div>
                <div class="snapshot-records">
                  ${layer.records
                    .map(
                      (record) => `
                        <div class="snapshot-record">
                          <span class="record-slot">${esc(slotName(record.slot))}</span>
                          <span class="record-type">${esc(record.kind)}</span>
                          <span class="record-detail">${esc(record.detail)}</span>
                        </div>
                      `,
                    )
                    .join("") || `<div class="field-hint">пусто</div>`}
                </div>
              </div>
            `,
          )
          .join("")}
      </div>
      <div class="field-hint">
        Слой 1 активен. Слои 2–3 сохраняются в прошивке, но у модели 6+1 нет кнопки переключения слоёв.
      </div>
    </section>
  `;
}

export function renderDeviceScreen() {
  const device = state.device;
  const connected = Boolean(device?.connected);

  return `
    <section class="screen-head">
      <div>
        <span class="eyebrow">Железо</span>
        <h1>Устройство</h1>
        <p>Состояние, чтение конфигурации и бэкап.</p>
      </div>
      <div class="device-actions">
        <button class="btn btn-ghost" type="button" data-action="detect">Определить заново</button>
        <button class="btn btn-primary" type="button" data-action="read">Прочитать</button>
      </div>
    </section>

    <div class="device-layout">
      <div class="device-column">
        <section class="device-panel">
          <div class="device-hero">
            <div class="device-hero-icon ${connected ? "is-online" : "is-offline"}">◆</div>
            <div class="device-hero-copy">
              <span class="eyebrow">USB ${esc(device?.vendorId ?? "1189")}:${esc(device?.productId ?? "8840")}</span>
              <h2>${connected ? "Макропад подключён" : "Макропад не найден"}</h2>
              <p>${esc(device?.error ?? (connected ? "Vendor-интерфейс доступен, можно читать и записывать." : "Подключите устройство по USB."))}</p>
            </div>
            <span class="device-badge ${connected ? "is-online" : "is-offline"}">${connected ? "Connected" : "Offline"}</span>
          </div>

          <div class="device-meta">
            <div><span>Модель</span><strong>6 кнопок · 1 энкодер</strong></div>
            <div><span>Транспорт</span><strong>${esc(device?.transport ?? "hidapi")}</strong></div>
            <div><span>Чтение</span><strong>${device?.canRead ? "доступно" : "не проверено"}</strong></div>
            <div><span>Слоёв</span><strong>${device?.layers ?? 1}</strong></div>
          </div>

          <div class="device-actions">
            <button class="btn btn-ghost" type="button" data-action="test-led">Тест подсветки</button>
            <button class="btn btn-ghost" type="button" data-action="check-keys">Проверить клавиши</button>
          </div>
        </section>

        ${renderSnapshot()}
      </div>

      <aside class="device-side">
        <section class="device-panel backup-card">
          <div class="panel-head">
            <h2>Бэкап</h2>
            <span class="badge">перед записью</span>
          </div>
          ${
            state.backupPath
              ? `<div class="backup-path">${esc(state.backupPath)}</div>
                 <button class="btn btn-ghost btn-block" type="button" data-action="copy-backup">Скопировать путь</button>`
              : `<div class="field-hint">Бэкап появится после первой записи или по кнопке ниже.</div>`
          }
          <button class="btn btn-primary btn-block" type="button" data-action="backup-device">
            ${state.backupPath ? "Обновить бэкап" : "Сделать бэкап"}
          </button>
          <div class="device-note">
            Перед записью приложение читает текущие слои и сохраняет JSON в папку <span class="mono">backups</span>.
          </div>
        </section>

        <section class="device-panel">
          <div class="panel-head"><h2>Диагностика</h2></div>
          <div class="diagnostic-list">
            <div><span>Если не определяется</span><strong>Попробуйте кабель A-to-C</strong></div>
            <div><span>Если «ошибка доступа»</span><strong>Закройте вендорскую утилиту</strong></div>
            <div><span>Драйвер</span><strong>не требуется (hidapi)</strong></div>
            <div><span>Логи</span><strong>%APPDATA%\\MacroPadStudio\\logs</strong></div>
          </div>
          <button class="btn btn-ghost btn-block" type="button" data-action="copy-diagnostics">Скопировать диагностику</button>
        </section>
      </aside>
    </div>
  `;
}

async function detect() {
  try {
    const device = await invoke("detect_device");
    update({ device });
    showToast(device.connected ? "Макропад найден" : "Макропад не найден", device.connected ? "success" : "error");
  } catch (error) {
    showToast(String(error), "error");
  }
}

async function read() {
  try {
    const readback = await invoke("read_device");
    update({
      readback,
      device: { ...state.device, canRead: Boolean(readback) },
    });
    showToast(
      readback ? "Конфигурация прочитана" : "Прошивка не отдала конфигурацию",
      readback ? "success" : "error",
    );
  } catch (error) {
    showToast(String(error), "error", 8000);
  }
}

async function testLed() {
  try {
    await invoke("test_led", { mode: "backlight", color: "cyan" });
    showToast("Подсветка переключена на cyan", "success");
  } catch (error) {
    showToast(String(error), "error", 8000);
  }
}

function diagnostics() {
  const device = state.device;
  return [
    `MacroPad Studio 0.1.0`,
    `device: ${device?.vendorId}:${device?.productId}`,
    `connected: ${device?.connected}`,
    `transport: ${device?.transport}`,
    `canRead: ${device?.canRead}`,
    `error: ${device?.error ?? "none"}`,
  ].join("\n");
}

export function attachDevice(root) {
  root.querySelector('[data-action="detect"]')?.addEventListener("click", detect);
  root.querySelector('[data-action="read"]')?.addEventListener("click", read);
  root.querySelector('[data-action="test-led"]')?.addEventListener("click", testLed);

  root.querySelector('[data-action="check-keys"]')?.addEventListener("click", () => {
    showToast("Проверка клавиш появится в следующей версии", "info");
  });

  root.querySelector('[data-action="copy-backup"]')?.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(state.backupPath);
      showToast("Путь скопирован", "success");
    } catch (error) {
      showToast(String(error), "error");
    }
  });

  root.querySelector('[data-action="backup-device"]')?.addEventListener("click", async () => {
    try {
      const path = await invoke("backup_device");
      update({ backupPath: path });
      showToast("Бэкап создан", "success");
    } catch (error) {
      showToast(String(error), "error", 8000);
    }
  });

  root.querySelector('[data-action="copy-diagnostics"]')?.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(diagnostics());
      showToast("Диагностика скопирована", "success");
    } catch (error) {
      showToast(String(error), "error");
    }
  });
}
