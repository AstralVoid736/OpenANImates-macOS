// The only window is an offscreen surface. IPC stays on the parent's pipes.
'use strict'
const {app, BrowserWindow, session} = require('electron')
const {join} = require('node:path')
const {mkdirSync} = require('node:fs')
const {createInterface} = require('node:readline')
const url = 'https://lampa.app/'
const width = 1280, height = 720
const data = join(app.getPath('appData'), 'OpenANImates', 'Lampa')
mkdirSync(data, {recursive:true, mode:0o700})
app.setPath('userData', data)
app.setPath('sessionData', data)
app.commandLine.appendSwitch('force-device-scale-factor','1')
// The game consumes CPU bitmaps. Avoid GPU readback from a hidden Wayland surface.
if (process.platform==='linux') app.disableHardwareAcceleration()
app.enableSandbox()
let win, stopped = false, drawing = true, busy = false, dirty = false
let gain = Math.min(100, Math.max(0, Number(process.argv.at(-1)) || 0))
function finish(code=0) {
  if (stopped) return
  stopped = true
  if (win && !win.isDestroyed()) {
    win.webContents.session.flushStorageData()
    win.destroy()
  }
  app.exit(code)
}
process.stdout.on('error', () => finish())
app.on('window-all-closed', () => finish())

const keys = {ArrowUp:38, ArrowDown:40, ArrowLeft:37, ArrowRight:39,
  Enter:13, Backspace:8, Escape:27, Space:32, Tab:9, Delete:46}
function volume(web) {
  web.setAudioMuted(gain===0)
  // The page can replace the player when the selected episode changes.
  web.executeJavaScriptInIsolatedWorld(197,[{code:
    'globalThis.tvGain='+gain/100+';'+
    'globalThis.tvApply ??= (e)=>{if(e instanceof HTMLMediaElement)e.volume=globalThis.tvGain};'+
    'globalThis.tvPlay ??= (e)=>globalThis.tvApply(e.target);'+
    'document.addEventListener("play",globalThis.tvPlay,true);'+
    'document.querySelectorAll("video,audio").forEach(globalThis.tvApply);'
  }]).catch(()=>{})
}
async function control(web,c) {
  if (stopped || web.isDestroyed()) return
  if (c.op==='volume' && Number.isInteger(c.value)) {
    gain=Math.min(100,Math.max(0,c.value))
    volume(web)
  } else if (c.op==='paint' && drawing!==c.value) {
    drawing=c.value
    if (drawing) { web.startPainting(); web.invalidate() }
    else web.stopPainting()
  } else if (c.op==='key' && Object.hasOwn(keys,c.key)) {
    const key={key:c.key==='Space'?' ':c.key,code:c.key,
      windowsVirtualKeyCode:keys[c.key],nativeVirtualKeyCode:keys[c.key]}
    await web.debugger.sendCommand('Input.dispatchKeyEvent',{type:'keyDown',...key,
      ...(c.key==='Space'?{text:' '}:{})})
    await web.debugger.sendCommand('Input.dispatchKeyEvent',{type:'keyUp',...key})
  } else if (c.op==='text' && typeof c.value==='string') {
    await web.debugger.sendCommand('Input.insertText',{text:c.value.slice(0,512)})
  } else if (c.op==='mouse' && Number.isFinite(c.x) && Number.isFinite(c.y)) {
    const x=Math.max(0,Math.min(width-1,c.x)), y=Math.max(0,Math.min(height-1,c.y))
    if (c.kind==='wheel') {
      await web.debugger.sendCommand('Input.dispatchMouseEvent',{type:'mouseWheel',x,y,deltaX:0,deltaY:c.dy})
    } else if (['mouseMoved','mousePressed','mouseReleased'].includes(c.kind)) {
      const click=c.kind!=='mouseMoved'
      await web.debugger.sendCommand('Input.dispatchMouseEvent',{type:c.kind,x,y,
        button:click?'left':'none',buttons:c.down?1:0,clickCount:click?1:0})
    }
  }
}

app.whenReady().then(async()=>{
  if (process.platform==='darwin') app.dock.hide()
  const profile=session.fromPartition('persist:lampa')
  profile.setPermissionRequestHandler((_contents,_permission,answer)=>answer(false))
  profile.setPermissionCheckHandler(()=>false)
  profile.on('will-download',event=>event.preventDefault())
  win=new BrowserWindow({width,height,show:false,frame:false,useContentSize:true,
    backgroundColor:'#101219',skipTaskbar:true,
    webPreferences:{session:profile,offscreen:true,backgroundThrottling:false,
      sandbox:true,contextIsolation:true,nodeIntegration:false,webviewTag:false,
      webSecurity:true,allowRunningInsecureContent:false,navigateOnDragDrop:false,
      autoplayPolicy:'no-user-gesture-required'}})
  const web=win.webContents
  // Lampa selects its desktop client by UA. This surface has only web APIs.
  web.setUserAgent(web.getUserAgent().replace(/\sElectron\/[^\s]+/gi,''))
  web.setWindowOpenHandler(()=>({action:'deny'}))
  const restrict=(event,destination)=>{
    try { if (new URL(event.url ?? destination).origin===new URL(url).origin) return } catch {}
    event.preventDefault()
  }
  web.on('will-navigate',restrict)
  web.on('will-redirect',(event,destination,_same,main)=>{if (event.isMainFrame ?? main) restrict(event,destination)})
  web.on('render-process-gone',()=>finish(3))
  web.setFrameRate(30)
  let ready=false, sent=false
  function publish(image) {
    if (stopped || !ready || !drawing || !image || image.isEmpty()) return
    if (busy) { dirty=true; return }
    const size=image.getSize()
    if (size.width!==width || size.height!==height) image=image.resize({width,height})
    const pixels=image.toBitmap()
    if (pixels.length!==width*height*4) { finish(4); return }
    if (!sent) {
      // Discard the compositor clear and the site's solid splash background.
      const first=pixels.readUInt32LE(0)
      let i=4
      while (i<pixels.length && pixels.readUInt32LE(i)===first) i+=4*31
      if (i>=pixels.length) return
      sent=true
    }
    busy=true
    process.stdout.write('OA-TV\n')
    process.stdout.write(pixels,()=>{
      busy=false
      if (dirty && !stopped && drawing) {dirty=false;web.invalidate()}
    })
  }
  web.on('paint',(_event,_dirty,image)=>publish(image))
  // Native input needs a focused top-level window. This private session only
  // targets the offscreen page. No remote debugging port or host input.
  web.debugger.attach()
  const cdp=(method,params)=>web.debugger.sendCommand(method,params).catch(()=>{})
  await cdp('Emulation.setFocusEmulationEnabled',{enabled:true})
  let queued=Promise.resolve()
  const lines=createInterface({input:process.stdin, crlfDelay:Infinity})
  lines.on('close',()=>finish())
  lines.on('line',line=>{
    if (line.length>8192) return
    let cmd
    try {cmd=JSON.parse(line)} catch {return}
    queued=queued.then(()=>control(web,cmd)).catch(()=>{})
  })
  web.on('dom-ready',()=>volume(web))
  // The host schedules its bundle dynamically. Readiness can precede
  // window.load by minutes when a poster or an API request stalls.
  const delay=ms=>new Promise(resolve=>setTimeout(resolve,ms))
  const status=(stage,n=0)=>{
    if (!stopped && !sent) process.stdout.write('OA-LOAD '+stage+' '+n+'\n')
  }
  let bundle, bytes=0, failed=0, navigated=false
  web.on('did-navigate',(_e,_url,http)=>{
    navigated=true
    if (http>=400) failed=5
  })
  const network=(_event,method,p)=>{
    if (method==='Network.requestWillBeSent' && p.type==='Script'
        && /^https:\/\/lampa\.app\/(?:[^?#]*\/)?app(?:\.min)?\.js(?:[?#]|$)/.test(p.request.url)) {
      bundle=p.requestId
      bytes=0
      status('bundle')
    }
    if (!bundle || p.requestId!==bundle) return
    if (method==='Network.dataReceived') {
      const prev=bytes
      bytes+=p.dataLength
      if ((prev>>16)!==(bytes>>16)) status('bundle',bytes)
    } else if (method==='Network.loadingFailed' ||
               (method==='Network.responseReceived' && p.response.status>=400)) {
      failed=8
    } else if (method==='Network.loadingFinished') {
      status('catalog')
      bundle=null
    }
  }
  web.debugger.on('message',network)
  await cdp('Network.enable',{})
  // Only the Rust owner enforces the startup deadline. Retry once on
  // an actual network failure, keeping the persistent Chromium cache.
  for (let attempt=0;attempt<2 && !stopped;attempt++) {
    failed=0
    navigated=false
    bundle=null
    status(attempt?'retry':'page')
    let loaded=false
    web.loadURL(url).then(()=>{loaded=true}).catch(error=>{
      if (!stopped && error.code!=='ERR_ABORTED' && error.errno!==-3) failed=5
    })
    while (!stopped && !failed) {
      await delay(350)
      if (!navigated || stopped || failed) continue
      const result=await cdp('Runtime.evaluate',{returnByValue:true,expression:
        'window.appready ? 1 : document.querySelector(".no-network:not(.hide)")?.getClientRects().length ? -1 : '+
        'document.querySelector("#app > *, .modal, .selectbox, .welcome .selector") ? 1 : 0'})
      const state=result?.result?.value
      // The site's offline banner may appear while a slow script is
      // still downloading. Never reload halfway through that request.
      if (state===-1 && loaded && !bundle) { failed=6; break }
      if (state!==1 || stopped) continue
      web.debugger.removeListener('message',network)
      await cdp('Network.disable',{})
      status('frame')
      ready=true
      web.startPainting()
      web.invalidate()
      // The first complete paint can precede the readiness signal.
      for (let n=0;n<6 && !stopped && !sent;n++) {
        await delay(350)
        if (!sent && !stopped) publish(await web.capturePage(undefined,{stayHidden:true}).catch(()=>null))
      }
      // A late first paint is still valid. The parent owns the timeout.
      return
    }
    if (!attempt && !stopped) await delay(900)
  }
  finish(failed || 6)
}).catch(()=>finish(2))
