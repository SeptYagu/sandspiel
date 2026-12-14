const key = "sandspiel-language";
let activeLanguage;

const isSupported = language => language === "zh" || language === "en";
const languageFromLink = () => new URLSearchParams(location.search).get("lang");

export function getLanguage() {
  if (activeLanguage) return activeLanguage;
  const linked = languageFromLink();
  if (isSupported(linked)) return linked;
  try {
    const saved = localStorage.getItem(key);
    if (isSupported(saved)) return saved;
  } catch {}
  return location.hostname === "sandspiel.yagu1.us.ci" || /^zh/i.test(navigator.language) ? "zh" : "en";
}

export function saveLanguage(language) {
  if (!isSupported(language)) return;
  activeLanguage = language;
  document.documentElement.lang = language === "zh" ? "zh-CN" : "en";
  try { localStorage.setItem(key, language); } catch {}
  // Keep an explicit shared entry link consistent with an in-app switch.
  // Leave other query parameters, share hashes, and router history state intact.
  const linked = languageFromLink();
  if (isSupported(linked) && linked !== language) {
    try {
      const url = new URL(location.href);
      url.searchParams.set("lang", language);
      history.replaceState(history.state, "", url.href);
    } catch {}
  }
}
