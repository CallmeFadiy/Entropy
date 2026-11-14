import sys

from playwright.sync_api import sync_playwright

url = sys.argv[1] if len(sys.argv) > 1 else "http://localhost:1420"
out = sys.argv[2] if len(sys.argv) > 2 else "docs/verification/shell.png"
selector = sys.argv[3] if len(sys.argv) > 3 else "[data-testid=app]"

with sync_playwright() as playwright:
    browser = playwright.chromium.launch()
    page = browser.new_page(viewport={"width": 1400, "height": 1000})
    page.goto(url)
    page.wait_for_selector(selector, timeout=30_000)
    page.wait_for_timeout(300)
    page.screenshot(path=out, full_page=True)
    print(f"saved {out}")
    browser.close()
