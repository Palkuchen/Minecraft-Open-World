"""Takes pictures of the draft. usage: shoot.py CHROME OUT_DIR [VIEWS_JSON]"""

import functools
import http.server
import json
import pathlib
import sys
import threading

from playwright.sync_api import sync_playwright

DRAFT = pathlib.Path(__file__).resolve().parent.parent
SIZE = {"width": 1280, "height": 720}
CHROME_FLAGS = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"]
LOAD_TIMEOUT_MS = 120_000


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


def main(chrome, out_dir, views_json=None):
    out = pathlib.Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(QuietHandler, directory=DRAFT))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=chrome, args=CHROME_FLAGS)
        page = browser.new_page(viewport=SIZE)
        page.on("console", lambda message: message.type == "error" and print(message.text))
        page.goto(f"http://127.0.0.1:{server.server_port}/index.html")
        page.wait_for_function("window.faehrlicht || document.getElementById('loading')?.textContent.includes('nicht starten')", timeout=LOAD_TIMEOUT_MS)
        if not page.evaluate("Boolean(window.faehrlicht)"):
            sys.exit(page.inner_text("#loading"))
        views = json.loads(views_json) if views_json else page.evaluate("import('./src/plan.js').then(plan => plan.VIEWS)")
        page.add_style_tag(content="nav { display: none }")
        for number, view in enumerate(views, 1):
            page.evaluate("view => { faehrlicht.show(view); faehrlicht.draw(); }", view)
            page.screenshot(path=out / f"{number:02}.jpg", type="jpeg", quality=88)
            print(number, view.get("name", ""))
        browser.close()


if __name__ == "__main__":
    main(*sys.argv[1:])
