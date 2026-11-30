import { createInstance } from "i18next";
import { initReactI18next } from "react-i18next";

const en = {
  appName: "Kanban",
  todo: "Todo",
  assignees: "Assignees",
  navigation: "Navigation",
  navigationDescription: "Switch between Todo and assignees.",
  toggleSidebar: "Toggle sidebar",
  closeSidebar: "Close sidebar",
  profile: "Profile",
  theme: "Theme",
  system: "System",
  light: "Light",
  dark: "Dark",
  language: "Language",
  japanese: "Japanese",
  english: "English",
};

const ja: typeof en = {
  appName: "カンバン",
  todo: "Todo",
  assignees: "担当者管理",
  navigation: "ナビゲーション",
  navigationDescription: "Todo と担当者管理を切り替えます。",
  toggleSidebar: "サイドバーを開閉",
  closeSidebar: "サイドバーを閉じる",
  profile: "プロフィール",
  theme: "テーマ",
  system: "システム",
  light: "ライト",
  dark: "ダーク",
  language: "言語",
  japanese: "日本語",
  english: "英語",
};

const resources = { en: { translation: en }, ja: { translation: ja } };
type Language = keyof typeof resources;
const languageKey = "kanban.language";

declare module "i18next" {
  interface CustomTypeOptions {
    resources: typeof resources.en;
  }
}

function initialLanguage() {
  try {
    const saved = localStorage.getItem(languageKey);
    if (saved === "en" || saved === "ja") return saved;
  } catch {
    // The webview can disable persistent storage.
  }
  return navigator.language;
}

export const i18n = createInstance();
i18n.on("languageChanged", () => {
  document.documentElement.lang = i18n.resolvedLanguage ?? "en";
});

void i18n.use(initReactI18next).init({
  resources,
  lng: initialLanguage(),
  supportedLngs: Object.keys(resources),
  load: "languageOnly",
  fallbackLng: "en",
  initAsync: false,
  interpolation: { escapeValue: false },
});

export function setLanguage(language: Language) {
  void i18n.changeLanguage(language);
  try {
    localStorage.setItem(languageKey, language);
  } catch {
    // The selection still applies for this session.
  }
}
