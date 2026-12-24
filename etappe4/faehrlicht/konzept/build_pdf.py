"""Prints the concept. usage: build_pdf.py CHROME OUT.pdf"""

import functools
import http.server
import pathlib
import sys
import threading

from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parent.parent


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


def main(chrome, out):
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(QuietHandler, directory=ROOT))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=chrome)
        page = browser.new_page()
        page.goto(f"http://127.0.0.1:{server.server_port}/konzept/konzept.html")
        page.wait_for_selector("body[data-ready]")
        page.pdf(path=out, prefer_css_page_size=True, print_background=True)
        browser.close()


if __name__ == "__main__":
    main(*sys.argv[1:])
