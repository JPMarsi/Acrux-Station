import { writable } from 'svelte/store';

export const linkStatus = writable({
  espnow_connected: false
});
