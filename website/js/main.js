// Mandala site — interactions
(function () {
  // reveal on scroll
  const io = new IntersectionObserver((entries) => {
    entries.forEach((e) => {
      if (e.isIntersecting) {
        anime({ targets: e.target, opacity: [0, 1], translateY: [24, 0], duration: 700, easing: "easeOutCubic" });
        io.unobserve(e.target);
      }
    });
  }, { threshold: 0.12 });
  document.querySelectorAll(".reveal").forEach((el) => io.observe(el));

  // tabs (features page)
  const tabs = document.querySelectorAll(".tab");
  const panel = document.querySelector(".tab-panel");
  if (tabs.length && panel) {
    const data = {
      launcher: { title: "A launcher, not a list", body: "Mandala reads every launchable app from PackageManager and sorts it by name. Each package gets a stable color, so your eyes learn the list.", items: ["Every launchable app, sorted", "Stable color per package", "Tap to open, no delay"] },
      search: { title: "Search that keeps up", body: "Type a few letters and the list filters instantly. No internet, no tracking, no index to rebuild.", items: ["Instant client-side filter", "Clears with one tap", "Works offline"] },
      clock: { title: "Clock first, apps second", body: "The time and date sit at the top. The app list lives below, so a glance tells you everything you need.", items: ["Updates every second", "Readable at arm's length", "No notification noise"] },
      settings: { title: "Your settings, one tap", body: "The gold S opens Mandala's own app info. Set it as your home screen, manage permissions, or uninstall from there.", items: ["App info in one tap", "Set as default home", "No hidden menus"] },
      refresh: { title: "Refresh when you want", body: "Installed something new? Tap the gold arrow and the list rebuilds from PackageManager.", items: ["Re-reads installed apps", "Keeps your search", "No restart needed"] }
    };
    function show(key) {
      const d = data[key];
      if (!d) return;
      anime({ targets: panel, opacity: [1, 0], translateY: [0, 12], duration: 220, easing: "easeInCubic", complete: () => {
        panel.querySelector(".panel-text h3").textContent = d.title;
        panel.querySelector(".panel-text p").textContent = d.body;
        const ul = panel.querySelector(".panel-text ul");
        ul.innerHTML = d.items.map((i) => `<li>${i}</li>`).join("");
        anime({ targets: panel, opacity: [0, 1], translateY: [12, 0], duration: 320, easing: "easeOutCubic" });
      } });
    }
    tabs.forEach((t) => {
      t.addEventListener("click", () => {
        tabs.forEach((x) => x.classList.remove("active"));
        t.classList.add("active");
        show(t.dataset.tab);
      });
    });
    // initial
    const first = document.querySelector(".tab.active") || tabs[0];
    if (first) { first.classList.add("active"); show(first.dataset.tab); }
  }

  // stagger feature cards
  const cards = document.querySelectorAll(".feat-card");
  if (cards.length) {
    anime({ targets: cards, opacity: [0, 1], translateY: [30, 0], delay: anime.stagger(80), duration: 700, easing: "easeOutCubic" });
  }
})();