#!/usr/bin/env python3
"""Private loopback launcher. Never serves the checkout, art or source recordings."""
import argparse
import functools
import http.server
import pathlib
import webbrowser

ROOT = pathlib.Path(__file__).resolve().parent
GAME = (ROOT.parent / 'dist' if ROOT.name == 'tools' else ROOT / 'game').resolve()


class Grove(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        '.wasm': 'application/wasm', '.glb': 'model/gltf-binary',
        '.webp': 'image/webp', '.ogg': 'audio/ogg', '.js': 'text/javascript',
    }

    def list_directory(self, path):
        self.send_error(404)

    def log_message(self, fmt, *args):
        if len(args) > 1 and str(args[1])[0] in '45':
            super().log_message(fmt, *args)

    def end_headers(self):
        self.send_header('Cross-Origin-Resource-Policy', 'same-origin')
        self.send_header('Cache-Control', 'no-cache')
        super().end_headers()


def run():
    opts = argparse.ArgumentParser()
    opts.add_argument('--port', type=int, default=0)
    opts.add_argument('--quiet', action='store_true')
    opts.add_argument('--tour', action='store_true')
    args = opts.parse_args()
    if not (GAME / 'index.html').is_file():
        raise SystemExit('The game folder is missing. Rebuild with npm run build in web or extract the entire archive.')
    handler = functools.partial(Grove, directory=str(GAME))
    with http.server.ThreadingHTTPServer(('127.0.0.1', args.port), handler) as server:
        url = 'http://127.0.0.1:{}/'.format(server.server_port)
        print('Anemoia · The Last Stop\n' + url, flush=True)
        if not args.quiet:
            print('Leave this window open while playing. Press Control-C here to quit.')
            webbrowser.open(url + ('?tour' if args.tour else ''))
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass


if __name__ == '__main__':
    run()
