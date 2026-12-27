const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('starfrontDesktop', {
  platform: process.platform,
  readSave: () => ipcRenderer.sendSync('starfront:read-save'),
  writeSave: (data) => ipcRenderer.send('starfront:write-save', data),
});
