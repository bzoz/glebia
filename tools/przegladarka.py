"""Uruchamia target/web (albo podany adres) w Chrome bez okna i robi zrzuty. Bez dodatkowych bibliotek.

python tools/przegladarka.py wynik.png [--adres URL] [--rozmiar 390x844] [--dpr 3] [--dotyk] [--gl] [kroki...]
Kroki: "stuk X Y", "ciag X0 Y0 X1 Y1", "czekaj S", "zrzut plik.png". Wspolrzedne w pikselach strony.
"""
import base64, functools, http.server, json, os, socket, struct, subprocess, sys, tempfile, threading, time, urllib.request

CHROME = os.environ.get('CHROME', 'C:/Program Files/Google/Chrome/Application/chrome.exe')


class Ws:
    def __init__(self, url):
        host, path = url[5:].split('/', 1)
        name, port = host.split(':')
        self.s = socket.create_connection((name, int(port)), 20)
        key = base64.b64encode(os.urandom(16)).decode()
        self.s.sendall(f'GET /{path} HTTP/1.1\r\nHost: {host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n'.encode())
        head = b''
        while b'\r\n\r\n' not in head:
            head += self.s.recv(1)
        self.n, self.log = 0, []

    def read(self, n):
        out = b''
        while len(out) < n:
            part = self.s.recv(n - len(out))
            if not part:
                raise EOFError
            out += part
        return out

    def message(self):
        out = b''
        while True:
            a, b = self.read(2)
            n = b & 127
            if n == 126:
                n = struct.unpack('>H', self.read(2))[0]
            elif n == 127:
                n = struct.unpack('>Q', self.read(8))[0]
            out += self.read(n)
            if a & 128:
                return json.loads(out)

    def call(self, method, **params):
        self.n += 1
        data = json.dumps({'id': self.n, 'method': method, 'params': params}).encode()
        n = len(data)
        head = bytes([129]) + (bytes([128 | n]) if n < 126 else bytes([128 | 126]) + struct.pack('>H', n) if n < 65536 else bytes([255]) + struct.pack('>Q', n))
        self.s.sendall(head + bytes(4) + data)
        while True:
            m = self.message()
            if m.get('id') == self.n:
                if 'error' in m:
                    raise RuntimeError(m['error'])
                return m['result']
            self.log.append(m)


def main():
    args = sys.argv[1:]

    def opt(name, default):
        if name in args:
            i = args.index(name)
            v = args[i + 1]
            del args[i:i + 2]
            return v
        return default

    def flag(name):
        if name in args:
            args.remove(name)
            return True
        return False

    url, size, dpr = opt('--adres', ''), opt('--rozmiar', '1440x810'), float(opt('--dpr', '1'))
    touch, gl = flag('--dotyk'), flag('--gl')
    out, steps = args[0], args[1:]
    w, h = map(int, size.split('x'))
    if not url:
        class Quiet(http.server.SimpleHTTPRequestHandler):
            def log_message(self, *a):
                pass
        Quiet.extensions_map['.wasm'] = 'application/wasm'
        srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(Quiet, directory='target/web'))
        threading.Thread(target=srv.serve_forever, daemon=True).start()
        url = f'http://127.0.0.1:{srv.server_port}/'
    if gl:
        url += '?gl'
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as home:
        p = subprocess.Popen([CHROME, '--headless=new', '--remote-debugging-port=0', f'--user-data-dir={home}', '--no-first-run', '--enable-gpu', '--use-angle=d3d11', '--hide-scrollbars', f'--force-device-scale-factor={dpr:g}', 'about:blank'], stderr=subprocess.DEVNULL)
        try:
            f = os.path.join(home, 'DevToolsActivePort')
            for _ in range(100):
                if os.path.exists(f) and open(f).read().count('\n'):
                    break
                time.sleep(0.1)
            port = open(f).read().split()[0]
            tab = next(t for t in json.load(urllib.request.urlopen(f'http://127.0.0.1:{port}/json')) if t['type'] == 'page')
            ws = Ws(tab['webSocketDebuggerUrl'].replace('localhost', '127.0.0.1'))
            ws.call('Runtime.enable')
            ws.call('Log.enable')
            ws.call('Emulation.setDeviceMetricsOverride', width=w, height=h, deviceScaleFactor=0, mobile=False)
            if touch:
                ws.call('Emulation.setTouchEmulationEnabled', enabled=True, maxTouchPoints=2)
            # Chrome bez pulpitu nie oddaje plotna WebGPU: gra dostaje zamiast niego zwykla teksture, ktora da sie odczytac.
            ws.call('Page.enable')
            ws.call('Page.addScriptToEvaluateOnNewDocument', source="""{
                let conf = null, tex = null;
                if (window.GPUCanvasContext) {
                    const p = GPUCanvasContext.prototype, set = p.configure;
                    p.configure = function (c) { conf = c; tex = null; return set.call(this, c); };
                    p.getCurrentTexture = function () {
                        const c = this.canvas;
                        if (!tex || tex.width !== c.width || tex.height !== c.height) tex = conf.device.createTexture({ size: [c.width, c.height], format: conf.format, usage: 1 | 16, viewFormats: conf.viewFormats || [] });
                        return tex;
                    };
                }
                const png = (d, r) => r(d.toDataURL('image/png').split(',')[1]);
                const raf = window.requestAnimationFrame.bind(window);
                window.requestAnimationFrame = f => raf(async t => {
                    f(t);
                    const c = document.querySelector('canvas'), done = window.__zrzut;
                    if (!done || !c) return;
                    window.__zrzut = null;
                    const d = document.createElement('canvas'), [w, h] = [d.width, d.height] = [c.width, c.height], x = d.getContext('2d');
                    if (!tex) { x.drawImage(c, 0, 0); return png(d, done); }
                    const row = Math.ceil(w * 4 / 256) * 256, dev = conf.device;
                    const b = dev.createBuffer({ size: row * h, usage: 1 | 8 }), e = dev.createCommandEncoder();
                    e.copyTextureToBuffer({ texture: tex }, { buffer: b, bytesPerRow: row }, [w, h]);
                    dev.queue.submit([e.finish()]);
                    await b.mapAsync(1);
                    const s = new Uint8Array(b.getMappedRange()), im = x.createImageData(w, h), swap = conf.format.startsWith('bgra');
                    for (let y = 0; y < h; y++) for (let i = 0; i < w; i++) {
                        const p = y * row + i * 4, q = (y * w + i) * 4;
                        im.data[q] = s[p + (swap ? 2 : 0)]; im.data[q + 1] = s[p + 1]; im.data[q + 2] = s[p + (swap ? 0 : 2)]; im.data[q + 3] = 255;
                    }
                    b.destroy();
                    x.putImageData(im, 0, 0);
                    png(d, done);
                });
            }""")
            ws.call('Page.navigate', url=url)
            js = lambda e: ws.call('Runtime.evaluate', expression=e, awaitPromise=True, returnByValue=True)['result'].get('value')
            start = time.time()
            while time.time() - start < 30 and not js("document.getElementById('stan')?.hidden === true"):
                time.sleep(0.2)
            print('plotno', js("(c => [c.width, c.height, devicePixelRatio, innerWidth, innerHeight].join(' '))(document.querySelector('canvas'))"))
            print('start %.1f s' % (time.time() - start), '| WebGPU:', js('!!navigator.gpu'), '| napis:', js("(b => b && !b.hidden ? b.textContent : 'gra dziala')(document.getElementById('stan'))"))

            def shot(path):
                time.sleep(0.4)
                data = js("new Promise(r => window.__zrzut = r)")
                open(path, 'wb').write(base64.b64decode(data))

            def drag(a, b, n):
                for i in range(n + 2):
                    k = min(i, n) / max(n, 1)
                    x, y = a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k
                    kind = 0 if i == 0 else 2 if i == n + 1 else 1
                    if touch:
                        ws.call('Input.dispatchTouchEvent', type=['touchStart', 'touchMove', 'touchEnd'][kind], touchPoints=[] if kind == 2 else [{'x': x, 'y': y}])
                    else:
                        ws.call('Input.dispatchMouseEvent', type=['mousePressed', 'mouseMoved', 'mouseReleased'][kind], x=x, y=y, button='left', buttons=int(kind != 2), clickCount=1)
                    time.sleep(0.04)

            for s in steps:
                name, *r = s.split(' ')
                if name == 'czekaj':
                    time.sleep(float(r[0]))
                elif name == 'zrzut':
                    shot(r[0])
                else:
                    v = [float(x) for x in r]
                    if not touch:
                        ws.call('Input.dispatchMouseEvent', type='mouseMoved', x=v[0], y=v[1])
                        time.sleep(0.05)
                    drag(v[:2], v[2:] or v[:2], 8 if v[2:] else 0)
            shot(out)
            fps = js("new Promise(r => { let n = 0; const t = performance.now(); const f = () => { n++; const d = performance.now() - t; d > 1500 ? r(n / d * 1000) : requestAnimationFrame(f) }; f() })")
            print('klatek na sekunde %.0f' % fps, '| pamiec:', js("(localStorage.getItem('glebia-projekt') || '').length"), 'znakow')
            for m in ws.log:
                if m['method'] == 'Runtime.exceptionThrown':
                    e = m['params']['exceptionDetails']
                    print('WYJATEK', e.get('exception', {}).get('description', e['text'])[:600])
                if m['method'] == 'Runtime.consoleAPICalled' and m['params']['type'] in ('error', 'warning'):
                    print('KONSOLA', str([a.get('value', a.get('description')) for a in m['params']['args']])[:600])
                if m['method'] == 'Log.entryAdded' and m['params']['entry']['level'] in ('error', 'warning'):
                    print('LOG', m['params']['entry']['text'][:600])
        finally:
            subprocess.run(['taskkill', '/T', '/F', '/PID', str(p.pid)], capture_output=True) if os.name == 'nt' else p.kill()


main()
