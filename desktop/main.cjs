const { app, BrowserWindow, ipcMain, session } = require('electron');
const path = require('node:path');
const fs = require('node:fs');

// High-performance GPU acceleration flags for silky 60-144 FPS 3D gameplay
app.commandLine.appendSwitch('enable-gpu-rasterization');
app.commandLine.appendSwitch('enable-zero-copy');
app.commandLine.appendSwitch('ignore-gpu-blocklist');

function getSaveFilePath() {
  const dir = path.join(app.getPath('userData'), 'saves');
  fs.mkdirSync(dir, { recursive: true });
  return path.join(dir, 'starwars-outer-rim-save.json');
}

function createWindow() {
  const win = new BrowserWindow({
    width: 1440,
    height: 860,
    minWidth: 1024,
    minHeight: 640,
    title: 'STAR WARS: OUTER RIM',
    icon: path.join(__dirname, 'icon.png'),
    backgroundColor: '#050811',
    autoHideMenuBar: true,
    webPreferences: {
      preload: path.join(__dirname, 'preload.cjs'),
      contextIsolation: true,
      nodeIntegration: false,
      backgroundThrottling: false,
    },
  });

  const devUrl = process.env.STARFRONT_DEV_URL;
  if (devUrl) {
    win.loadURL(devUrl);
  } else {
    const packagedClient = path.join(__dirname, 'client', 'index.html');
    const localClient = path.join(__dirname, '..', 'client', 'dist', 'index.html');
    win.loadFile(fs.existsSync(packagedClient) ? packagedClient : localClient);
  }
}

ipcMain.on('starfront:read-save', (event) => {
  try {
    const file = getSaveFilePath();
    if (!fs.existsSync(file)) {
      event.returnValue = null;
      return;
    }
    event.returnValue = JSON.parse(fs.readFileSync(file, 'utf-8'));
  } catch {
    event.returnValue = null;
  }
});

ipcMain.on('starfront:write-save', (_event, data) => {
  try {
    const file = getSaveFilePath();
    fs.writeFileSync(file, JSON.stringify(data, null, 2), 'utf-8');
  } catch (err) {
    console.error('[STAR WARS DESKTOP] Failed to save locally:', err);
  }
});

app.whenReady().then(() => {
  // Seamlessly allow WebRTC microphone (Holo-Phone Voice Chat) and FPS pointerLock
  session.defaultSession.setPermissionRequestHandler((_webContents, permission, callback) => {
    if (permission === 'media' || permission === 'pointerLock' || permission === 'fullscreen') {
      callback(true);
      return;
    }
    callback(false);
  });

  createWindow();
  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});
