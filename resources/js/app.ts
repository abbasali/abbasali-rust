const root = document.documentElement;

for (const button of document.querySelectorAll<HTMLButtonElement>('[data-theme-toggle]')) {
    button.addEventListener('click', () => {
        const dark = !root.classList.contains('dark');

        root.classList.toggle('dark', dark);
        button.setAttribute('aria-pressed', String(dark));

        try {
            localStorage.setItem('theme', dark ? 'dark' : 'light');
        } catch {
            // Private windows can refuse storage; the toggle still works for this page.
        }
    });
}
