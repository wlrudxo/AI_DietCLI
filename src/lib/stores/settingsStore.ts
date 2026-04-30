import { writable } from 'svelte/store';
import { enable, disable, isEnabled } from '@tauri-apps/plugin-autostart';

interface AppSettings {
  minimizeToTray: boolean;
  autoStart: boolean;
}

// localStorage에서 초기 상태 로드
function loadInitialSettings(): AppSettings {
  if (typeof window === 'undefined') {
    return {
      minimizeToTray: false,
      autoStart: false
    };
  }

  try {
    const stored = localStorage.getItem('ai_diet_app_settings');
    if (stored) {
      const parsed = JSON.parse(stored);
      return {
        minimizeToTray: parsed.minimizeToTray ?? false,
        autoStart: parsed.autoStart ?? false
      };
    }
  } catch (error) {
    console.error('Failed to load settings:', error);
  }

  return {
    minimizeToTray: false,
    autoStart: false
  };
}

function createSettingsStore() {
  const { subscribe, set, update } = writable<AppSettings>(loadInitialSettings());

  // 저장 헬퍼 함수
  function saveToLocalStorage(state: AppSettings) {
    if (typeof window !== 'undefined') {
      try {
        localStorage.setItem('ai_diet_app_settings', JSON.stringify(state));
      } catch (error) {
        console.error('Failed to save settings:', error);
      }
    }
  }

  return {
    subscribe,
    setMinimizeToTray: (value: boolean) => {
      update(state => {
        const newState = { ...state, minimizeToTray: value };
        saveToLocalStorage(newState);
        return newState;
      });
    },
    setAutoStart: async (value: boolean) => {
      try {
        if (value) {
          await enable();
        } else {
          await disable();
        }
        update(state => {
          const newState = { ...state, autoStart: value };
          saveToLocalStorage(newState);
          return newState;
        });
      } catch (error) {
        console.error('Failed to set autostart:', error);
        throw error;
      }
    },
    loadAutoStartState: async () => {
      try {
        const enabled = await isEnabled();
        update(state => {
          const newState = { ...state, autoStart: enabled };
          saveToLocalStorage(newState);
          return newState;
        });
        return enabled;
      } catch (error) {
        console.error('Failed to check autostart state:', error);
        return false;
      }
    }
  };
}

export const settingsStore = createSettingsStore();
