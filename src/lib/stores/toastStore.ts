import { writable } from 'svelte/store';

export type ToastType = 'info' | 'success' | 'error';

export interface ToastItem {
  id: number;
  message: string;
  type: ToastType;
}

const { subscribe, update } = writable<ToastItem[]>([]);

let toastCounter = 0;

export const toastStore = {
  subscribe,
  push(message: string, type: ToastType = 'info', durationMs = 3000) {
    const id = toastCounter++;
    update((items) => [...items, { id, message, type }]);
    setTimeout(() => {
      toastStore.remove(id);
    }, durationMs);
  },
  remove(id: number) {
    update((items) => items.filter((item) => item.id !== id));
  }
};

export function showToast(message: string, type: ToastType = 'info', durationMs = 3000) {
  toastStore.push(message, type, durationMs);
}
