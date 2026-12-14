document.getElementById('open-panel').addEventListener('click', () => {
  window.__TAURI__.core.invoke('open_notch');
});
