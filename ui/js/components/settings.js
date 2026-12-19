import { invoke } from "../api.js";
import { esc } from "../format.js";
import { scheduleSave } from "../persistence.js";
import { state, update } from "../state.js";
import { showToast } from "./toasts.js";

let agentPaused = false;
let autostartActual = null;

function toggleRow(key, title, description, checked) {
  return `
    <label class="setting-row">
      <span class="setting-copy">
        <strong>${title}</strong>
        <small>${description}</small>
      </span>
      <span class="switch">
        <input type="checkbox" data-setting="${key}" ${checked ? "checked" : ""}>
        <span class="switch-track"><span class="switch-dot"></span></span>
      </span>
    </label>
  `;
}

export function renderSettingsScreen() {
  const settings = state.draft.settings;
  const autostartChecked = autostartActual ?? settings.autostart;

  return `
    <section class="screen-head">
      <div>
        <span class="eyebrow">Приложение</span>
        <h1>Настройки</h1>
        <p>Автозапуск, трей и поведение.</p>
      </div>
    </section>

    <div class="settings-layout">
      <div class="settings-column">
        <section class="settings-card">
          <div class="settings-card-head">
            <h2>Поведение</h2>
            <span class="settings-hint">Windows</span>
          </div>
          ${toggleRow("autostart", "Запускать вместе с Windows", "Приложение будет тихо стартовать в трее.", autostartChecked)}
          ${toggleRow("closeToTray", "Закрывать в трей", "Крестик прячет окно, агент продолжает работать.", settings.closeToTray)}
        </section>

        <section class="settings-card">
          <div class="settings-card-head">
            <h2>Сценарии</h2>
            <span class="settings-hint">Агент</span>
          </div>
          <div class="setting-row">
            <span class="setting-copy">
              <strong>Если сценарий уже выполняется</strong>
              <small>Политика по умолчанию для всех сценариев.</small>
            </span>
            <select class="select-input settings-select" data-setting="scriptConcurrency">
              <option value="restart"${settings.scriptConcurrency === "restart" ? " selected" : ""}>Перезапустить</option>
              <option value="ignore"${settings.scriptConcurrency === "ignore" ? " selected" : ""}>Игнорировать</option>
            </select>
          </div>
          <div class="setting-row">
            <span class="setting-copy">
              <strong>Префикс триггеров</strong>
              <small>Служебные комбинации, которые пишутся в макропад.</small>
            </span>
            <span class="badge mono">${esc(settings.triggerPrefix || "rctrl-ralt-rshift")}</span>
          </div>
          <div class="settings-actions">
            <button class="btn btn-ghost" type="button" data-action="pause-agent">
              ${agentPaused ? "Продолжить агента" : "Пауза агента"}
            </button>
            <button class="btn btn-ghost" type="button" data-action="stop-scripts">Остановить сценарии</button>
          </div>
        </section>

        <section class="settings-card">
          <div class="settings-card-head">
            <h2>Профиль</h2>
            <span class="settings-hint">Локально</span>
          </div>
          <div class="settings-actions">
            <button class="btn btn-ghost" type="button" data-action="reset-draft">Вернуть записанное</button>
            <span class="settings-hint">Сбросит несохранённые правки до последней записи в макропад.</span>
          </div>
        </section>
      </div>

      <aside class="settings-about">
        <div class="about-mark">◆</div>
        <h2>MacroPad Studio</h2>
        <span class="about-version">версия 0.2.0</span>
        <div class="about-rows">
          <div><span>Устройство</span><strong>1189:8840</strong></div>
          <div><span>Модель</span><strong>6 кнопок · 1 энкодер</strong></div>
          <div><span>Аппаратных слоёв</span><strong>1</strong></div>
          <div><span>Виртуальных слоёв</span><strong>до 3</strong></div>
          <div><span>Хранение</span><strong>%APPDATA%\\MacroPadStudio</strong></div>
        </div>
        <p class="about-note">Все настройки и сценарии хранятся локально. Телеметрии нет.</p>
      </aside>
    </div>
  `;
}

function saveSettings(mutator) {
  mutator(state.draft.settings);
  scheduleSave();
  update({ draft: state.draft });
}

export function attachSettings(root) {
  root.querySelector('[data-setting="autostart"]')?.addEventListener("change", async (event) => {
    const enabled = event.target.checked;
    try {
      await invoke("set_autostart", { enabled });
      autostartActual = enabled;
      saveSettings((settings) => {
        settings.autostart = enabled;
      });
      showToast(enabled ? "Автозапуск включён" : "Автозапуск выключен", "success");
    } catch (error) {
      event.target.checked = !enabled;
      showToast(String(error), "error");
    }
  });

  root.querySelector('[data-setting="closeToTray"]')?.addEventListener("change", (event) => {
    saveSettings((settings) => {
      settings.closeToTray = event.target.checked;
    });
  });

  root.querySelector('[data-setting="scriptConcurrency"]')?.addEventListener("change", (event) => {
    saveSettings((settings) => {
      settings.scriptConcurrency = event.target.value;
    });
  });

  root.querySelector('[data-action="pause-agent"]')?.addEventListener("click", async () => {
    try {
      agentPaused = await invoke("set_agent_paused", { paused: !agentPaused });
      showToast(agentPaused ? "Агент на паузе" : "Агент продолжает работу", "success");
      update({ draft: state.draft });
    } catch (error) {
      showToast(String(error), "error");
    }
  });

  root.querySelector('[data-action="stop-scripts"]')?.addEventListener("click", async () => {
    try {
      await invoke("stop_scripts");
      showToast("Сигнал остановки отправлен", "success");
    } catch (error) {
      showToast(String(error), "error");
    }
  });

  root.querySelector('[data-action="reset-draft"]')?.addEventListener("click", async () => {
    if (!window.confirm("Вернуть последнюю записанную в макропад конфигурацию?")) return;
    state.draft = JSON.parse(JSON.stringify(state.applied));
    update({ draft: state.draft });
    try {
      await invoke("save_draft", { config: state.draft });
      showToast("Черновик восстановлен", "success");
    } catch (error) {
      showToast(String(error), "error");
    }
  });

  invoke("get_autostart")
    .then((enabled) => {
      if (enabled !== autostartActual) {
        autostartActual = enabled;
        update({ draft: state.draft });
      }
    })
    .catch(() => {});
}
