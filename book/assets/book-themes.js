// Run from mdBook's head partial before a chapter paints. The source paths stay
// stable when mdBook fingerprints the stylesheets it publishes.
(() => {
    const script = document.currentScript;
    const root = document.documentElement;
    const choices = new Map([["mdbook", "mdBook"]]);
    for (const entry of document.querySelectorAll('meta[name="book-stylesheet"]')) {
        const match = /^theme\/books\/([a-z][a-z0-9]*(?:-[a-z0-9]+)*)\/style\.css$/.exec(entry.content);
        if (!match || choices.has(match[1])) continue;
        const name = match[1];
        choices.set(name, name.split("-").map(word => word[0].toUpperCase() + word.slice(1)).join(" "));
    }
    if (choices.size === 1) return;

    const bookRoot = new URL("../", script.src).pathname;
    const storageKey = `anchorbook-theme:${bookRoot}`;
    let selected = choices.has(script.dataset.bookDefault) ? script.dataset.bookDefault : "mdbook";
    try {
        const saved = localStorage.getItem(storageKey);
        if (choices.has(saved)) selected = saved;
    } catch { /* Storage is optional for reading and switching. */ }
    root.dataset.bookTheme = selected;

    document.addEventListener("DOMContentLoaded", () => {
        const controls = document.querySelector("#mdbook-menu-bar .right-buttons");
        if (!controls) return;
        const select = document.createElement("select");
        select.className = "book-theme-select";
        select.setAttribute("aria-label", "Book theme");
        select.title = "Book theme";
        for (const [name, label] of choices) select.add(new Option(label, name));
        select.value = selected;
        select.addEventListener("change", () => {
            root.dataset.bookTheme = select.value;
            try { localStorage.setItem(storageKey, select.value); } catch { /* Optional storage. */ }
        });
        controls.prepend(select);
        const scheme = document.getElementById("mdbook-theme-toggle");
        scheme.title = "Color scheme";
        scheme.setAttribute("aria-label", scheme.title);
        document.getElementById("mdbook-theme-list").setAttribute("aria-label", "Color schemes");
    });
})();
