"""film.py native|rust OUTDIR CONTROLPORT PORT EXE JOBS: films the avatar in every job (npz with times and pictures)."""
import sys,time,json,threading,ctypes
from pathlib import Path
R=Path.cwd()
for p in ('tools/parity-563','tools/parity-563/scenarios','tools/automation-563','tools/automation'): sys.path.insert(0,str(R/p))
import numpy as np, psutil, win32gui as gui, win32process
from PIL import Image
from windows_capture import WindowsCapture
import drivers, parity563
who,out,hp,port,exe=sys.argv[1:6]; out=Path(out)/who; out.mkdir(parents=True,exist_ok=True)
jobs=json.load(open(sys.argv[6]))   # [[name, [scene lines], [x,y], inputs, updates]]
dpi=ctypes.windll.user32.SetThreadDpiAwarenessContext; dpi.restype=ctypes.c_void_p; dpi.argtypes=[ctypes.c_void_p]; dpi(-4)
c=parity563.Control('127.0.0.1',int(hp))
d=(drivers.Native if who=='native' else drivers.Rust)('127.0.0.1',int(port),*([] if who=='native' else [exe]))
film=None; box=None; HALF=(140,170)
def window(pid):
    w=[]
    gui.EnumWindows(lambda h,_: w.append(h) if gui.IsWindowVisible(h) and win32process.GetWindowThreadProcessId(h)[1]==pid else None,None)
    return max(w,key=lambda h:gui.GetClientRect(h)[2]*gui.GetClientRect(h)[3])
def start(hwnd):
    cap=WindowsCapture(cursor_capture=False,window_hwnd=hwnd)
    last=[0]
    @cap.event
    def on_frame_arrived(frame,control):
        global box
        now=time.perf_counter()
        if film is None or now-last[0]<.04: return
        last[0]=now
        b=frame.frame_buffer; H,W=b.shape[:2]
        if box is None:
            dpi(-4)
            cw,ch=gui.GetClientRect(hwnd)[2:]; x,y=gui.ClientToScreen(hwnd,(0,0)); r=gui.GetWindowRect(hwnd)
            dx=(W-cw)//2; dy=H-ch-dx if (W!=cw) else H-ch
            s=cw/1024; cx,cy=dx+cw/2,dy+ch/2
            box=[int(cx-HALF[0]*s),int(cy-HALF[1]*s),int(cx+HALF[0]*s),int(cy+HALF[1]*s)]; print('frame',W,H,'client',cw,ch,'box',box,flush=True)
        x0,y0,x1,y1=box
        film.append((now,b[y0:y1,x0:x1,2::-1].copy()))
    @cap.event
    def on_closed(): pass
    return cap.start_free_threaded()
bad=[]
c('world '+d.world,'clear')
try:
    d.launch(); d.enter_world(d.world); time.sleep(2)
    if who=='native':
        for r in d.game.state['script'].exports_sync.screen(True):
            if 'Grab' in r['path'] or 'Console' in r['path'].split('/')[-1]: print(r['path'],r['pos'],r['size'])
    d.clear_view(); time.sleep(1)
    pid=d.process.pid; ctl=start(window(pid)); scene0=None
    for name,scene,wear,pos,inputs,updates,*more in jobs:
        if (out/f'{name}.npz').exists(): continue
        lines=['world '+d.world]
        if scene!=scene0: lines+=['clear',*scene]
        scene0=scene
        try:
            c(*lines,'wear '+' '.join(map(str,wear)),'pos %d %d'%tuple(pos)); time.sleep(.55)
            film=[]; t0=time.perf_counter(); d.script(inputs,updates)
            for at,line in (more[0] if more else []):
                time.sleep(max(0,t0+at-time.perf_counter())); c('world '+d.world,line)
            r=drivers.wait(lambda:(r:=d.result()).get('done') and r,10+updates*.05,'script'); f,film=film,None
            if 'trace' not in r: raise RuntimeError(r.get('error'))
            size=(HALF[0]*2,HALF[1]*2)
            im=np.stack([np.asarray(Image.fromarray(a).resize(size,Image.BOX)) for _,a in f])
            np.savez_compressed(out/f'{name}.npz',t=np.array([t-t0 for t,_ in f]),im=im)
            print(name,len(f),flush=True)
            if name.startswith('full'):
                q=(out/f'{name}.png').resolve(); q.unlink(missing_ok=True)
                if who=='native': q.write_bytes(d.game.screenshot_png())
                else: d._request('screenshot',path=str(q)); time.sleep(1.5)
        except Exception as e:
            bad.append(name); print(name,'FAILED',e,flush=True)
            if psutil.pid_exists(pid) is False: raise
    ctl.stop()
    if who=='native': (out/'full.png').write_bytes(d.game.screenshot_png())
    else:
        f=(out/'full.png').resolve(); f.unlink(missing_ok=True); d._request('screenshot',path=str(f)); time.sleep(2)
finally:
    film=None; d.close(); print('failed',bad,flush=True)
