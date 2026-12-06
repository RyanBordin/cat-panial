const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('catAPI', {
  onPose: (cb) => ipcRenderer.on('pose', (_e, p) => cb(p)),
  onLook: (cb) => ipcRenderer.on('look', (_e, l) => cb(l)),
  hover: (over) => ipcRenderer.send('hover', over),
  grab: (lx, ly) => ipcRenderer.send('grab', { lx, ly }),
  release: () => ipcRenderer.send('release'),
});
