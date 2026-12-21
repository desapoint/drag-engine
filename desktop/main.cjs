const { app, BrowserWindow, Menu, net, protocol, session } = require('electron');
const { pathToFileURL } = require('node:url');
const path = require('node:path');
const fs = require('node:fs');
const page = 'drag-engine://game/index.html';
const html = pathToFileURL(path.join(__dirname, 'index.html')).href;
const smoke = process.argv.find(arg => ['--smoke-write', '--smoke-read'].includes(arg));
const smokeDirectory = smoke && process.env.DRAG_SMOKE_DIR;
if (smokeDirectory) app.setPath('userData', path.resolve(smokeDirectory));
protocol.registerSchemesAsPrivileged([{
  scheme: 'drag-engine', privileges: { standard: true, secure: true, supportFetchAPI: true, codeCache: true }
}]);

async function verify(win) {
  const stage = smoke === '--smoke-write' ? 'write' : 'read';
  const result = await win.webContents.executeJavaScript(`
    (async () => {
      const get = id => document.getElementById(id);
      const visible = name => !document.querySelector('[data-screen="' + name + '"]').hidden;
      for (let i = 0; i < 200 && (!document.body.classList.contains('civic-art-ready') ||
          get('load').textContent !== 'Prototype prêt.'); i++) await new Promise(r => setTimeout(r, 50));
      if (!visible('title') || !document.body.classList.contains('civic-art-ready') ||
          get('load').textContent !== 'Prototype prêt.' || !window.isSecureContext) return false;
      if ('${stage}' === 'write') {
        get('open-create').click();
        get('save-name').value = 'Windows smoke';
        get('create-seed').value = '123';
        get('create-start').click();
        return visible('map');
      }
      get('open-slots').click();
      return document.body.innerText.includes('Windows smoke');
    })()`);
  if (!result) throw new Error('Windows game smoke did not reach the expected state: ' + stage);
  fs.writeFileSync(path.join(smokeDirectory, stage + '.ok'), 'pass\n');
  app.quit();
}

app.whenReady().then(async () => {
  Menu.setApplicationMenu(null);
  protocol.handle('drag-engine', req => req.url === page && req.method === 'GET'
    ? net.fetch(html) : new Response(null, {status: 404}));
  session.defaultSession.setPermissionRequestHandler((_contents, _permission, done) => done(false));
  session.defaultSession.setPermissionCheckHandler(() => false);
  session.defaultSession.webRequest.onBeforeRequest({urls:['http://*/*','https://*/*']},
    (_details, done) => done({cancel:true}));
  const win = new BrowserWindow({
    title: 'Drag Engine', backgroundColor:'#11141a', width:1280, height:800,
    minWidth:360, minHeight:580, show:!smokeDirectory,
    webPreferences:{sandbox:true, contextIsolation:true, nodeIntegration:false, devTools:false}
  });
  win.webContents.setWindowOpenHandler(() => ({action:'deny'}));
  win.webContents.on('will-navigate', (event, url) => { if (url !== page) event.preventDefault(); });
  await win.loadURL(page);
  if (smokeDirectory) await verify(win);
}).catch(error => {
  console.error(error);
  if (smokeDirectory) fs.writeFileSync(path.join(smokeDirectory, 'failure.txt'), String(error));
  app.exit(1);
});
app.on('window-all-closed', () => app.quit());
