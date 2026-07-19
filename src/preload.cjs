const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('catAPI', {
  pointerDown: () => ipcRenderer.send('pointer-down'),
  pointerUp: (isClick) => ipcRenderer.send('pointer-up', { isClick }),
  onState: (callback) => {
    ipcRenderer.on('pet-state', (_event, data) => callback(data));
  },
  onSpritePack: (callback) => {
    ipcRenderer.on('sprite-pack', (_event, data) => callback(data));
  },
});
