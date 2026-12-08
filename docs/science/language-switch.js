// Adds an EN / FR link to the menu bar, to the same page in the other
// language. The French book is the English one built into its `fr/` folder
// (mise run docs:build), so the two share every page name.
(() => {
    const french = document.documentElement.lang === 'fr';
    // path_to_root is set by mdBook on every page ("" or "../").
    const root = new URL(path_to_root + '.', location.href);
    const page = location.href.slice(root.href.length);
    const link = document.createElement('a');
    link.href = new URL(page, new URL(french ? '../' : 'fr/', root)).href;
    link.textContent = french ? 'EN' : 'FR';
    link.hreflang = french ? 'en' : 'fr';
    link.title = french ? 'Read this page in English' : 'Lire cette page en français';
    link.style.cssText = 'padding: 0 10px; font-weight: bold; text-decoration: none; color: var(--icons);';
    document.querySelector('.right-buttons')?.prepend(link);
})();
