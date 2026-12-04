"""Exercise the graph in the built engine Book with Python Playwright and Chromium."""
from pathlib import Path

from playwright.sync_api import expect, sync_playwright


BOOK = Path(__file__).resolve().parents[2] / "target" / "anchorbook"
GRAPH = (BOOK / "explore/anchor-graph.html").as_uri()
REQUIREMENT = "R-observation-only"
DECISION = "D-separate-check-and-repair"
DIRECT = "A-check-observation-only"
INDIRECT = "A-check-actionable-diagnostics"


def wire(page, source, target):
    return page.locator(f'.graph-wire[data-from="{source}"][data-to="{target}"]')


def read_map(page):
    page.goto((BOOK / "index.html").as_uri())
    page.locator("main").get_by_role("link", name="Explore the Anchor Graph").click()
    expect(page).to_have_url(GRAPH)
    expect(page.locator(".graph-point")).to_have_count(page.locator(".graph-entry").count())
    expect(page.locator(".graph-wire")).to_have_count(page.locator(".graph-cites a").count())

    search = page.get_by_role("searchbox", name="Find a record")
    search.fill("no match for this query")
    expect(page.locator(".graph-results")).to_have_text("No matching records. Clear the search to see all records.")
    search.fill("preserve the project during checking")
    expect(page.locator(".graph-results a")).to_have_attribute("href", "#ab-graph-" + REQUIREMENT)
    search.fill(REQUIREMENT)
    expect(page.locator(".graph-results a")).to_have_count(1)
    expect(page.locator(".graph-point:not(.dim)")).to_have_count(1)
    page.locator(".graph-results a").press("Enter")
    record_url = GRAPH + "#ab-graph-" + REQUIREMENT
    expect(page).to_have_url(record_url)
    expect(wire(page, DIRECT, REQUIREMENT)).to_have_count(1)
    expect(wire(page, DECISION, REQUIREMENT)).to_have_count(1)
    expect(wire(page, INDIRECT, DECISION)).to_have_count(0)
    page.get_by_role("button", name="Trace through decisions").click()
    expect(wire(page, INDIRECT, DECISION)).to_have_count(1)
    expect(wire(page, INDIRECT, REQUIREMENT)).to_have_count(0)
    expect(wire(page, DIRECT, DECISION)).to_have_count(1)
    expect(page.locator(f'.graph-point[data-id="{DIRECT}"]')).to_have_count(1)
    expect(page.locator(".graph-paths")).to_contain_text("via")
    page.reload()
    expect(page.locator(".graph-meta code")).to_have_text(REQUIREMENT)

    page.locator(f'.graph-relations a[href="#ab-graph-{DECISION}"]').first.click()
    expect(page.locator(".graph-meta code")).to_have_text(DECISION)
    page.go_back()
    expect(page.locator(".graph-meta code")).to_have_text(REQUIREMENT)
    page.go_forward()
    expect(page.locator(".graph-meta code")).to_have_text(DECISION)
    page.get_by_role("link", name="Open in chapter", exact=True).click()
    expect(page).to_have_url((BOOK / "authority/decisions.html").as_uri() + "#" + DECISION)
    page.locator(f"#{DECISION} .ab-graph-link").click()
    expect(page.locator(".graph-meta code")).to_have_text(DECISION)
    page.locator(f'.graph-relations a[href="#ab-graph-{REQUIREMENT}"]').click()
    expect(page.locator(".graph-meta code")).to_have_text(REQUIREMENT)


def read_narrow(page):
    page.goto(GRAPH + "#ab-graph-" + DECISION)
    page.get_by_role("combobox", name="Book theme").select_option("mdbook")
    expect(page.locator(".graph-meta code")).to_have_text(DECISION)
    page.get_by_role("combobox", name="Book theme").select_option("robot-rainbow")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.get_by_role("link", name="Text index", exact=True).click()
    expect(page.locator(".graph-text")).to_be_visible()
    page.get_by_role("link", name="Open map", exact=True).click()
    expect(page.locator(".graph-heading h2")).to_have_text("Whole Book")
    page.goto(GRAPH + "#ab-graph-R-missing")
    expect(page.locator(".graph-notice")).to_contain_text("R-missing")
    page.emulate_media(media="print")
    expect(page.locator(".graph-interactive")).to_be_hidden()
    expect(page.locator(".graph-text")).to_be_visible()


def read_text(page):
    page.goto(GRAPH + "#ab-graph-" + REQUIREMENT)
    expect(page.locator(".graph-interactive")).to_be_hidden()
    first_hop = page.locator(f'#ab-graph-{REQUIREMENT} .graph-cited-by a[href="#ab-graph-text-{DECISION}"]')
    first_hop.press("Enter")
    expect(page).to_have_url(GRAPH + "#ab-graph-text-" + DECISION)
    page.locator(f'#ab-graph-{DECISION} .graph-cited-by a[href="#ab-graph-text-{INDIRECT}"]').press("Enter")
    expect(page).to_have_url(GRAPH + "#ab-graph-text-" + INDIRECT)
    page.locator(f"#ab-graph-{INDIRECT} .graph-definition").press("Enter")
    expect(page).to_have_url((BOOK / "design/check-diagnostics.html").as_uri() + "#" + INDIRECT)
    page.goto((BOOK / "print.html").as_uri() + "#ab-graph-" + REQUIREMENT)
    page.locator(f"#ab-graph-{REQUIREMENT} .graph-definition").press("Enter")
    expect(page).to_have_url((BOOK / "print.html").as_uri() + "#" + REQUIREMENT)


def open_proof_criterion(page, interactive):
    anchor = "A-records-valid-authority"
    selected = GRAPH + "#ab-graph-" + anchor
    page.goto(selected)
    entry = page.locator(".graph-relations" if interactive else "#ab-graph-" + anchor)
    entry.get_by_role("link", name="formal-authority", exact=True).press("Enter")
    target = "ab-criterion-" + anchor + "--formal-authority"
    expect(page).to_have_url((BOOK / "design/rust-engine.html").as_uri() + "#" + target)
    criterion = page.locator("#" + target)
    expect(criterion).to_be_visible()
    expect(criterion).to_contain_text("Required verification: proof")
    expect(criterion.locator(".ab-proof-scope")).to_contain_text("Assumptions")
    page.go_back()
    expect(page).to_have_url(selected)
    expect(entry.get_by_role("link", name="formal-authority", exact=True)).to_be_visible()


if __name__ == "__main__":
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={"width": 1440, "height": 960})
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        read_map(page)
        open_proof_criterion(page, interactive=True)
        mobile = browser.new_page(viewport={"width": 390, "height": 844}, color_scheme="dark")
        mobile.on("pageerror", lambda error: errors.append(str(error)))
        read_narrow(mobile)
        text_page = browser.new_page(java_script_enabled=False, viewport={"width": 390, "height": 844})
        read_text(text_page)
        open_proof_criterion(text_page, interactive=False)
        assert not errors, errors
        browser.close()
    print("Passed graph navigation, criterion and chapter links, history, narrow layout, script-free traversal, and print.")
