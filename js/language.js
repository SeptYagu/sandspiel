const key = "sandspiel-language";
export function getLanguage() {
  try {
    const saved = localStorage.getItem(key);
    if (saved === "zh" || saved === "en") return saved;
  } catch {}
  return location.hostname === "sandspiel.yagu1.us.ci" || /^zh/i.test(navigator.language) ? "zh" : "en";
}
export function saveLanguage(language) {
  document.documentElement.lang = language === "zh" ? "zh-CN" : "en";
  try { localStorage.setItem(key, language); } catch {}
}
