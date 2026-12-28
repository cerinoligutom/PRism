{
  // data-js shows what only works with JavaScript, data-os the words for this system. See base.css.
  const { platform, userAgent, maxTouchPoints } = navigator;
  const html = document.documentElement;
  html.dataset.js = "";
  // An iPad says it's a Mac.
  if (/Mac/.test(platform) && maxTouchPoints < 2) html.dataset.os = "macos";
  else if (/Win/.test(platform)) html.dataset.os = "windows";
  else if (/Linux/.test(platform) && !/Android/.test(userAgent)) html.dataset.os = "linux";
}
