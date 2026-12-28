"""Minimal local HTTPS login page for the runtime-override prototype.

Serves two kinds of response, matching how the real client's WebView login step actually
works (see docs/research/login-flow/5.63-runtime-login-override.md Section 5):

- Any path WITHOUT "validate" in it: a stub "dashboard" page that immediately navigates
  (client-side, via JS) to a URL containing "validate", simulating a one-click guest/GrowID
  choice. The real client only reads page content once the current URL contains that
  substring, so the initial dashboard page must redirect itself.
- Any path WITH "validate" in it: the literal JSON result as the whole HTML document body
  (no tags), the same technique the real service uses (see
  docs/evidence/login-flow/google-login-probe.js captures) so that the client's
  `JSON.parse(document.body.innerHTML)` succeeds.

Standalone and offline: this talks to nobody but the WebView2 instance that connects to it.
Run with -I (see AGENTS.md) since it is not itself an untrusted download, but the habit is
cheap:  python -I mock_login_page.py --cert out/mock-login.crt.pem --key out/mock-login.key.pem
"""
import argparse
import http.server
import json
import ssl
import sys


def make_handler(token: str):
    class Handler(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def _respond(self, body: bytes, content_type: str = "text/html") -> None:
            self.send_response(200)
            self.send_header("Content-Type", content_type)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self) -> None:  # noqa: N802 (BaseHTTPRequestHandler API)
            self.do_POST()

        def do_POST(self) -> None:  # noqa: N802
            length = int(self.headers.get("Content-Length", "0") or "0")
            if length:
                self.rfile.read(length)  # discard any posted login-text body
            if "validate" in self.path:
                result = {
                    "status": "success",
                    "token": token,
                    "accountType": "growtopia",
                    "accountAge": 2,
                }
                self._respond(json.dumps(result).encode("utf-8"))
            else:
                dashboard = (
                    "<html><body>"
                    "<p>Runtime-override mock login page (private server only)."
                    " Redirecting to the validate step...</p>"
                    "<script>location.replace('/player/growid/logon-name/validate');"
                    "</script>"
                    "</body></html>"
                ).encode("utf-8")
                self._respond(dashboard)

        def log_message(self, fmt: str, *args) -> None:  # noqa: A002
            sys.stderr.write("mock-login %s - %s\n" % (self.address_string(), fmt % args))


    return Handler


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=443,
                         help="443 matches a bare loginurl=127.0.0.1 (default https port)")
    parser.add_argument("--cert", required=True)
    parser.add_argument("--key", required=True)
    parser.add_argument("--token", default="runtime-override-test-token")
    args = parser.parse_args()

    server = http.server.ThreadingHTTPServer((args.host, args.port), make_handler(args.token))
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(args.cert, args.key)
    server.socket = context.wrap_socket(server.socket, server_side=True)
    print(f"mock login page on https://{args.host}:{args.port} (Ctrl+C to stop)", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
