{
  // data-js shows what only works with JavaScript, data-os the words for this system. See base.css.
  const { platform, userAgent, maxTouchPoints } = navigator;
  const html = document.documentElement;
  html.dataset.js = "";
  // An iPad says it's a Mac.
  if (/Mac/.test(platform) && maxTouchPoints < 2) html.dataset.os = "macos";
  else if (/Win/.test(platform)) html.dataset.os = "windows";
  else if (/Linux/.test(platform) && !/Android/.test(userAgent)) html.dataset.os = "linux";
  // The theme somebody chose. Without one it's the system's, see systemTheme.ts.
  try {
    const theme = localStorage.getItem("prism:website:theme");
    if (theme === "light" || theme === "dark") html.dataset.theme = theme;
  } catch {
    // This browser keeps nothing for websites.
  }
}
