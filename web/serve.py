"""Serves web/ on http://localhost:8000 (the worker and the wasm need http). --dev also serves
the WA folder read-only at /wa/ and its replays at /wa-list and /replay/, for /?dev
(localhost only; env WA_ROOT, REPLAYS)."""
import http.server, json, os, sys, urllib.parse

WEB = os.path.dirname(os.path.abspath(__file__))
WA = os.environ.get('WA_ROOT', r'C:\GOG Games\Worms Armageddon')
DEV = '--dev' in sys.argv
REPLAYS = os.environ.get('REPLAYS', os.path.join(WA, 'User', 'Games'))


def find(rel):
    # a path under the WA folder, any case
    p = WA
    for part in [x for x in rel.replace('\\', '/').split('/') if x and x not in ('.', '..')]:
        names = {n.lower(): n for n in os.listdir(p)} if os.path.isdir(p) else {}
        if part.lower() not in names:
            return None
        p = os.path.join(p, names[part.lower()])
    return p if os.path.isfile(p) else None


class H(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *a, **k):
        super().__init__(*a, directory=WEB, **k)

    def end_headers(self):
        self.send_header('Cache-Control', 'no-store')
        super().end_headers()

    def do_GET(self):
        path = urllib.parse.unquote(urllib.parse.urlparse(self.path).path)
        if DEV and path == '/wa-list':
            names = [n for n in os.listdir(REPLAYS) if n.lower().endswith('.wagame')]
            return self.reply(json.dumps(names).encode(), 'application/json')
        if DEV and path.startswith('/replay/'):
            f = os.path.join(REPLAYS, os.path.basename(path[8:]))
            if not os.path.isfile(f):
                return self.send_error(404)
            return self.reply(open(f, 'rb').read(), 'application/octet-stream')
        if DEV and path.startswith('/wa/'):
            f = find(path[4:])
            if not f:
                return self.send_error(404)
            return self.reply(open(f, 'rb').read(), 'application/octet-stream')
        return super().do_GET()

    def reply(self, data, ctype):
        self.send_response(200)
        self.send_header('Content-Type', ctype)
        self.send_header('Content-Length', str(len(data)))
        self.end_headers()
        self.wfile.write(data)


http.server.SimpleHTTPRequestHandler.extensions_map['.wasm'] = 'application/wasm'
print(f'http://localhost:8000/{"?dev" if DEV else ""}')
http.server.ThreadingHTTPServer(('127.0.0.1', 8000), H).serve_forever()
