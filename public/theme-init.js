(function () {
  try {
    var raw = localStorage.getItem("karsabase.settings.v1");
    var mode = raw ? JSON.parse(raw).themeMode : "dark";
    var resolved =
      mode === "light" || mode === "dark"
        ? mode
        : window.matchMedia &&
            window.matchMedia("(prefers-color-scheme: light)").matches
          ? "light"
          : "dark";
    document.documentElement.dataset.theme = resolved;
    document.documentElement.style.colorScheme = resolved;
  } catch (e) {
    document.documentElement.dataset.theme = "dark";
  }
})();
