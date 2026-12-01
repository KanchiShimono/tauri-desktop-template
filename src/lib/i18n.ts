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
  actions: "Actions",
  cancel: "Cancel",
  save: "Save",
  saving: "Saving…",
  edit: "Edit",
  remove: "Delete",
  deleting: "Deleting…",
  retry: "Retry",
  loading: "Loading…",
  loadMore: "Load more",
  errors: {
    notFound: "This item no longer exists.",
    unavailable: "The database is busy. Try again in a moment.",
    unexpected: "The operation failed. Please try again.",
  },
  assigneeManager: {
    add: "Add assignee",
    name: "Name",
    editPerson: "Edit {{name}}",
    deletePerson: "Delete {{name}}",
    editTitle: "Edit assignee",
    deleteTitle: "Delete assignee",
    confirmDelete: "Delete “{{name}}” from the assignee list?",
    confirmUnassign:
      "“{{name}}” has assigned todos. Unassign those todos and delete this assignee?",
    unassignAndDelete: "Unassign and delete",
    empty: "No assignees yet",
    emptyDescription: "Add someone here to assign them to a todo.",
    loadFailed: "Couldn’t load assignees",
    blank: "Enter a name.",
    tooLong: "Use 50 characters or fewer.",
    invalidCharacter: "Use a single line without control characters.",
    invalidName: "Enter a valid name.",
  },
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
  actions: "操作",
  cancel: "キャンセル",
  save: "保存",
  saving: "保存中…",
  edit: "編集",
  remove: "削除",
  deleting: "削除中…",
  retry: "再試行",
  loading: "読み込み中…",
  loadMore: "さらに表示",
  errors: {
    notFound: "対象が見つかりませんでした。",
    unavailable: "データベースが使用中です。少し待ってから再試行してください。",
    unexpected: "処理に失敗しました。もう一度お試しください。",
  },
  assigneeManager: {
    add: "担当者を追加",
    name: "名前",
    editPerson: "「{{name}}」を編集",
    deletePerson: "「{{name}}」を削除",
    editTitle: "担当者を編集",
    deleteTitle: "担当者を削除",
    confirmDelete: "担当者一覧から「{{name}}」を削除しますか？",
    confirmUnassign:
      "「{{name}}」が担当している TODO があります。これらの TODO を未割り当てにして、この担当者を削除しますか？",
    unassignAndDelete: "割り当てを解除して削除",
    empty: "担当者がまだ登録されていません",
    emptyDescription: "ここに登録した担当者を TODO に割り当てられます。",
    loadFailed: "担当者一覧を読み込めませんでした",
    blank: "名前を入力してください。",
    tooLong: "名前は50文字以内で入力してください。",
    invalidCharacter: "名前には改行や制御文字を使えません。",
    invalidName: "名前を確認してください。",
  },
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
